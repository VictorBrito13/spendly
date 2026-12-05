import type {
  TransactionSource,
  TransactionStatus,
  TransactionType,
} from "../domain/types"

export type TransactionDto = {
  id: string
  type: TransactionType
  amount: string
  currency: string
  date: string
  category_id: string | null
  custodian_id: string | null
  custodian_to_id: string | null
  note: string | null
  source: TransactionSource
  external_id: string | null
  status: TransactionStatus
  created_at: string
  updated_at: string
}

export type TransactionPageResponse = {
  items: TransactionDto[]
  page: number
  limit: number
  total: number
}

export type TransactionListQuery = {
  from?: string
  to?: string
  category_id?: string
  source?: TransactionSource
  q?: string
  type?: TransactionType
  page?: number
  limit?: number
}

export type CreateTransactionInput = {
  type: TransactionType
  amount: string
  currency?: string
  date: string
  category_id: string | null
  custodian_id: string | null
  custodian_to_id: string | null
  note: string | null
}

export type UpdateTransactionInput = {
  type?: TransactionType
  amount?: string
  currency?: string
  date?: string
  category_id?: string | null
  custodian_id?: string | null
  custodian_to_id?: string | null
  note?: string | null
}

export type CatalogOption = {
  id: string
  name: string
  active?: boolean
}

export type CustodianOption = CatalogOption & {
  type?: string
}

export type CatalogOptionsPage<T extends CatalogOption = CatalogOption> = {
  items: T[]
  total: number
  limit: number
  offset: number
}
