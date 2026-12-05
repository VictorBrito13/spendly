import { http, HttpResponse } from "msw"

import {
  isValidIsoDate,
  parsePositiveDecimal,
} from "../domain/format"
import type {
  FxRateResponse,
  LatestPrice,
  PriceSnapshot,
  RefreshReport,
} from "./types"

const SEEDED_AT = "2026-12-04T12:00:00Z"
const SEEDED_DATE = "2026-12-04"

let nextId = 1

function makeId(prefix: string) {
  const id = `${prefix}-${nextId}`
  nextId += 1
  return id
}

function now() {
  return new Date().toISOString()
}

export type PriceMockStore = {
  snapshots: PriceSnapshot[]
  latest: LatestPrice[]
  fx: FxRateResponse
  symbols: Record<string, string>
}

export type PriceMockOptions = {
  forbidden?: boolean
  refreshUnavailable?: boolean
  createConflict?: boolean
  invalidPrice?: boolean
}

function seededLatest(): LatestPrice[] {
  return [
    {
      asset_id: "asset-btc",
      symbol: "BTC",
      date: SEEDED_DATE,
      price_usd: "60000.00",
      price_mxn: "1050000.00",
      provider: "cmc",
      is_manual: false,
      created_at: SEEDED_AT,
      stale: false,
    },
    {
      asset_id: "asset-usd",
      symbol: "USD",
      date: SEEDED_DATE,
      price_usd: "1",
      price_mxn: "17.50",
      provider: "cmc",
      is_manual: false,
      created_at: SEEDED_AT,
      stale: false,
    },
    {
      asset_id: "asset-mxn",
      symbol: "MXN",
      date: SEEDED_DATE,
      price_usd: "0.05714286",
      price_mxn: "1",
      provider: "cmc",
      is_manual: false,
      created_at: SEEDED_AT,
      stale: false,
    },
  ]
}

function seededFx(): FxRateResponse {
  return {
    date: SEEDED_DATE,
    usd_mxn: "17.50",
    provider: "cmc",
    is_manual: false,
    stale: false,
  }
}

export function createPriceMockStore(): PriceMockStore {
  return {
    snapshots: [],
    latest: seededLatest(),
    fx: seededFx(),
    symbols: {
      "asset-btc": "BTC",
      "asset-usd": "USD",
      "asset-mxn": "MXN",
      "asset-3": "BTC",
      "asset-2": "USD",
      "asset-1": "MXN",
    },
  }
}

function problem(status: number, code: string, detail: string) {
  return HttpResponse.json(
    { type: "about:blank", title: code, status, code, detail },
    { status }
  )
}

function forbiddenResponse() {
  return problem(403, "forbidden", "super_admin role required")
}

function conflictResponse() {
  return problem(
    409,
    "price_snapshot_exists",
    "a manual price already exists for that date and asset"
  )
}

function invalidPriceResponse() {
  return problem(
    422,
    "invalid_manual_price",
    "price must be greater than zero"
  )
}

function refreshFailedResponse() {
  return problem(
    503,
    "price_refresh_failed",
    "price refresh failed; the last good snapshots were kept"
  )
}

async function readBody(
  request: Request
): Promise<Record<string, unknown> | null> {
  try {
    const body: unknown = await request.json()
    if (typeof body !== "object" || body === null) return null
    return body as Record<string, unknown>
  } catch {
    return null
  }
}

type ParsedManualPrice = {
  date: string
  asset_id: string
  price_usd: string
  price_mxn: string | null
}

function parseManualBody(
  body: Record<string, unknown> | null
): ParsedManualPrice | null {
  if (!body) return null
  const date = body.date
  const assetId = body.asset_id
  const priceUsd = body.price_usd
  if (typeof date !== "string" || !isValidIsoDate(date)) return null
  if (typeof assetId !== "string" || assetId === "") return null
  if (typeof priceUsd !== "string") return null

  const usd = parsePositiveDecimal(priceUsd)
  if (usd === null) return null

  let mxn: string | null = null
  if (body.price_mxn !== undefined && body.price_mxn !== null) {
    if (typeof body.price_mxn !== "string") return null
    if (body.price_mxn.trim() !== "") {
      mxn = parsePositiveDecimal(body.price_mxn)
      if (mxn === null) return null
    }
  }

  return {
    date,
    asset_id: assetId,
    price_usd: usd,
    price_mxn: mxn,
  }
}

function snapshotFrom(
  input: ParsedManualPrice,
  existing?: PriceSnapshot
): PriceSnapshot {
  return {
    id: existing?.id ?? makeId("snapshot"),
    date: input.date,
    asset_id: input.asset_id,
    price_usd: input.price_usd,
    price_mxn: input.price_mxn,
    provider: "manual",
    created_at: existing?.created_at ?? now(),
  }
}

function applyToLatest(store: PriceMockStore, snapshot: PriceSnapshot) {
  const item: LatestPrice = {
    asset_id: snapshot.asset_id,
    symbol: store.symbols[snapshot.asset_id] ?? snapshot.asset_id,
    date: snapshot.date,
    price_usd: snapshot.price_usd,
    price_mxn: snapshot.price_mxn,
    provider: "manual",
    is_manual: true,
    created_at: snapshot.created_at,
    stale: false,
  }
  const index = store.latest.findIndex(
    (price) => price.asset_id === snapshot.asset_id
  )
  if (index >= 0) {
    store.latest[index] = item
  } else {
    store.latest.push(item)
  }
}

function findManual(
  store: PriceMockStore,
  input: ParsedManualPrice
): PriceSnapshot | undefined {
  return store.snapshots.find(
    (snapshot) =>
      snapshot.provider === "manual" &&
      snapshot.date === input.date &&
      snapshot.asset_id === input.asset_id
  )
}

function refreshReport(assetIds: unknown, force: unknown): RefreshReport {
  const updated =
    Array.isArray(assetIds) && assetIds.length > 0 ? assetIds.length : 3
  return {
    refreshed_at: now(),
    updated,
    skipped: force === true ? 0 : 1,
    failures: [],
    provider_attempts: [
      { provider: "cmc", status: "ok" },
      { provider: "coingecko", status: "not_needed" },
    ],
  }
}

export function priceHandlers(
  store: PriceMockStore,
  options: PriceMockOptions = {}
) {
  const guard = () => (options.forbidden ? forbiddenResponse() : null)

  return [
    http.post("*/api/v1/prices/refresh", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      if (options.refreshUnavailable) return refreshFailedResponse()

      const body = await readBody(request)
      return HttpResponse.json(
        refreshReport(body?.asset_ids, body?.force)
      )
    }),

    http.post("*/api/v1/prices/snapshots", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      if (options.invalidPrice) return invalidPriceResponse()

      const input = parseManualBody(await readBody(request))
      if (!input) return invalidPriceResponse()

      if (options.createConflict || findManual(store, input)) {
        return conflictResponse()
      }

      const snapshot = snapshotFrom(input)
      store.snapshots.push(snapshot)
      applyToLatest(store, snapshot)
      return HttpResponse.json(snapshot, { status: 201 })
    }),

    http.put("*/api/v1/prices/snapshots", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      if (options.invalidPrice) return invalidPriceResponse()

      const input = parseManualBody(await readBody(request))
      if (!input) return invalidPriceResponse()

      const existing = findManual(store, input)
      const snapshot = snapshotFrom(input, existing)
      if (existing) {
        const index = store.snapshots.indexOf(existing)
        store.snapshots[index] = snapshot
      } else {
        store.snapshots.push(snapshot)
      }
      applyToLatest(store, snapshot)
      return HttpResponse.json(snapshot)
    }),

    http.get("*/api/v1/prices/latest", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked

      const url = new URL(request.url)
      const assetId = url.searchParams.get("asset_id")
      const asOf = url.searchParams.get("as_of") ?? SEEDED_DATE

      const items = store.latest.filter((price) => {
        if (assetId && price.asset_id !== assetId) return false
        return price.date <= asOf
      })

      return HttpResponse.json({
        as_of: asOf,
        stale: items.some((price) => price.stale),
        refresh_interval_hours: 24,
        items,
      })
    }),

    http.get("*/api/v1/prices/fx", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked

      const url = new URL(request.url)
      const asOf = url.searchParams.get("as_of")
      return HttpResponse.json({
        ...store.fx,
        date: asOf ?? store.fx.date,
      })
    }),
  ]
}
