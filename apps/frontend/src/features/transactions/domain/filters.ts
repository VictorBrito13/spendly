import {
  DEFAULT_PAGE_LIMIT,
  MAX_PAGE_LIMIT,
  MAX_QUERY_LENGTH,
  isTransactionSource,
  isTransactionType,
  type TransactionFilters,
} from "./types"

export type TransactionListSearch = {
  filters: TransactionFilters
  page: number
  limit: number
}

type SearchParamsRecord = Record<string, string | string[] | undefined>

function firstValue(value: string | string[] | undefined) {
  return Array.isArray(value) ? value[0] : value
}

function positiveInteger(value: string | undefined, fallback: number) {
  if (!value) return fallback
  const parsed = Number(value)
  if (!Number.isInteger(parsed) || parsed < 1) return fallback
  return parsed
}

export function parseTransactionListSearchParams(
  params: SearchParamsRecord
): TransactionListSearch {
  const filters: TransactionFilters = {}

  const q = firstValue(params.q)?.trim()
  if (q) filters.q = q.slice(0, MAX_QUERY_LENGTH)

  const from = firstValue(params.from)
  if (from) filters.from = from

  const to = firstValue(params.to)
  if (to) filters.to = to

  const categoryId = firstValue(params.category_id)
  if (categoryId) filters.categoryId = categoryId

  const source = firstValue(params.source)
  if (source && isTransactionSource(source)) filters.source = source

  const type = firstValue(params.type)
  if (type && isTransactionType(type)) filters.type = type

  const limit = Math.min(
    positiveInteger(firstValue(params.limit), DEFAULT_PAGE_LIMIT),
    MAX_PAGE_LIMIT
  )

  return {
    filters,
    page: positiveInteger(firstValue(params.page), 1),
    limit,
  }
}

export function searchParamsFromTransactionList(
  filters: TransactionFilters,
  page = 1,
  limit = DEFAULT_PAGE_LIMIT
): string {
  const params = new URLSearchParams()

  if (filters.from) params.set("from", filters.from)
  if (filters.to) params.set("to", filters.to)
  if (filters.categoryId) params.set("category_id", filters.categoryId)
  if (filters.source) params.set("source", filters.source)
  if (filters.q) params.set("q", filters.q)
  if (filters.type) params.set("type", filters.type)
  if (page > 1) params.set("page", String(page))
  if (limit !== DEFAULT_PAGE_LIMIT) params.set("limit", String(limit))

  const query = params.toString()
  return query ? `?${query}` : ""
}

export function transactionListHref(
  filters: TransactionFilters,
  page = 1,
  limit = DEFAULT_PAGE_LIMIT
): string {
  return `/transactions${searchParamsFromTransactionList(filters, page, limit)}`
}
