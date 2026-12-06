import { http, HttpResponse } from "msw"

import {
  ASSET_KINDS_BY_CLASS,
  CUSTODIAN_TYPES,
  MAX_NAME_LENGTH,
  MAX_SYMBOL_LENGTH,
  catalogEntryName,
  defaultDecimals,
  isAssetClass,
  isAssetKind,
  isCatalogKind,
  type AssetClass,
  type AssetKind,
  type CatalogKind,
  type CustodianType,
} from "../domain/catalog"
import type {
  AssetRecord,
  CatalogListResponse,
  CatalogRecord,
  CategoryRecord,
  CustodianRecord,
} from "./types"

export type CatalogMockStore = {
  categories: CategoryRecord[]
  custodians: CustodianRecord[]
  assets: AssetRecord[]
}

export type CatalogMockOptions = {
  forbidden?: boolean
}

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

export function createCatalogMockStore(): CatalogMockStore {
  return {
    categories: [
      {
        id: "category-1",
        name: "Necesario",
        counts_as_real_spending: true,
        usage_count: 12,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "category-2",
        name: "Opcional",
        counts_as_real_spending: true,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "category-3",
        name: "Extraordinario",
        counts_as_real_spending: true,
        usage_count: 3,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "category-4",
        name: "Cultura",
        counts_as_real_spending: true,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
    ],
    custodians: [
      {
        id: "custodian-1",
        name: "Revolut",
        type: "bank",
        active: true,
        usage_count: 5,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "custodian-2",
        name: "Mercado Pago",
        type: "wallet",
        active: true,
        usage_count: 2,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "custodian-3",
        name: "Bitso",
        type: "exchange",
        active: true,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "custodian-4",
        name: "Tangem",
        type: "wallet",
        active: true,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
    ],
    assets: [
      {
        id: "asset-1",
        symbol: "MXN",
        class: "fiat",
        kind: null,
        decimals: 2,
        usage_count: 9,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "asset-2",
        symbol: "USD",
        class: "fiat",
        kind: null,
        decimals: 2,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "asset-3",
        symbol: "BTC",
        class: "crypto",
        kind: "coin",
        decimals: 8,
        usage_count: 4,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "asset-4",
        symbol: "USDC",
        class: "crypto",
        kind: "stablecoin",
        decimals: 8,
        usage_count: 2,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "asset-5",
        symbol: "PAXG",
        class: "commodity",
        kind: "metal",
        decimals: 8,
        usage_count: 0,
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
    ],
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

function notFoundResponse() {
  return problem(404, "catalog_not_found", "catalog entry not found")
}

function validationResponse(detail: string) {
  return problem(422, "validation_error", detail)
}

function duplicateNameResponse() {
  return problem(
    409,
    "duplicate_catalog_name",
    "a catalog entry with that name already exists"
  )
}

function duplicateSymbolResponse() {
  return problem(
    409,
    "duplicate_asset_symbol",
    "an asset with that symbol already exists"
  )
}

function inUseResponse(count: number) {
  return problem(
    409,
    "catalog_in_use",
    `catalog entry is in use in ${count} records`
  )
}

function charLength(value: string) {
  return Array.from(value).length
}

function normalizeName(raw: unknown): string | null {
  if (typeof raw !== "string") return null
  const value = raw.trim()
  if (!value || charLength(value) > MAX_NAME_LENGTH) return null
  return value
}

function normalizeSymbol(raw: unknown): string | null {
  if (typeof raw !== "string") return null
  const value = raw.trim().toUpperCase()
  if (!value || charLength(value) > MAX_SYMBOL_LENGTH) return null
  if (!/^[A-Z0-9._-]+$/.test(value)) return null
  return value
}

function parseCustodianType(raw: unknown): CustodianType | null {
  if (typeof raw !== "string") return null
  return (CUSTODIAN_TYPES as readonly string[]).includes(raw)
    ? (raw as CustodianType)
    : null
}

function parseAssetClass(raw: unknown): AssetClass | null {
  if (typeof raw !== "string") return null
  return isAssetClass(raw) ? raw : null
}

function parseAssetKind(
  raw: unknown,
  assetClass: AssetClass
): { ok: true; value: AssetKind | null } | { ok: false } {
  if (raw === undefined || raw === null) {
    return assetClass === "fiat"
      ? { ok: true, value: null }
      : { ok: false }
  }
  if (typeof raw !== "string" || !isAssetKind(raw)) {
    return { ok: false }
  }
  if (!ASSET_KINDS_BY_CLASS[assetClass].includes(raw)) {
    return { ok: false }
  }
  return { ok: true, value: raw }
}

function parseDecimals(
  raw: unknown,
  assetClass: AssetClass
): number | null {
  const value =
    raw === undefined || raw === null ? defaultDecimals(assetClass) : raw
  if (typeof value !== "number" || !Number.isInteger(value)) return null
  if (value < 0 || value > 8) return null
  if (assetClass === "fiat" && value !== 2) return null
  return value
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

function listEntries(
  store: CatalogMockStore,
  kind: CatalogKind
): CatalogRecord[] {
  if (kind === "categories") return store.categories
  if (kind === "custodians") return store.custodians
  return store.assets
}

function sortEntries(
  entries: CatalogRecord[],
  kind: CatalogKind
): CatalogRecord[] {
  return [...entries].sort((left, right) => {
    const leftValue =
      kind === "assets"
        ? catalogEntryName(left)
        : "name" in left
          ? left.name
          : catalogEntryName(left)
    const rightValue =
      kind === "assets"
        ? catalogEntryName(right)
        : "name" in right
          ? right.name
          : catalogEntryName(right)
    return leftValue.localeCompare(rightValue, "es", { sensitivity: "base" })
  })
}

export function catalogHandlers(
  store: CatalogMockStore,
  options: CatalogMockOptions = {}
) {
  const guard = () =>
    options.forbidden ? forbiddenResponse() : null

  return [
    http.get<{ kind: string }>(
      "*/api/v1/admin/catalogs/:kind",
      ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        if (!params.kind || !isCatalogKind(params.kind)) {
          return problem(404, "not_found", "unknown catalog kind")
        }

        const url = new URL(request.url)
        const q = (url.searchParams.get("q") ?? "").trim().toLowerCase()
        const rawLimit = Number(url.searchParams.get("limit") ?? 100)
        const rawOffset = Number(url.searchParams.get("offset") ?? 0)
        const limit = Math.min(
          Math.max(Number.isFinite(rawLimit) ? rawLimit : 100, 1),
          500
        )
        const offset = Math.max(
          Number.isFinite(rawOffset) ? rawOffset : 0,
          0
        )

        const filtered = listEntries(store, params.kind).filter((entry) =>
          q ? catalogEntryName(entry).toLowerCase().includes(q) : true
        )
        const sorted = sortEntries(filtered, params.kind)
        const body: CatalogListResponse<CatalogRecord> = {
          items: sorted.slice(offset, offset + limit),
          total: sorted.length,
          limit,
          offset,
        }
        return HttpResponse.json(body)
      }
    ),

    http.post<{ kind: string }>(
      "*/api/v1/admin/catalogs/:kind",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        if (!params.kind || !isCatalogKind(params.kind)) {
          return problem(404, "not_found", "unknown catalog kind")
        }
        const body = await readBody(request)
        if (!body) return validationResponse("invalid request body")

        if (params.kind === "categories") {
          const name = normalizeName(body.name)
          if (!name) return validationResponse("invalid name")
          if (
            store.categories.some(
              (entry) => entry.name.toLowerCase() === name.toLowerCase()
            )
          ) {
            return duplicateNameResponse()
          }
          const entry: CategoryRecord = {
            id: makeId("category"),
            name,
            counts_as_real_spending:
              typeof body.counts_as_real_spending === "boolean"
                ? body.counts_as_real_spending
                : true,
            usage_count: 0,
            created_at: now(),
            updated_at: now(),
          }
          store.categories.push(entry)
          return HttpResponse.json(entry, { status: 201 })
        }

        if (params.kind === "custodians") {
          const name = normalizeName(body.name)
          const type = parseCustodianType(body.type)
          if (!name) return validationResponse("invalid name")
          if (!type) return validationResponse("invalid custodian type")
          if (
            store.custodians.some(
              (entry) => entry.name.toLowerCase() === name.toLowerCase()
            )
          ) {
            return duplicateNameResponse()
          }
          const entry: CustodianRecord = {
            id: makeId("custodian"),
            name,
            type,
            active: typeof body.active === "boolean" ? body.active : true,
            usage_count: 0,
            created_at: now(),
            updated_at: now(),
          }
          store.custodians.push(entry)
          return HttpResponse.json(entry, { status: 201 })
        }

        const symbol = normalizeSymbol(body.symbol)
        const assetClass = parseAssetClass(body.class)
        if (!symbol) return validationResponse("invalid symbol")
        if (!assetClass) return validationResponse("invalid asset class")
        const kind = parseAssetKind(body.kind, assetClass)
        if (!kind.ok) return validationResponse("invalid asset kind")
        const decimals = parseDecimals(body.decimals, assetClass)
        if (decimals === null) return validationResponse("invalid decimals")
        if (
          store.assets.some(
            (entry) => entry.symbol.toLowerCase() === symbol.toLowerCase()
          )
        ) {
          return duplicateSymbolResponse()
        }
        const entry: AssetRecord = {
          id: makeId("asset"),
          symbol,
          class: assetClass,
          kind: kind.value,
          decimals,
          usage_count: 0,
          created_at: now(),
          updated_at: now(),
        }
        store.assets.push(entry)
        return HttpResponse.json(entry, { status: 201 })
      }
    ),

    http.patch<{ kind: string; id: string }>(
      "*/api/v1/admin/catalogs/:kind/:id",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        if (!params.kind || !isCatalogKind(params.kind)) {
          return problem(404, "not_found", "unknown catalog kind")
        }
        const body = await readBody(request)
        if (!body) return validationResponse("invalid request body")
        const id = params.id

        if (params.kind === "categories") {
          const index = store.categories.findIndex((entry) => entry.id === id)
          if (index < 0) return notFoundResponse()
          const current = store.categories[index]
          let name = current.name
          if ("name" in body) {
            const normalized = normalizeName(body.name)
            if (!normalized) return validationResponse("invalid name")
            name = normalized
          }
          if (
            store.categories.some(
              (entry) =>
                entry.id !== id &&
                entry.name.toLowerCase() === name.toLowerCase()
            )
          ) {
            return duplicateNameResponse()
          }
          const updated: CategoryRecord = {
            ...current,
            name,
            counts_as_real_spending:
              typeof body.counts_as_real_spending === "boolean"
                ? body.counts_as_real_spending
                : current.counts_as_real_spending,
            updated_at: now(),
          }
          store.categories[index] = updated
          return HttpResponse.json(updated)
        }

        if (params.kind === "custodians") {
          const index = store.custodians.findIndex((entry) => entry.id === id)
          if (index < 0) return notFoundResponse()
          const current = store.custodians[index]
          let name = current.name
          if ("name" in body) {
            const normalized = normalizeName(body.name)
            if (!normalized) return validationResponse("invalid name")
            name = normalized
          }
          let type = current.type
          if ("type" in body) {
            const parsed = parseCustodianType(body.type)
            if (!parsed) return validationResponse("invalid custodian type")
            type = parsed
          }
          if (
            store.custodians.some(
              (entry) =>
                entry.id !== id &&
                entry.name.toLowerCase() === name.toLowerCase()
            )
          ) {
            return duplicateNameResponse()
          }
          const updated: CustodianRecord = {
            ...current,
            name,
            type,
            active:
              typeof body.active === "boolean" ? body.active : current.active,
            updated_at: now(),
          }
          store.custodians[index] = updated
          return HttpResponse.json(updated)
        }

        const index = store.assets.findIndex((entry) => entry.id === id)
        if (index < 0) return notFoundResponse()
        const current = store.assets[index]
        let symbol = current.symbol
        if ("symbol" in body) {
          const normalized = normalizeSymbol(body.symbol)
          if (!normalized) return validationResponse("invalid symbol")
          symbol = normalized
        }
        const assetClass =
          "class" in body ? parseAssetClass(body.class) : current.class
        if (!assetClass) return validationResponse("invalid asset class")
        let kind = current.kind
        if ("kind" in body) {
          const parsed = parseAssetKind(body.kind, assetClass)
          if (!parsed.ok) return validationResponse("invalid asset kind")
          kind = parsed.value
        } else if (
          kind !== null &&
          !ASSET_KINDS_BY_CLASS[assetClass].includes(kind)
        ) {
          return validationResponse("invalid asset kind")
        } else if (kind === null && assetClass !== "fiat") {
          return validationResponse("invalid asset kind")
        }
        const decimals =
          "decimals" in body
            ? parseDecimals(body.decimals, assetClass)
            : parseDecimals(current.decimals, assetClass)
        if (decimals === null) return validationResponse("invalid decimals")
        if (
          store.assets.some(
            (entry) =>
              entry.id !== id &&
              entry.symbol.toLowerCase() === symbol.toLowerCase()
          )
        ) {
          return duplicateSymbolResponse()
        }
        const updated: AssetRecord = {
          ...current,
          symbol,
          class: assetClass,
          kind,
          decimals,
          updated_at: now(),
        }
        store.assets[index] = updated
        return HttpResponse.json(updated)
      }
    ),

    http.delete<{ kind: string; id: string }>(
      "*/api/v1/admin/catalogs/:kind/:id",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        if (!params.kind || !isCatalogKind(params.kind)) {
          return problem(404, "not_found", "unknown catalog kind")
        }
        const entries = listEntries(store, params.kind)
        const index = entries.findIndex((entry) => entry.id === params.id)
        if (index < 0) return notFoundResponse()
        const usage = entries[index].usage_count ?? 0
        if (usage > 0) return inUseResponse(usage)
        entries.splice(index, 1)
        return new HttpResponse(null, { status: 204 })
      }
    ),
  ]
}

