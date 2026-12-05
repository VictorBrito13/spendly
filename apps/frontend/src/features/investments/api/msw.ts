import { http, HttpResponse } from "msw"

import {
  INVESTMENT_OP_TYPES,
  isInvestmentOpType,
  type InvestmentOpType,
} from "../domain/investment"
import type {
  AssetOption,
  CustodianOption,
  CustodianPortfolioResponse,
  InvestmentOperation,
  PortfolioResponse,
} from "./types"

const SEEDED_AT = "2026-12-04T12:00:00Z"

let nextId = 1

function makeId(prefix: string) {
  const id = `${prefix}-${nextId}`
  nextId += 1
  return id
}

function now() {
  return new Date().toISOString()
}

const SEEDED_ASSETS: AssetOption[] = [
  {
    id: "asset-mxn",
    symbol: "MXN",
    class: "fiat",
    kind: null,
    decimals: 2,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
  {
    id: "asset-usdc",
    symbol: "USDC",
    class: "crypto",
    kind: "stablecoin",
    decimals: 8,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
  {
    id: "asset-btc",
    symbol: "BTC",
    class: "crypto",
    kind: "coin",
    decimals: 8,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
  {
    id: "asset-paxg",
    symbol: "PAXG",
    class: "commodity",
    kind: "metal",
    decimals: 8,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
]

const SEEDED_CUSTODIANS: CustodianOption[] = [
  {
    id: "custodian-bitso",
    name: "Bitso",
    type: "exchange",
    active: true,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
  {
    id: "custodian-tangem",
    name: "Tangem",
    type: "wallet",
    active: true,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
  {
    id: "custodian-revolut",
    name: "Revolut",
    type: "bank",
    active: true,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
  },
]

function seededOperation(
  partial: Partial<InvestmentOperation> &
    Pick<InvestmentOperation, "id" | "date" | "asset_id" | "type" | "quantity">
): InvestmentOperation {
  return {
    fiat_amount: null,
    fiat_currency: "MXN",
    price_usd: null,
    fee_usd: "0",
    custodian_id: null,
    custodian_to_id: null,
    conversion_id: null,
    note: null,
    source: "manual",
    external_id: null,
    created_at: SEEDED_AT,
    updated_at: SEEDED_AT,
    deleted_at: null,
    ...partial,
  }
}

function seededOperations(): InvestmentOperation[] {
  return [
    seededOperation({
      id: "op-btc-buy",
      date: "2026-11-01",
      asset_id: "asset-btc",
      type: "buy",
      quantity: "0.01",
      fiat_amount: "11000",
      price_usd: "60000",
      fee_usd: "5",
      custodian_id: "custodian-bitso",
      note: "Compra inicial",
    }),
    seededOperation({
      id: "op-mxn-buy",
      date: "2026-11-05",
      asset_id: "asset-mxn",
      type: "buy",
      quantity: "25133.54",
      fiat_amount: "25133.54",
      custodian_id: null,
      note: "Aporte mensual",
    }),
  ]
}

export function seededPortfolio(): PortfolioResponse {
  return {
    as_of: "2026-12-04",
    currency: "MXN",
    priced_at: "2026-12-04",
    stale_prices: [],
    unpriced_assets: [],
    net_invested_mxn: "53983.91",
    total_value: "50656.95",
    total_value_usd: "2762.10",
    total_value_mxn: "50656.95",
    pnl_mxn: "-3326.96",
    realized_pnl_mxn: "-1144.67",
    unrealized_pnl_mxn: "-2182.29",
    return_pct: "-6.16",
    fees_usd_total: "12.50",
    fees_mxn_total: "229.25",
    liquid_value_mxn: "26100.67",
    volatile_value_mxn: "24556.28",
    liquid_pct: "51.52",
    volatile_pct: "48.48",
    estimated_fx: false,
    warnings: [],
    by_asset: [
      {
        asset_id: "asset-mxn",
        symbol: "MXN",
        class: "fiat",
        kind: null,
        quantity: "25133.54",
        price_usd: "0.0545",
        price_date: "2026-12-04",
        value: "25133.54",
        value_usd: "1370.42",
        value_mxn: "25133.54",
        wac_usd: "0.0545",
        net_invested_mxn: "25133.54",
        pnl_mxn: "0.00",
        realized_pnl_mxn: "0.00",
        unrealized_pnl_mxn: "0.00",
        share_pct: "49.62",
        liquid: true,
        unpriced: false,
      },
      {
        asset_id: "asset-usdc",
        symbol: "USDC",
        class: "crypto",
        kind: "stablecoin",
        quantity: "967.13",
        price_usd: "1",
        price_date: "2026-12-04",
        value: "967.13",
        value_usd: "52.73",
        value_mxn: "967.13",
        wac_usd: "1",
        net_invested_mxn: "967.13",
        pnl_mxn: "0.00",
        realized_pnl_mxn: "0.00",
        unrealized_pnl_mxn: "0.00",
        share_pct: "1.91",
        liquid: true,
        unpriced: false,
      },
      {
        asset_id: "asset-btc",
        symbol: "BTC",
        class: "crypto",
        kind: "coin",
        quantity: "0.00643065",
        price_usd: "77492.30",
        price_date: "2026-12-04",
        value: "7552.84",
        value_usd: "411.82",
        value_mxn: "7552.84",
        wac_usd: "77740.54",
        net_invested_mxn: "12000.00",
        pnl_mxn: "-2000.00",
        realized_pnl_mxn: "-1144.67",
        unrealized_pnl_mxn: "-855.33",
        share_pct: "14.91",
        liquid: false,
        unpriced: false,
      },
      {
        asset_id: "asset-paxg",
        symbol: "PAXG",
        class: "commodity",
        kind: "metal",
        quantity: "4.20",
        price_usd: "220.72",
        price_date: "2026-12-04",
        value: "17003.44",
        value_usd: "927.12",
        value_mxn: "17003.44",
        wac_usd: "224.70",
        net_invested_mxn: "18883.24",
        pnl_mxn: "-1326.96",
        realized_pnl_mxn: "0.00",
        unrealized_pnl_mxn: "-1326.96",
        share_pct: "33.57",
        liquid: false,
        unpriced: false,
      },
    ],
    by_class: [
      { class: "fiat", value_mxn: "25133.54", share_pct: "49.62" },
      { class: "crypto", value_mxn: "8519.97", share_pct: "16.82" },
      { class: "commodity", value_mxn: "17003.44", share_pct: "33.57" },
    ],
  }
}

export function seededCustodianPortfolio(): CustodianPortfolioResponse {
  return {
    as_of: "2026-12-04",
    total_value_usd: "2762.10",
    total_value_mxn: "50656.95",
    custodians: [
      {
        custodian_id: "custodian-bitso",
        custodian_name: "Bitso",
        value_usd: "463.99",
        value_mxn: "8510.22",
        share_pct: "16.80",
      },
      {
        custodian_id: "custodian-tangem",
        custodian_name: "Tangem",
        value_usd: "927.12",
        value_mxn: "17003.44",
        share_pct: "33.57",
      },
      {
        custodian_id: null,
        custodian_name: null,
        value_usd: "1370.99",
        value_mxn: "25143.29",
        share_pct: "49.63",
      },
    ],
  }
}

export function emptyPortfolio(): PortfolioResponse {
  return {
    as_of: "2026-12-04",
    currency: "MXN",
    priced_at: null,
    stale_prices: [],
    unpriced_assets: [],
    net_invested_mxn: "0.00",
    total_value: "0.00",
    total_value_usd: "0.00",
    total_value_mxn: "0.00",
    pnl_mxn: "0.00",
    realized_pnl_mxn: "0.00",
    unrealized_pnl_mxn: "0.00",
    return_pct: null,
    fees_usd_total: "0.00",
    fees_mxn_total: "0.00",
    liquid_value_mxn: "0.00",
    volatile_value_mxn: "0.00",
    liquid_pct: "0.00",
    volatile_pct: "0.00",
    estimated_fx: false,
    warnings: [],
    by_asset: [],
    by_class: [],
  }
}

export function emptyCustodianPortfolio(): CustodianPortfolioResponse {
  return {
    as_of: "2026-12-04",
    total_value_usd: "0.00",
    total_value_mxn: "0.00",
    custodians: [],
  }
}

export type InvestmentMockStore = {
  operations: InvestmentOperation[]
  assets: AssetOption[]
  custodians: CustodianOption[]
  portfolio: PortfolioResponse
  custodianPortfolio: CustodianPortfolioResponse
}

export type InvestmentMockOptions = {
  unauthorized?: boolean
}

export function createInvestmentMockStore(
  options: { empty?: boolean } = {}
): InvestmentMockStore {
  if (options.empty) {
    return {
      operations: [],
      assets: [...SEEDED_ASSETS],
      custodians: [...SEEDED_CUSTODIANS],
      portfolio: emptyPortfolio(),
      custodianPortfolio: emptyCustodianPortfolio(),
    }
  }

  return {
    operations: seededOperations(),
    assets: [...SEEDED_ASSETS],
    custodians: [...SEEDED_CUSTODIANS],
    portfolio: seededPortfolio(),
    custodianPortfolio: seededCustodianPortfolio(),
  }
}

function problem(status: number, code: string, detail: string) {
  return HttpResponse.json(
    { type: "about:blank", title: code, status, code, detail },
    { status }
  )
}

function unauthorizedResponse() {
  return problem(401, "unauthorized", "authentication required")
}

function notFoundResponse() {
  return problem(
    404,
    "investment_op_not_found",
    "investment operation not found"
  )
}

function insufficientPositionResponse() {
  return problem(
    409,
    "insufficient_position",
    "the operation would leave a negative position"
  )
}

function invalidOperationResponse(detail: string) {
  return problem(422, "invalid_operation", detail)
}

function invalidTransferResponse(detail: string) {
  return problem(422, "invalid_transfer", detail)
}

function unsupportedCurrencyResponse(currency: string) {
  return problem(
    422,
    "unsupported_currency",
    `unsupported fiat currency: ${currency}`
  )
}

function forbiddenResponse() {
  return problem(403, "forbidden", "imported operations are read-only")
}

function assetNotFoundResponse() {
  return problem(422, "asset_not_found", "asset not found")
}

function custodianNotFoundResponse() {
  return problem(422, "custodian_not_found", "custodian not found")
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

function liveOperations(store: InvestmentMockStore) {
  return store.operations.filter((operation) => operation.deleted_at === null)
}

function sortOperations(operations: InvestmentOperation[]) {
  return [...operations].sort((left, right) => {
    if (left.date !== right.date) return left.date.localeCompare(right.date)
    if (left.created_at !== right.created_at) {
      return left.created_at.localeCompare(right.created_at)
    }
    return left.id.localeCompare(right.id)
  })
}

function timelineViolation(operations: InvestmentOperation[]) {
  const running = new Map<string, number>()
  for (const operation of sortOperations(operations)) {
    const current = running.get(operation.asset_id) ?? 0
    const quantity = Number(operation.quantity)
    let next = current + Math.abs(quantity)

    if (operation.type === "sell" || operation.type === "conversion_out") {
      next = current - quantity
    } else if (operation.type === "adjustment") {
      next = current + quantity
    }

    if (next < 0) return operation
    running.set(operation.asset_id, next)
  }
  return null
}

function validateOperationShape(
  operation: InvestmentOperation,
  store: InvestmentMockStore
): ReturnType<typeof problem> | null {
  if (!isInvestmentOpType(operation.type)) {
    return invalidOperationResponse("unknown operation type")
  }
  if (operation.fiat_currency !== "MXN") {
    return unsupportedCurrencyResponse(operation.fiat_currency)
  }
  if (!store.assets.some((asset) => asset.id === operation.asset_id)) {
    return assetNotFoundResponse()
  }
  if (
    operation.custodian_id &&
    !store.custodians.some((item) => item.id === operation.custodian_id)
  ) {
    return custodianNotFoundResponse()
  }
  if (
    operation.custodian_to_id &&
    !store.custodians.some((item) => item.id === operation.custodian_to_id)
  ) {
    return custodianNotFoundResponse()
  }

  const quantity = Number(operation.quantity)
  const fee = Number(operation.fee_usd)
  if (!Number.isFinite(quantity) || !Number.isFinite(fee) || fee < 0) {
    return invalidOperationResponse("invalid quantity or fee")
  }

  if (operation.type === "adjustment") {
    if (quantity === 0) {
      return invalidOperationResponse("adjustment quantity must be non-zero")
    }
    if (!operation.note || operation.note.trim() === "") {
      return invalidOperationResponse(
        "adjustment requires a non-empty note reason"
      )
    }
  } else if (!(quantity > 0)) {
    return invalidOperationResponse("quantity must be positive")
  }

  if (operation.type === "transfer") {
    if (!operation.custodian_id || !operation.custodian_to_id) {
      return invalidTransferResponse(
        "transfer requires both origin and destination custodians"
      )
    }
    if (operation.custodian_id === operation.custodian_to_id) {
      return invalidTransferResponse(
        "transfer origin and destination must differ"
      )
    }
    if (operation.fiat_amount !== null || operation.price_usd !== null) {
      return invalidTransferResponse(
        "transfer must not carry a fiat amount or price"
      )
    }
  } else if (operation.custodian_to_id !== null) {
    return invalidOperationResponse(
      "custodian_to_id is only valid for transfers"
    )
  }

  if (
    (operation.type === "bonus" || operation.type === "yield") &&
    operation.fiat_amount !== null &&
    Number(operation.fiat_amount) !== 0
  ) {
    return invalidOperationResponse("bonus/yield must have zero cash cost")
  }

  if (
    (operation.type === "conversion_in" ||
      operation.type === "conversion_out") &&
    operation.fiat_amount !== null
  ) {
    return invalidOperationResponse(
      "conversions must not carry a fiat amount"
    )
  }

  return null
}

function filterOperations(
  store: InvestmentMockStore,
  url: URL
): InvestmentOperation[] {
  const from = url.searchParams.get("from")
  const to = url.searchParams.get("to")
  const assetId = url.searchParams.get("asset_id")
  const custodianId = url.searchParams.get("custodian_id")
  const type = url.searchParams.get("type")
  const cursor = url.searchParams.get("cursor")
  const rawLimit = Number(url.searchParams.get("limit") ?? 0)
  const limit = Number.isFinite(rawLimit) && rawLimit > 0 ? rawLimit : 0

  let items = sortOperations(liveOperations(store)).filter((operation) => {
    if (from && operation.date < from) return false
    if (to && operation.date > to) return false
    if (assetId && operation.asset_id !== assetId) return false
    if (
      custodianId &&
      operation.custodian_id !== custodianId &&
      operation.custodian_to_id !== custodianId
    ) {
      return false
    }
    if (type && operation.type !== type) return false
    return true
  })

  if (cursor) {
    const index = items.findIndex((operation) => operation.id === cursor)
    if (index >= 0) items = items.slice(index + 1)
  }

  if (limit > 0 && items.length > limit) {
    const page = items.slice(0, limit)
    return page
  }
  return items
}

function parseCustodian(raw: unknown): string | null {
  return typeof raw === "string" && raw !== "" ? raw : null
}

function buildOperation(
  body: Record<string, unknown>,
  store: InvestmentMockStore,
  existing?: InvestmentOperation
): InvestmentOperation | ReturnType<typeof problem> {
  const type = (body.type as InvestmentOpType | undefined) ?? existing?.type
  if (!type || !isInvestmentOpType(type)) {
    return invalidOperationResponse("unknown operation type")
  }
  if (!INVESTMENT_OP_TYPES.includes(type)) {
    return invalidOperationResponse("unknown operation type")
  }

  const date =
    typeof body.date === "string" ? body.date : existing?.date ?? ""
  const assetId =
    typeof body.asset_id === "string"
      ? body.asset_id
      : existing?.asset_id ?? ""
  const quantity =
    typeof body.quantity === "string"
      ? body.quantity
      : String(existing?.quantity ?? "")

  if (!date || !assetId || !/^-?\d+(\.\d+)?$/.test(quantity)) {
    return invalidOperationResponse("invalid operation body")
  }

  const fiatCurrency =
    typeof body.fiat_currency === "string"
      ? body.fiat_currency
      : existing?.fiat_currency ?? "MXN"
  if (fiatCurrency !== "MXN") {
    return unsupportedCurrencyResponse(fiatCurrency)
  }

  const has = (key: string) => Object.prototype.hasOwnProperty.call(body, key)
  const optionalString = (key: string, fallback: string | null) => {
    if (!has(key)) return fallback
    const value = body[key]
    if (value === null || value === "") return null
    return typeof value === "string" ? value : fallback
  }

  return {
    id: existing?.id ?? makeId("op"),
    date,
    asset_id: assetId,
    type,
    quantity,
    fiat_amount: optionalString("fiat_amount", existing?.fiat_amount ?? null),
    fiat_currency: fiatCurrency,
    price_usd: optionalString("price_usd", existing?.price_usd ?? null),
    fee_usd: has("fee_usd")
      ? String(body.fee_usd ?? "0")
      : existing?.fee_usd ?? "0",
    custodian_id: has("custodian_id")
      ? parseCustodian(body.custodian_id)
      : existing?.custodian_id ?? null,
    custodian_to_id: has("custodian_to_id")
      ? parseCustodian(body.custodian_to_id)
      : existing?.custodian_to_id ?? null,
    conversion_id: existing?.conversion_id ?? null,
    note: optionalString("note", existing?.note ?? null),
    source: existing?.source ?? "manual",
    external_id: existing?.external_id ?? null,
    created_at: existing?.created_at ?? now(),
    updated_at: now(),
    deleted_at: existing?.deleted_at ?? null,
  }
}

export function investmentHandlers(
  store: InvestmentMockStore,
  options: InvestmentMockOptions = {}
) {
  const guard = () =>
    options.unauthorized ? unauthorizedResponse() : null

  return [
    http.get("*/api/v1/assets", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const q = (url.searchParams.get("q") ?? "").trim().toLowerCase()
      const items = store.assets.filter((asset) =>
        q ? asset.symbol.toLowerCase().includes(q) : true
      )
      return HttpResponse.json({
        items,
        total: items.length,
        limit: items.length,
        offset: 0,
      })
    }),

    http.get("*/api/v1/custodians", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const q = (url.searchParams.get("q") ?? "").trim().toLowerCase()
      const items = store.custodians.filter((custodian) =>
        q ? custodian.name.toLowerCase().includes(q) : true
      )
      return HttpResponse.json({
        items,
        total: items.length,
        limit: items.length,
        offset: 0,
      })
    }),

    http.get("*/api/v1/investments/portfolio/custodians", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const asOf = url.searchParams.get("as_of")
      return HttpResponse.json({
        ...store.custodianPortfolio,
        as_of: asOf ?? store.custodianPortfolio.as_of,
      })
    }),

    http.get("*/api/v1/investments/portfolio", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const asOf = url.searchParams.get("as_of")
      const currency = url.searchParams.get("currency") ?? "MXN"
      const totalValue =
        currency === "USD"
          ? store.portfolio.total_value_usd
          : store.portfolio.total_value_mxn
      return HttpResponse.json({
        ...store.portfolio,
        as_of: asOf ?? store.portfolio.as_of,
        currency,
        total_value: totalValue,
      })
    }),

    http.get("*/api/v1/investments/operations", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const items = filterOperations(store, new URL(request.url))
      return HttpResponse.json({ items, next_cursor: null })
    }),

    http.get<{ id: string }>(
      "*/api/v1/investments/operations/:id",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const operation = store.operations.find(
          (item) => item.id === params.id && item.deleted_at === null
        )
        if (!operation) return notFoundResponse()
        return HttpResponse.json(operation)
      }
    ),

    http.post("*/api/v1/investments/operations", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const body = await readBody(request)
      if (!body) return invalidOperationResponse("invalid operation body")

      const operation = buildOperation(body, store)
      if (!("id" in operation)) return operation

      const shapeError = validateOperationShape(operation, store)
      if (shapeError) return shapeError

      const timeline = [...liveOperations(store), operation]
      if (timelineViolation(timeline)) return insufficientPositionResponse()

      store.operations.push(operation)
      return HttpResponse.json(operation, { status: 201 })
    }),

    http.patch<{ id: string }>(
      "*/api/v1/investments/operations/:id",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const index = store.operations.findIndex(
          (item) => item.id === params.id && item.deleted_at === null
        )
        if (index < 0) return notFoundResponse()
        const current = store.operations[index]
        if (current.source !== "manual") return forbiddenResponse()

        const body = await readBody(request)
        if (!body) return invalidOperationResponse("invalid operation body")

        const updated = buildOperation(body, store, current)
        if (!("id" in updated)) return updated

        const shapeError = validateOperationShape(updated, store)
        if (shapeError) return shapeError

        const timeline = [
          ...liveOperations(store).filter((item) => item.id !== current.id),
          updated,
        ]
        if (timelineViolation(timeline)) return insufficientPositionResponse()

        store.operations[index] = updated
        return HttpResponse.json(updated)
      }
    ),

    http.delete<{ id: string }>(
      "*/api/v1/investments/operations/:id",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const index = store.operations.findIndex(
          (item) => item.id === params.id && item.deleted_at === null
        )
        if (index < 0) return notFoundResponse()
        const current = store.operations[index]
        if (current.source !== "manual") return forbiddenResponse()

        const timeline = liveOperations(store).filter(
          (item) => item.id !== current.id
        )
        if (timelineViolation(timeline)) return insufficientPositionResponse()

        store.operations[index] = {
          ...current,
          deleted_at: now(),
          updated_at: now(),
        }
        return new HttpResponse(null, { status: 204 })
      }
    ),

    http.post("*/api/v1/investments/conversions", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const body = await readBody(request)
      if (!body) return invalidOperationResponse("invalid conversion body")

      const date = typeof body.date === "string" ? body.date : ""
      const outAssetId =
        typeof body.out_asset_id === "string" ? body.out_asset_id : ""
      const inAssetId =
        typeof body.in_asset_id === "string" ? body.in_asset_id : ""
      const outQuantity = String(body.out_quantity ?? "")
      const inQuantity = String(body.in_quantity ?? "")

      if (!date || !outAssetId || !inAssetId) {
        return invalidOperationResponse("invalid conversion body")
      }
      if (outAssetId === inAssetId) {
        return invalidOperationResponse("conversion assets must differ")
      }
      if (!(Number(outQuantity) > 0) || !(Number(inQuantity) > 0)) {
        return invalidOperationResponse("quantities must be positive")
      }
      if (!store.assets.some((asset) => asset.id === outAssetId)) {
        return assetNotFoundResponse()
      }
      if (!store.assets.some((asset) => asset.id === inAssetId)) {
        return assetNotFoundResponse()
      }
      const custodianId = parseCustodian(body.custodian_id)
      if (
        custodianId &&
        !store.custodians.some((item) => item.id === custodianId)
      ) {
        return custodianNotFoundResponse()
      }

      const fee =
        typeof body.fee_usd === "string" && body.fee_usd !== ""
          ? body.fee_usd
          : "0"
      if (Number(fee) < 0) {
        return invalidOperationResponse("invalid fee")
      }

      const valueUsd =
        typeof body.value_usd === "string" && body.value_usd !== ""
          ? Number(body.value_usd)
          : Number(body.price_usd ?? 0) * Number(inQuantity)
      const outPrice =
        valueUsd > 0 && Number(outQuantity) > 0
          ? String(valueUsd / Number(outQuantity))
          : null
      const inPrice =
        valueUsd > 0 && Number(inQuantity) > 0
          ? String(valueUsd / Number(inQuantity))
          : null

      const conversionId = makeId("conversion")
      const timestamp = now()
      const note = typeof body.note === "string" ? body.note : null
      const out = seededOperation({
        id: makeId("op"),
        date,
        asset_id: outAssetId,
        type: "conversion_out",
        quantity: outQuantity,
        price_usd: outPrice,
        fee_usd: fee,
        custodian_id: custodianId,
        conversion_id: conversionId,
        note,
        created_at: timestamp,
        updated_at: timestamp,
      })
      const incoming = seededOperation({
        id: makeId("op"),
        date,
        asset_id: inAssetId,
        type: "conversion_in",
        quantity: inQuantity,
        price_usd: inPrice,
        custodian_id: custodianId,
        conversion_id: conversionId,
        note,
        created_at: timestamp,
        updated_at: timestamp,
      })

      const shapeError =
        validateOperationShape(out, store) ??
        validateOperationShape(incoming, store)
      if (shapeError) return shapeError

      const timeline = [...liveOperations(store), out, incoming]
      if (timelineViolation(timeline)) return insufficientPositionResponse()

      store.operations.push(out, incoming)
      return HttpResponse.json(
        { conversion_id: conversionId, out, in: incoming },
        { status: 201 }
      )
    }),
  ]
}
