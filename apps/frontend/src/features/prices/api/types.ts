import type { PriceProvider } from "../domain/providers"

export type { PriceProvider }

export type RefreshPricesInput = {
  asset_ids?: string[]
  force?: boolean
}

export type RefreshFailure = {
  asset_id?: string
  symbol?: string
  reason: string
}

export type ProviderAttempt = {
  provider: string
  status: string
}

export type RefreshReport = {
  refreshed_at: string
  updated: number
  skipped: number
  failures: RefreshFailure[]
  provider_attempts: ProviderAttempt[]
}

export type ManualPriceInput = {
  date: string
  asset_id: string
  price_usd: string
  price_mxn?: string
}

export type PriceSnapshot = {
  id: string
  date: string
  asset_id: string
  price_usd: string
  price_mxn: string | null
  provider: PriceProvider
  created_at: string
}

export type LatestPrice = {
  asset_id: string
  symbol: string
  date: string
  price_usd: string
  price_mxn: string | null
  provider: PriceProvider
  is_manual: boolean
  created_at: string
  stale: boolean
}

export type LatestPricesResponse = {
  as_of: string
  stale: boolean
  refresh_interval_hours: number
  items: LatestPrice[]
}

export type LatestPricesQuery = {
  asset_id?: string
  as_of?: string
  currency?: string
}

export type FxRateResponse = {
  date: string
  usd_mxn: string
  provider: PriceProvider
  is_manual: boolean
  stale: boolean
}

export type FxRateQuery = {
  as_of?: string
}
