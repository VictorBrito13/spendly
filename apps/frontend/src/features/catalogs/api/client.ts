import { request } from "@/lib/api-client"

import type { CatalogKind } from "../domain/catalog"
import type {
  CatalogCreateInputFor,
  CatalogListQuery,
  CatalogListResponse,
  CatalogRecordFor,
  CatalogUpdateInputFor,
} from "./types"

const ADMIN_CATALOGS_PATH = "/admin/catalogs"

function catalogPath(kind: CatalogKind) {
  return `${ADMIN_CATALOGS_PATH}/${kind}`
}

export function list<K extends CatalogKind>(
  kind: K,
  query: CatalogListQuery = {},
  signal?: AbortSignal
) {
  const params = new URLSearchParams()
  const q = query.q?.trim()
  if (q) params.set("q", q)
  if (query.limit !== undefined) params.set("limit", String(query.limit))
  if (query.offset !== undefined) params.set("offset", String(query.offset))
  const suffix = params.toString()

  return request<CatalogListResponse<CatalogRecordFor<K>>>(
    `${catalogPath(kind)}${suffix ? `?${suffix}` : ""}`,
    { auth: true, signal }
  )
}

export function create<K extends CatalogKind>(
  kind: K,
  input: CatalogCreateInputFor<K>,
  signal?: AbortSignal
) {
  return request<CatalogRecordFor<K>>(catalogPath(kind), {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function update<K extends CatalogKind>(
  kind: K,
  id: string,
  input: CatalogUpdateInputFor<K>,
  signal?: AbortSignal
) {
  return request<CatalogRecordFor<K>>(
    `${catalogPath(kind)}/${encodeURIComponent(id)}`,
    {
      method: "PATCH",
      auth: true,
      body: input,
      signal,
    }
  )
}

export async function remove(
  kind: CatalogKind,
  id: string,
  signal?: AbortSignal
) {
  await request<void>(`${catalogPath(kind)}/${encodeURIComponent(id)}`, {
    method: "DELETE",
    auth: true,
    signal,
  })
}
