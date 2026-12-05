export const TRANSACTION_TYPES = ["income", "expense", "transfer"] as const
export type TransactionType = (typeof TRANSACTION_TYPES)[number]

export const TRANSACTION_SOURCES = [
  "manual",
  "mercadopago",
  "bitso",
  "onchain",
  "import",
] as const
export type TransactionSource = (typeof TRANSACTION_SOURCES)[number]

export const TRANSACTION_STATUSES = ["pending", "confirmed"] as const
export type TransactionStatus = (typeof TRANSACTION_STATUSES)[number]

export const MAX_NOTE_LENGTH = 1000
export const MAX_QUERY_LENGTH = 100
export const DEFAULT_PAGE_LIMIT = 50
export const MAX_PAGE_LIMIT = 100

export const TRANSACTION_TYPE_LABELS: Record<TransactionType, string> = {
  income: "Ingreso",
  expense: "Gasto",
  transfer: "Transferencia",
}

export const TRANSACTION_SOURCE_LABELS: Record<TransactionSource, string> = {
  manual: "Manual",
  mercadopago: "Mercado Pago",
  bitso: "Bitso",
  onchain: "Onchain",
  import: "Importación",
}

export const TRANSACTION_STATUS_LABELS: Record<TransactionStatus, string> = {
  pending: "Pendiente",
  confirmed: "Confirmado",
}

export type TransactionFilters = {
  from?: string
  to?: string
  categoryId?: string
  source?: TransactionSource
  q?: string
  type?: TransactionType
}

export type TransactionListItem = {
  id: string
  type: TransactionType
  amount: string
  date: string
  note: string | null
}

export function isTransactionType(value: string): value is TransactionType {
  return (TRANSACTION_TYPES as readonly string[]).includes(value)
}

export function isTransactionSource(value: string): value is TransactionSource {
  return (TRANSACTION_SOURCES as readonly string[]).includes(value)
}

export function isTransactionStatus(value: string): value is TransactionStatus {
  return (TRANSACTION_STATUSES as readonly string[]).includes(value)
}

export function isImportedSource(source: TransactionSource): boolean {
  return source !== "manual"
}

export function hasActiveFilters(filters: TransactionFilters): boolean {
  return Boolean(
    filters.from ||
      filters.to ||
      filters.categoryId ||
      filters.source ||
      filters.q ||
      filters.type
  )
}

export function transactionDisplayNote(item: TransactionListItem): string {
  const note = item.note?.trim()
  return note ? note : TRANSACTION_TYPE_LABELS[item.type]
}
