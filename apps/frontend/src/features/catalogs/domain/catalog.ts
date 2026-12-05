export const CATALOG_KINDS = ["categories", "custodians", "assets"] as const
export type CatalogKind = (typeof CATALOG_KINDS)[number]

export const CUSTODIAN_TYPES = ["bank", "exchange", "wallet", "cash"] as const
export type CustodianType = (typeof CUSTODIAN_TYPES)[number]

export const ASSET_CLASSES = [
  "fiat",
  "crypto",
  "commodity",
  "security",
] as const
export type AssetClass = (typeof ASSET_CLASSES)[number]

export const ASSET_KINDS = [
  "coin",
  "stablecoin",
  "metal",
  "stock",
  "etf",
  "bond",
] as const
export type AssetKind = (typeof ASSET_KINDS)[number]

export const ASSET_KINDS_BY_CLASS: Record<
  AssetClass,
  readonly AssetKind[]
> = {
  fiat: [],
  crypto: ["coin", "stablecoin"],
  commodity: ["metal"],
  security: ["stock", "etf", "bond"],
}

export const MAX_NAME_LENGTH = 100
export const MAX_SYMBOL_LENGTH = 20
export const CATALOG_PAGE_SIZE = 100

export type Category = {
  id: string
  name: string
  counts_as_real_spending: boolean
  created_at: string
  updated_at: string
}

export type Custodian = {
  id: string
  name: string
  type: CustodianType
  active: boolean
  created_at: string
  updated_at: string
}

export type Asset = {
  id: string
  symbol: string
  class: AssetClass
  kind: AssetKind | null
  decimals: number
  created_at: string
  updated_at: string
}

export type CatalogEntry = Category | Custodian | Asset

export const CATALOG_KIND_LABELS: Record<CatalogKind, string> = {
  categories: "Categorías",
  custodians: "Custodios",
  assets: "Activos",
}

export const CUSTODIAN_TYPE_LABELS: Record<CustodianType, string> = {
  bank: "Banco",
  exchange: "Exchange",
  wallet: "Billetera",
  cash: "Efectivo",
}

export const ASSET_CLASS_LABELS: Record<AssetClass, string> = {
  fiat: "Fiat",
  crypto: "Cripto",
  commodity: "Materia prima",
  security: "Valor",
}

export const ASSET_KIND_LABELS: Record<AssetKind, string> = {
  coin: "Moneda",
  stablecoin: "Stablecoin",
  metal: "Metal",
  stock: "Acción",
  etf: "ETF",
  bond: "Bono",
}

export function isCatalogKind(value: string): value is CatalogKind {
  return (CATALOG_KINDS as readonly string[]).includes(value)
}

export function isCustodianType(value: string): value is CustodianType {
  return (CUSTODIAN_TYPES as readonly string[]).includes(value)
}

export function isAssetClass(value: string): value is AssetClass {
  return (ASSET_CLASSES as readonly string[]).includes(value)
}

export function isAssetKind(value: string): value is AssetKind {
  return (ASSET_KINDS as readonly string[]).includes(value)
}

export function defaultDecimals(assetClass: AssetClass): number {
  return assetClass === "fiat" ? 2 : 8
}

export function assetKindsFor(assetClass: AssetClass): readonly AssetKind[] {
  return ASSET_KINDS_BY_CLASS[assetClass]
}

export function isAssetKindAllowed(
  assetClass: AssetClass,
  kind: AssetKind | null
): boolean {
  if (kind === null) return assetClass === "fiat"
  return ASSET_KINDS_BY_CLASS[assetClass].includes(kind)
}

export function catalogEntryName(entry: CatalogEntry): string {
  return "symbol" in entry ? entry.symbol : entry.name
}
