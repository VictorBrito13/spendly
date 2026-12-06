import type { HeaderMapping } from "../domain/mapping"
import type {
  DatasetKind,
  ImportRowStatus,
  ImportSourceKind,
  ImportStatus,
  MappingSource,
} from "../domain/types"

export type MappingWarningDto = {
  code: string
  detail: string
}

export type ImportBatchDto = {
  id: string
  filename: string
  source_kind: ImportSourceKind
  dataset_kind: DatasetKind
  status: ImportStatus
  total_rows: number
  imported_rows: number
  duplicate_rows: number
  rejected_rows: number
  header_row: number
  mapping: HeaderMapping
  mapping_source: MappingSource
  mapping_warnings: MappingWarningDto[]
  created_at: string
  confirmed_at: string | null
}

export type ImportRowDto = {
  id: string
  row_number: number
  kind: "transaction" | "investment"
  status: ImportRowStatus
  include: boolean
  external_id: string
  date?: string
  date_format_warning: boolean
  transaction_type?: string
  amount?: string
  currency?: string
  note?: string
  category_id?: string
  category_name?: string
  custodian_id?: string
  custodian_name?: string
  custodian_to_name?: string
  asset_symbol?: string
  op_type?: string
  quantity?: string
  price_usd?: string
  fee_usd?: string
  error_code?: string
  error_detail?: string
  target_id?: string
}

export type ImportHistoryResponse = {
  items: ImportBatchDto[]
  next_cursor: string | null
}

export type ImportRowStatsDto = {
  new_rows: number
  invalid_rows: number
  included_rows: number
  skipped_rows: number
}

export type ImportDetailResponse = {
  batch: ImportBatchDto
  rows: ImportRowDto[]
  stats?: ImportRowStatsDto
  next_cursor: number | null
  headers?: string[]
}

export type RejectedRow = {
  row_number: number
  error_code?: string
}

export type ConfirmImportResponse = ImportBatchDto & {
  rejected: RejectedRow[]
  skipped_duplicates: number
}

export type ListImportsQuery = {
  status?: ImportStatus
  cursor?: string
  limit?: number
}

export type GetImportQuery = {
  row_status?: ImportRowStatus
  q?: string
  row_cursor?: number
  row_limit?: number
}

export type MappingColumnInput = {
  header: string
  index?: number
  confidence?: string | number | null
}

export type PatchMappingInput = {
  header_row?: number
  mapping: Record<string, MappingColumnInput>
}

export type PatchRowsInput = {
  row_ids: string[]
  category_id?: string | null
  include?: boolean
}

export type CatalogOption = {
  id: string
  name: string
  active?: boolean
}

export type CatalogOptionsPage = {
  items: CatalogOption[]
  total: number
  limit: number
  offset: number
}
