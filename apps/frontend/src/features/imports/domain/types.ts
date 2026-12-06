export const DATASET_KINDS = ["transactions", "investments"] as const
export type DatasetKind = (typeof DATASET_KINDS)[number]

export const IMPORT_SOURCE_KINDS = ["sheets_export", "source_csv"] as const
export type ImportSourceKind = (typeof IMPORT_SOURCE_KINDS)[number]

export const IMPORT_STATUSES = [
  "pending_review",
  "confirmed",
  "cancelled",
  "failed",
] as const
export type ImportStatus = (typeof IMPORT_STATUSES)[number]

export const IMPORT_ROW_STATUSES = [
  "new",
  "duplicate",
  "invalid",
  "imported",
  "rejected",
  "skipped",
] as const
export type ImportRowStatus = (typeof IMPORT_ROW_STATUSES)[number]

export const MAPPING_SOURCES = [
  "deterministic",
  "ai",
  "manual",
  "hybrid",
] as const
export type MappingSource = (typeof MAPPING_SOURCES)[number]

export const MAX_UPLOAD_BYTES = 5 * 1024 * 1024
export const MAX_UPLOAD_LABEL = "5 MB"
export const MAX_DATA_ROWS = 20_000
export const MAX_BULK_ROWS = 1_000
export const DEFAULT_ROW_LIMIT = 1_000
export const IMPORT_PAGE_SIZE_OPTIONS = [10, 50, 100] as const
export const DEFAULT_IMPORT_PAGE_SIZE = IMPORT_PAGE_SIZE_OPTIONS[0]

export const UNASSIGNED_COLUMN = "__unassigned__"
export const NO_CATEGORY = "__none__"

export const DATASET_LABELS: Record<DatasetKind, string> = {
  transactions: "Movimientos",
  investments: "Inversiones",
}

export const DATASET_NOUNS: Record<DatasetKind, string> = {
  transactions: "movimientos",
  investments: "operaciones",
}

export const IMPORT_SOURCE_LABELS: Record<ImportSourceKind, string> = {
  sheets_export: "Exportación de Google Sheets",
  source_csv: "CSV de banco o exchange",
}

export const IMPORT_STATUS_LABELS: Record<ImportStatus, string> = {
  pending_review: "En revisión",
  confirmed: "Confirmada",
  cancelled: "Descartada",
  failed: "Fallida",
}

export const IMPORT_ROW_STATUS_LABELS: Record<ImportRowStatus, string> = {
  new: "Nueva",
  duplicate: "Duplicada",
  invalid: "Inválida",
  imported: "Importada",
  rejected: "Rechazada",
  skipped: "Omitida",
}

export const MAPPING_SOURCE_LABELS: Record<MappingSource, string> = {
  deterministic: "Detección automática",
  ai: "Sugerida por IA",
  manual: "Ajuste manual",
  hybrid: "Detección automática e IA",
}

export const TRANSACTION_MAPPING_FIELDS = [
  "date",
  "income_amount",
  "expense_amount",
  "note",
  "category",
  "custodian",
  "transfer_from",
  "transfer_to",
  "transaction_type",
] as const

export const INVESTMENT_MAPPING_FIELDS = [
  "date",
  "asset",
  "op_type",
  "fiat_amount",
  "quantity",
  "price_usd",
  "custodian",
  "transfer_from",
  "fee_usd",
  "note",
] as const

export const MAPPING_FIELDS_BY_DATASET: Record<
  DatasetKind,
  readonly string[]
> = {
  transactions: TRANSACTION_MAPPING_FIELDS,
  investments: INVESTMENT_MAPPING_FIELDS,
}

export const TRANSACTION_TYPE_LABELS: Record<string, string> = {
  income: "Ingreso",
  expense: "Gasto",
  transfer: "Transferencia",
}

export const INVESTMENT_TYPE_LABELS: Record<string, string> = {
  buy: "Compra",
  sell: "Venta",
  transfer: "Transferencia",
  bonus: "Bonus",
  yield: "Rendimiento",
  adjustment: "Ajuste",
  conversion_in: "Conversión entrada",
  conversion_out: "Conversión salida",
}

export const ROW_STATUS_TONES: Record<
  ImportRowStatus,
  "success" | "warning" | "danger" | "neutral" | "info"
> = {
  new: "success",
  duplicate: "warning",
  invalid: "danger",
  imported: "success",
  rejected: "danger",
  skipped: "neutral",
}

export const IMPORT_STATUS_TONES: Record<
  ImportStatus,
  "success" | "warning" | "danger" | "neutral" | "info"
> = {
  pending_review: "warning",
  confirmed: "success",
  cancelled: "neutral",
  failed: "danger",
}

export const REQUIRED_MAPPING_FIELDS: Record<DatasetKind, string[]> = {
  transactions: ["date", "income_amount", "expense_amount"],
  investments: ["date", "asset", "op_type", "quantity"],
}

export function isDatasetKind(value: string): value is DatasetKind {
  return (DATASET_KINDS as readonly string[]).includes(value)
}

export function isImportSourceKind(value: string): value is ImportSourceKind {
  return (IMPORT_SOURCE_KINDS as readonly string[]).includes(value)
}

export function isImportStatus(value: string): value is ImportStatus {
  return (IMPORT_STATUSES as readonly string[]).includes(value)
}

export function isImportRowStatus(value: string): value is ImportRowStatus {
  return (IMPORT_ROW_STATUSES as readonly string[]).includes(value)
}

export function isMappingSource(value: string): value is MappingSource {
  return (MAPPING_SOURCES as readonly string[]).includes(value)
}

export function canToggleRow(row: { status: ImportRowStatus }): boolean {
  return row.status === "new" || row.status === "duplicate"
}

export function isReadOnlyStatus(status: ImportStatus): boolean {
  return status === "confirmed" || status === "cancelled" || status === "failed"
}
