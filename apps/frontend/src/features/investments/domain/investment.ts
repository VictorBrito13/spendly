export const INVESTMENT_OP_TYPES = [
  "buy",
  "sell",
  "transfer",
  "bonus",
  "yield",
  "adjustment",
  "conversion_in",
  "conversion_out",
] as const

export type InvestmentOpType = (typeof INVESTMENT_OP_TYPES)[number]

export const FORM_OP_TYPES = [
  "buy",
  "sell",
  "transfer",
  "bonus",
  "yield",
  "adjustment",
] as const

export type FormOpType = (typeof FORM_OP_TYPES)[number]

export const CREATE_MODES = [...FORM_OP_TYPES, "conversion"] as const
export type CreateMode = (typeof CREATE_MODES)[number]

export const OP_SOURCES = [
  "manual",
  "mercadopago",
  "bitso",
  "onchain",
  "import",
] as const

export type OperationSource = (typeof OP_SOURCES)[number]

export const OP_TYPE_LABELS: Record<InvestmentOpType, string> = {
  buy: "Compra",
  sell: "Venta",
  transfer: "Transferencia",
  bonus: "Bonus",
  yield: "Rendimiento",
  adjustment: "Ajuste",
  conversion_in: "Conversión entrada",
  conversion_out: "Conversión salida",
}

export const CREATE_MODE_LABELS: Record<CreateMode, string> = {
  buy: "Compra",
  sell: "Venta",
  transfer: "Transferencia",
  bonus: "Bonus",
  yield: "Rendimiento",
  adjustment: "Ajuste",
  conversion: "Conversión",
}

export const SOURCE_LABELS: Record<OperationSource, string> = {
  manual: "Manual",
  mercadopago: "Mercado Pago",
  bitso: "Bitso",
  onchain: "On-chain",
  import: "Importada",
}

export const ASSET_CLASS_LABELS: Record<string, string> = {
  fiat: "Fiat",
  crypto: "Cripto",
  commodity: "Materia prima",
  security: "Valor",
}

export const ASSET_KIND_LABELS: Record<string, string> = {
  coin: "Moneda",
  stablecoin: "Stablecoin",
  metal: "Metal",
  stock: "Acción",
  etf: "ETF",
  bond: "Bono",
}

export const PORTFOLIO_CURRENCIES = ["MXN", "USD"] as const
export type PortfolioCurrency = (typeof PORTFOLIO_CURRENCIES)[number]

export const PHASE_ONE_FIAT_CURRENCY = "MXN" as const
export type FiatCurrency = typeof PHASE_ONE_FIAT_CURRENCY

export const UNASSIGNED = "unassigned"

export function isInvestmentOpType(value: string): value is InvestmentOpType {
  return (INVESTMENT_OP_TYPES as readonly string[]).includes(value)
}

export function isFormOpType(value: string): value is FormOpType {
  return (FORM_OP_TYPES as readonly string[]).includes(value)
}

export function isCreateMode(value: string): value is CreateMode {
  return (CREATE_MODES as readonly string[]).includes(value)
}

export function isOperationSource(value: string): value is OperationSource {
  return (OP_SOURCES as readonly string[]).includes(value)
}

export function isManualSource(source: string): boolean {
  return source === "manual"
}

export function isConversionType(type: string): boolean {
  return type === "conversion_in" || type === "conversion_out"
}

export function opTypeLabel(type: string): string {
  return isInvestmentOpType(type) ? OP_TYPE_LABELS[type] : type
}

export function sourceLabel(source: string): string {
  return isOperationSource(source) ? SOURCE_LABELS[source] : source
}

export function assetClassLabel(value: string | null): string {
  if (!value) return "—"
  return ASSET_CLASS_LABELS[value] ?? value
}

export function assetKindLabel(value: string | null): string {
  if (!value) return "—"
  return ASSET_KIND_LABELS[value] ?? value
}
