import { request } from "@/lib/api-client"

import type {
  FxRateQuery,
  FxRateResponse,
  LatestPricesQuery,
  LatestPricesResponse,
  ManualPriceInput,
  PriceSnapshot,
  RefreshPricesInput,
  RefreshReport,
} from "./types"

const PRICES_PATH = "/prices"

function toQuery(params: Record<string, string | undefined>) {
  const query = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") query.set(key, value)
  }
  const suffix = query.toString()
  return suffix ? `?${suffix}` : ""
}

export function refreshPrices(
  input: RefreshPricesInput = {},
  signal?: AbortSignal
) {
  return request<RefreshReport>(`${PRICES_PATH}/refresh`, {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function createManualSnapshot(
  input: ManualPriceInput,
  signal?: AbortSignal
) {
  return request<PriceSnapshot>(`${PRICES_PATH}/snapshots`, {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function upsertManualSnapshot(
  input: ManualPriceInput,
  signal?: AbortSignal
) {
  return request<PriceSnapshot>(`${PRICES_PATH}/snapshots`, {
    method: "PUT",
    auth: true,
    body: input,
    signal,
  })
}

export function getLatestPrices(
  query: LatestPricesQuery = {},
  signal?: AbortSignal
) {
  return request<LatestPricesResponse>(
    `${PRICES_PATH}/latest${toQuery({
      asset_id: query.asset_id,
      as_of: query.as_of,
      currency: query.currency,
    })}`,
    { auth: true, signal }
  )
}

export function getFxRate(query: FxRateQuery = {}, signal?: AbortSignal) {
  return request<FxRateResponse>(
    `${PRICES_PATH}/fx${toQuery({ as_of: query.as_of })}`,
    { auth: true, signal }
  )
}
