import { API_BASE, ApiError, request } from "@/lib/api-client"
import { getAccessToken } from "@/lib/session"

import type {
  CatalogOptionsPage,
  ConfirmImportResponse,
  GetImportQuery,
  ImportBatchDto,
  ImportDetailResponse,
  ImportHistoryResponse,
  ListImportsQuery,
  PatchMappingInput,
  PatchRowsInput,
} from "./types"

const CATALOG_LIMIT = 100

function importPath(id: string) {
  return `/imports/${encodeURIComponent(id)}`
}

function toSearch(query: Record<string, string | number | undefined>): string {
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === "") continue
    search.set(key, String(value))
  }
  const suffix = search.toString()
  return suffix ? `?${suffix}` : ""
}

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

async function uploadRequest<T>(
  path: string,
  form: FormData,
  signal?: AbortSignal
): Promise<T> {
  const headers: Record<string, string> = { Accept: "application/json" }
  const token = getAccessToken()
  if (token) headers.Authorization = `Bearer ${token}`

  let response: Response
  try {
    response = await fetch(`${API_BASE}${path}`, {
      method: "POST",
      headers,
      body: form,
      credentials: "include",
      cache: "no-store",
      signal,
    })
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") throw error
    throw new ApiError(
      0,
      "network_error",
      "No pudimos conectar con el servidor."
    )
  }

  if (!response.ok) throw await toApiError(response)
  return (await response.json()) as T
}

export function uploadImport(
  file: File,
  datasetKind: ImportBatchDto["dataset_kind"],
  sourceKind?: ImportBatchDto["source_kind"],
  signal?: AbortSignal
) {
  const form = new FormData()
  form.append("file", file, file.name)
  form.append("dataset_kind", datasetKind)
  if (sourceKind) form.append("source_kind", sourceKind)
  return uploadRequest<ImportBatchDto>("/imports", form, signal)
}

export function listImports(
  query: ListImportsQuery = {},
  signal?: AbortSignal
) {
  const search = toSearch({
    status: query.status,
    cursor: query.cursor,
    limit: query.limit,
  })
  return request<ImportHistoryResponse>(`/imports${search}`, {
    auth: true,
    signal,
  })
}

export function getImport(
  id: string,
  query: GetImportQuery = {},
  signal?: AbortSignal
) {
  const search = toSearch({
    row_status: query.row_status,
    q: query.q,
    row_cursor: query.row_cursor,
    row_limit: query.row_limit,
  })
  return request<ImportDetailResponse>(`${importPath(id)}${search}`, {
    auth: true,
    signal,
  })
}

export function patchImportMapping(
  id: string,
  input: PatchMappingInput,
  signal?: AbortSignal
) {
  return request<ImportBatchDto>(`${importPath(id)}/mapping`, {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}

export function patchImportRows(
  id: string,
  input: PatchRowsInput,
  signal?: AbortSignal
) {
  return request<ImportBatchDto>(`${importPath(id)}/rows`, {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}

export function confirmImport(id: string, signal?: AbortSignal) {
  return request<ConfirmImportResponse>(`${importPath(id)}/confirm`, {
    method: "POST",
    auth: true,
    signal,
  })
}

export async function cancelImport(id: string, signal?: AbortSignal) {
  await request<void>(importPath(id), {
    method: "DELETE",
    auth: true,
    signal,
  })
}

export const patchMapping = patchImportMapping
export const patchRows = patchImportRows

export function listCategoryOptions(signal?: AbortSignal) {
  return request<CatalogOptionsPage>(
    `/categories?limit=${CATALOG_LIMIT}`,
    { auth: true, signal }
  )
}
