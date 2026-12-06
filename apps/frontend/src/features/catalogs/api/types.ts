import type {
  Asset,
  AssetClass,
  AssetKind,
  CatalogKind,
  Category,
  Custodian,
  CustodianType,
} from "../domain/catalog"

export type CatalogListQuery = {
  q?: string
  limit?: number
  offset?: number
}

export type CatalogListResponse<T> = {
  items: T[]
  total: number
  limit: number
  offset: number
}

export type CategoryRecord = Category & {
  usage_count?: number
}

export type CustodianRecord = Custodian & {
  usage_count?: number
}

export type AssetRecord = Asset & {
  usage_count?: number
}

export type CatalogRecord = CategoryRecord | CustodianRecord | AssetRecord

export type CatalogRecordFor<K extends CatalogKind> = K extends "categories"
  ? CategoryRecord
  : K extends "custodians"
    ? CustodianRecord
    : AssetRecord

export type CreateCategoryInput = {
  name: string
  counts_as_real_spending?: boolean
}

export type UpdateCategoryInput = {
  name?: string
  counts_as_real_spending?: boolean
}

export type CreateCustodianInput = {
  name: string
  type: CustodianType
  active?: boolean
}

export type UpdateCustodianInput = {
  name?: string
  type?: CustodianType
  active?: boolean
}

export type CreateAssetInput = {
  symbol: string
  class: AssetClass
  kind?: AssetKind | null
  decimals?: number
}

export type UpdateAssetInput = {
  symbol?: string
  class?: AssetClass
  kind?: AssetKind | null
  decimals?: number
}

export type CatalogCreateInput =
  | CreateCategoryInput
  | CreateCustodianInput
  | CreateAssetInput

export type CatalogUpdateInput =
  | UpdateCategoryInput
  | UpdateCustodianInput
  | UpdateAssetInput

export type CatalogCreateInputFor<K extends CatalogKind> =
  K extends "categories"
    ? CreateCategoryInput
    : K extends "custodians"
      ? CreateCustodianInput
      : CreateAssetInput

export type CatalogUpdateInputFor<K extends CatalogKind> =
  K extends "categories"
    ? UpdateCategoryInput
    : K extends "custodians"
      ? UpdateCustodianInput
      : UpdateAssetInput
