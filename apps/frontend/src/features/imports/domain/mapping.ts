import {
  INVESTMENT_MAPPING_FIELDS,
  MAPPING_FIELDS_BY_DATASET,
  TRANSACTION_MAPPING_FIELDS,
  type DatasetKind,
} from "./types"

export type MappingColumn = {
  header: string
  index: number
  confidence?: string | number | null
}

export type HeaderMapping = Record<string, MappingColumn>

export const MAPPING_FIELD_LABELS: Record<string, string> = {
  date: "Fecha",
  income_amount: "Ingreso",
  expense_amount: "Gasto",
  note: "Nota",
  category: "Categoría",
  custodian: "Custodio",
  transfer_from: "Custodio origen",
  transfer_to: "Custodio destino",
  transaction_type: "Tipo de movimiento",
  asset: "Activo",
  op_type: "Tipo de operación",
  fiat_amount: "Monto fiat",
  quantity: "Cantidad",
  price_usd: "Precio (USD)",
  fee_usd: "Comisión (USD)",
}

export const MAPPING_FIELD_HINTS: Record<string, string> = {
  date: "Fecha de la operación.",
  income_amount: "Columna con ingresos; se usa si no hay una de gastos.",
  expense_amount: "Columna con gastos; se usa si no hay una de ingresos.",
  note: "Descripción o concepto.",
  category: "Categoría del gasto.",
  custodian: "Cuenta, banco o exchange.",
  transfer_from: "Origen de una transferencia.",
  transfer_to: "Destino de una transferencia.",
  transaction_type: "Ingreso, gasto o transferencia.",
  asset: "Símbolo del activo, por ejemplo BTC.",
  op_type: "Compra, venta, transferencia, bonus, rendimiento o ajuste.",
  fiat_amount: "Monto en pesos de la operación.",
  quantity: "Unidades del activo.",
  price_usd: "Precio registrado en dólares.",
  fee_usd: "Comisión en dólares.",
}

const INCOME_OR_EXPENSE = ["income_amount", "expense_amount"] as const

export function mappingFieldsFor(dataset: DatasetKind): readonly string[] {
  return MAPPING_FIELDS_BY_DATASET[dataset] ?? TRANSACTION_MAPPING_FIELDS
}

export function missingRequiredMappingFields(
  dataset: DatasetKind,
  mapping: HeaderMapping
): string[] {
  const missing: string[] = []
  if (!mapping.date) missing.push("date")

  if (dataset === "transactions") {
    const hasAmount = INCOME_OR_EXPENSE.some((field) => Boolean(mapping[field]))
    if (!hasAmount) missing.push("income_amount")
    return missing
  }

  for (const field of ["asset", "op_type", "quantity"]) {
    if (!mapping[field]) missing.push(field)
  }
  return missing
}

export function isMappingComplete(
  dataset: DatasetKind,
  mapping: HeaderMapping
): boolean {
  return missingRequiredMappingFields(dataset, mapping).length === 0
}

export function missingMappingSummary(
  dataset: DatasetKind,
  missing: string[]
): string {
  if (missing.length === 0) return ""
  if (
    dataset === "transactions" &&
    missing.includes("income_amount") &&
    missing.length === 1
  ) {
    return "Asigna una columna de ingreso o de gasto para continuar."
  }
  const labels = missing
    .filter((field) => field !== "income_amount")
    .map((field) => MAPPING_FIELD_LABELS[field] ?? field)
  return `Faltan columnas obligatorias: ${labels.join(", ")}.`
}

export function mappingHeaders(mapping: HeaderMapping): string[] {
  return Array.from(
    new Set(
      Object.values(mapping)
        .filter((column) => column.header.trim() !== "")
        .sort((left, right) => left.index - right.index)
        .map((column) => column.header)
    )
  )
}

export function mappingColumnByHeader(
  mapping: HeaderMapping
): Map<string, MappingColumn> {
  const result = new Map<string, MappingColumn>()
  for (const column of Object.values(mapping)) {
    if (column.header) result.set(column.header, column)
  }
  return result
}

export function duplicateMappingHeaders(mapping: HeaderMapping): string[] {
  const seen = new Set<string>()
  const duplicates = new Set<string>()
  for (const column of Object.values(mapping)) {
    if (!column.header) continue
    if (seen.has(column.header)) duplicates.add(column.header)
    seen.add(column.header)
  }
  return Array.from(duplicates)
}

export function formatConfidence(
  confidence: string | number | null | undefined
): string | null {
  if (confidence === null || confidence === undefined) return null
  const parsed =
    typeof confidence === "number" ? confidence : Number.parseFloat(confidence)
  if (!Number.isFinite(parsed)) return null
  const percent = parsed <= 1 ? Math.round(parsed * 100) : Math.round(parsed)
  if (percent < 0 || percent > 100) return null
  return `${percent} %`
}

export function isInvestmentMappingField(field: string): boolean {
  return (INVESTMENT_MAPPING_FIELDS as readonly string[]).includes(field)
}
