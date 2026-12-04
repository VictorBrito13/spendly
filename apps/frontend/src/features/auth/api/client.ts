import {
  clearSession,
  getAccessToken,
  getCsrfToken,
  setAccessToken,
  setCsrfToken,
} from "./session"
import type { Session, User } from "./types"

const API_BASE = "/api/v1"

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

type RequestOptions = {
  method?: "GET" | "POST" | "PATCH" | "DELETE"
  body?: unknown
  auth?: boolean
  csrf?: boolean
  signal?: AbortSignal
}

async function request<T>(path: string, options: RequestOptions = {}): Promise<T> {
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

function applySession(session: Session) {
  setAccessToken(session.access_token)
  setCsrfToken(session.csrf_token)
  return session
}

export async function login(email: string, password: string) {
  const session = await request<Session>("/auth/login", {
    method: "POST",
    body: { email, password },
  })
  return applySession(session)
}

export async function register(email: string, password: string) {
  return request<User>("/auth/register", {
    method: "POST",
    body: { email, password },
  })
}

export async function refresh() {
  const session = await request<Session>("/auth/refresh", {
    method: "POST",
    csrf: true,
  })
  return applySession(session)
}

export async function logout() {
  try {
    if (!getAccessToken()) {
      try {
        await refresh()
      } catch {
        // No refresh token: nothing to revoke.
      }
    }
    await request<void>("/auth/logout", {
      method: "POST",
      auth: true,
      csrf: true,
    })
  } finally {
    clearSession()
  }
}

export async function me() {
  return request<User>("/auth/me", { auth: true })
}

export async function changePassword(
  currentPassword: string,
  newPassword: string
) {
  await request<void>("/auth/password", {
    method: "POST",
    auth: true,
    body: {
      current_password: currentPassword,
      new_password: newPassword,
    },
  })
}
