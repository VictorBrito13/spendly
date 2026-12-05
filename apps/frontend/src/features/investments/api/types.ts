import type {
  InvestmentOpType,
  OperationSource,
  PortfolioCurrency,
} from "../domain/investment"

export type InvestmentOperation = {
  id: string
  date: string
  asset_id: string
  type: InvestmentOpType
  quantity: string
  fiat_amount: string | null
  fiat_currency: string
  price_usd: string | null
  fee_usd: string
  custodian_id: string | null
  custodian_to_id: string | null
  conversion_id: string | null
  note: string | null
  source: OperationSource
  external_id: string | null
  created_at: string
  updated_at: string
  deleted_at: string | null
}

export type OperationListResponse = {
  items: InvestmentOperation[]
  next_cursor: string | null
}

export type ConversionResponse = {
  conversion_id: string
  out: InvestmentOperation
  in: InvestmentOperation
}

export type AssetPosition = {
  asset_id: string
  symbol: string
  class: string
  kind: string | null
  quantity: string
  price_usd: string | null
  price_date: string | null
  value: string
  value_usd: string
  value_mxn: string
  wac_usd: string | null
  net_invested_mxn: string
  pnl_mxn: string
  realized_pnl_mxn: string
  unrealized_pnl_mxn: string
  share_pct: string
  liquid: boolean
  unpriced: boolean
}

export type ClassPosition = {
  class: string
  value_mxn: string
  share_pct: string
}

export type PortfolioResponse = {
  as_of: string
  currency: string
  priced_at: string | null
  stale_prices: string[]
  unpriced_assets: string[]
  net_invested_mxn: string
  total_value: string
  total_value_usd: string
  total_value_mxn: string
  pnl_mxn: string
  realized_pnl_mxn: string
  unrealized_pnl_mxn: string
  return_pct: string | null
  fees_usd_total: string
  fees_mxn_total: string
  liquid_value_mxn: string
  volatile_value_mxn: string
  liquid_pct: string
  volatile_pct: string
  estimated_fx: boolean
  warnings: string[]
  by_asset: AssetPosition[]
  by_class: ClassPosition[]
}

export type CustodianValue = {
  custodian_id: string | null
  custodian_name: string | null
  value_usd: string
  value_mxn: string
  share_pct: string
}

export type CustodianPortfolioResponse = {
  as_of: string
  total_value_usd: string
  total_value_mxn: string
  custodians: CustodianValue[]
}

export type AssetOption = {
  id: string
  symbol: string
  class: string
  kind: string | null
  decimals: number
  created_at: string
  updated_at: string
}

export type CustodianOption = {
  id: string
  name: string
  type: string
  active: boolean
  created_at: string
  updated_at: string
}

export type CatalogListResponse<T> = {
  items: T[]
  total: number
  limit: number
  offset: number
}

export type CreateOperationInput = {
  date: string
  asset_id: string
  type: InvestmentOpType
  quantity: string
  fiat_amount?: string
  fiat_currency?: string
  price_usd?: string
  fee_usd?: string
  custodian_id?: string
  custodian_to_id?: string
  conversion_id?: string
  note?: string
}

export type UpdateOperationInput = {
  date?: string
  asset_id?: string
  type?: InvestmentOpType
  quantity?: string
  fiat_amount?: string | null
  fiat_currency?: string
  price_usd?: string | null
  fee_usd?: string
  custodian_id?: string | null
  custodian_to_id?: string | null
  conversion_id?: string | null
  note?: string | null
}

export type CreateConversionInput = {
  date: string
  out_asset_id: string
  out_quantity: string
  in_asset_id: string
  in_quantity: string
  value_usd?: string
  price_usd?: string
  fee_usd?: string
  custodian_id?: string
  note?: string
}

export type ListOperationsQuery = {
  from?: string
  to?: string
  asset_id?: string
  custodian_id?: string
  type?: InvestmentOpType
  cursor?: string
  limit?: number
}

export type PortfolioQuery = {
  as_of?: string
  currency?: PortfolioCurrency
}
