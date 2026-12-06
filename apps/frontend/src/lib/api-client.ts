import { getAccessToken, getCsrfToken } from "./session"

// `/api/v1` in development (Next rewrite) and `/pro-1-api/v1` in production
// (nginx maps the prefix to the backend's `/api/`). Inlined at build time.
export const API_BASE = process.env.NEXT_PUBLIC_API_BASE ?? "/api/v1"

export class ApiError extends Error {
  readonly status: number
  readonly code: string
  readonly detail?: string
  readonly traceId?: string

  constructor(status: number, code: string, detail?: string, traceId?: string) {
    super(detail ?? code)
    this.name = "ApiError"
    this.status = status
    this.code = code
    this.detail = detail
    this.traceId = traceId
  }
}

export type RequestOptions = {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
  body?: unknown
  auth?: boolean
  csrf?: boolean
  signal?: AbortSignal
}

export async function request<T>(
  path: string,
  options: RequestOptions = {}
): Promise<T> {
  const headers: Record<string, string> = { Accept: "application/json" }

  if (options.body !== undefined) {
    headers["Content-Type"] = "application/json"
  }

  if (options.auth) {
    const token = getAccessToken()
    if (token) headers.Authorization = `Bearer ${token}`
  }

  if (options.csrf) {
    const csrf = getCsrfToken()
    if (csrf) headers["X-CSRF-Token"] = csrf
  }

  let response: Response
  try {
    response = await fetch(`${API_BASE}${path}`, {
      method: options.method ?? "GET",
      headers,
      credentials: "include",
      cache: "no-store",
      signal: options.signal,
      body:
        options.body === undefined ? undefined : JSON.stringify(options.body),
    })
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") throw error
    throw new ApiError(
      0,
      "network_error",
      "No pudimos conectar con el servidor."
    )
  }

  if (!response.ok) {
    throw await toApiError(response)
  }

  if (response.status === 204) {
    return undefined as T
  }

  const contentType = response.headers.get("content-type") ?? ""
  if (!contentType.includes("json")) {
    return undefined as T
  }

  return (await response.json()) as T
}

async function toApiError(response: Response) {
  let body: Record<string, unknown> | null = null
  try {
    body = (await response.json()) as Record<string, unknown>
  } catch {
    body = null
  }

  const code =
    typeof body?.code === "string"
      ? body.code
      : response.status === 429
        ? "rate_limited"
        : "http_error"
  const detail = typeof body?.detail === "string" ? body.detail : undefined
  const traceId =
    typeof body?.trace_id === "string" ? body.trace_id : undefined

  return new ApiError(response.status, code, detail, traceId)
}
