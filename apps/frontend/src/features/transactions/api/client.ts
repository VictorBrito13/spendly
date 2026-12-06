import { request } from "@/lib/api-client"

import type { TransactionFilters } from "../domain/types"
import type {
  CatalogOption,
  CatalogOptionsPage,
  CreateTransactionInput,
  CustodianOption,
  TransactionDto,
  TransactionListQuery,
  TransactionPageResponse,
  UpdateTransactionInput,
} from "./types"

export type ListTransactionsParams = TransactionFilters & {
  page?: number
  limit?: number
}

const CATALOG_LIMIT = 100

function transactionPath(id: string) {
  return `/transactions/${encodeURIComponent(id)}`
}

function toListQuery(params: ListTransactionsParams): TransactionListQuery {
  const query: TransactionListQuery = {}
  if (params.from) query.from = params.from
  if (params.to) query.to = params.to
  if (params.categoryId) query.category_id = params.categoryId
  if (params.source) query.source = params.source
  const q = params.q?.trim()
  if (q) query.q = q
  if (params.type) query.type = params.type
  if (params.page !== undefined) query.page = params.page
  if (params.limit !== undefined) query.limit = params.limit
  return query
}

export function listTransactions(
  params: ListTransactionsParams = {},
  signal?: AbortSignal
) {
  const query = toListQuery(params)
  const search = new URLSearchParams()
  if (query.from) search.set("from", query.from)
  if (query.to) search.set("to", query.to)
  if (query.category_id) search.set("category_id", query.category_id)
  if (query.source) search.set("source", query.source)
  if (query.q) search.set("q", query.q)
  if (query.type) search.set("type", query.type)
  if (query.page !== undefined) search.set("page", String(query.page))
  if (query.limit !== undefined) search.set("limit", String(query.limit))
  const suffix = search.toString()

  return request<TransactionPageResponse>(
    `/transactions${suffix ? `?${suffix}` : ""}`,
    { auth: true, signal }
  )
}

export function getTransaction(id: string, signal?: AbortSignal) {
  return request<TransactionDto>(transactionPath(id), { auth: true, signal })
}

export function createTransaction(
  input: CreateTransactionInput,
  signal?: AbortSignal
) {
  return request<TransactionDto>("/transactions", {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function updateTransaction(
  id: string,
  input: UpdateTransactionInput,
  signal?: AbortSignal
) {
  return request<TransactionDto>(transactionPath(id), {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}

export async function deleteTransaction(id: string, signal?: AbortSignal) {
  await request<void>(transactionPath(id), {
    method: "DELETE",
    auth: true,
    signal,
  })
}

export function listCategoryOptions(signal?: AbortSignal) {
  return request<CatalogOptionsPage<CatalogOption>>(
    `/categories?limit=${CATALOG_LIMIT}`,
    { auth: true, signal }
  )
}

export function listCustodianOptions(signal?: AbortSignal) {
  return request<CatalogOptionsPage<CustodianOption>>(
    `/custodians?limit=${CATALOG_LIMIT}`,
    { auth: true, signal }
  )
}
