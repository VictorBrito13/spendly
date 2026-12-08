import { API_BASE, ApiError, request } from "@/lib/api-client"
import { getAccessToken } from "@/lib/session"

import type {
  CategoryListResponse,
  CaptureResponse,
  CommitDraftInput,
  CommitResponse,
} from "../domain/types"

async function toApiError(response: Response): Promise<ApiError> {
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

export async function extractCapture(
  file: File,
  signal?: AbortSignal
): Promise<CaptureResponse> {
  const form = new FormData()
  form.append("image", file)

  const headers: Record<string, string> = { Accept: "application/json" }
  const token = getAccessToken()
  if (token) headers.Authorization = `Bearer ${token}`

  let response: Response
  try {
    response = await fetch(`${API_BASE}/captures`, {
      method: "POST",
      headers,
      body: form,
      credentials: "include",
      cache: "no-store",
      signal,
    })
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") throw error
    throw new ApiError(0, "network_error", "No pudimos conectar con el servidor.")
  }

  if (!response.ok) throw await toApiError(response)
  return (await response.json()) as CaptureResponse
}

export function commitCapture(
  captureId: string,
  drafts: CommitDraftInput[],
  signal?: AbortSignal
) {
  return request<CommitResponse>(
    `/captures/${encodeURIComponent(captureId)}/commit`,
    { method: "POST", auth: true, body: { drafts }, signal }
  )
}

export function listCategories(signal?: AbortSignal) {
  return request<CategoryListResponse>("/categories?limit=100", {
    auth: true,
    signal,
  })
}
