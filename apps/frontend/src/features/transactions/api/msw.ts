import { HttpResponse, http } from "msw"

import { isValidIsoDate, parseAmountInput } from "../domain/format"
import {
  MAX_NOTE_LENGTH,
  MAX_PAGE_LIMIT,
  isTransactionSource,
  isTransactionType,
  type TransactionSource,
  type TransactionType,
} from "../domain/types"
import type {
  CatalogOption,
  CustodianOption,
  TransactionDto,
} from "./types"

export type TransactionMockStore = {
  transactions: TransactionDto[]
  categories: CatalogOption[]
  custodians: CustodianOption[]
  nextId: number
}

export type TransactionMockOptions = {
  unauthorized?: boolean
}

const SEEDED_AT = "2026-12-04T12:00:00Z"
const CURRENCY = "MXN"

const CREATE_FIELDS = new Set([
  "type",
  "amount",
  "currency",
  "date",
  "category_id",
  "custodian_id",
  "custodian_to_id",
  "note",
])

const UPDATE_FIELDS = CREATE_FIELDS

export function createTransactionMockStore(): TransactionMockStore {
  return {
    transactions: [
      {
        id: "10000000-0000-4000-8000-000000000001",
        type: "expense",
        amount: "145.00",
        currency: CURRENCY,
        date: "2026-12-05",
        category_id: "ca000000-0000-4000-8000-000000000001",
        custodian_id: "c0000000-0000-4000-8000-000000000001",
        custodian_to_id: null,
        note: "Comida",
        source: "manual",
        external_id: null,
        status: "confirmed",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "10000000-0000-4000-8000-000000000002",
        type: "transfer",
        amount: "1000.00",
        currency: CURRENCY,
        date: "2026-12-05",
        category_id: null,
        custodian_id: "c0000000-0000-4000-8000-000000000001",
        custodian_to_id: "c0000000-0000-4000-8000-000000000003",
        note: "Retiro Bitso",
        source: "bitso",
        external_id: null,
        status: "confirmed",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "10000000-0000-4000-8000-000000000003",
        type: "income",
        amount: "13000.00",
        currency: CURRENCY,
        date: "2026-12-03",
        category_id: null,
        custodian_id: "c0000000-0000-4000-8000-000000000001",
        custodian_to_id: null,
        note: "Pago nómina",
        source: "manual",
        external_id: null,
        status: "confirmed",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "10000000-0000-4000-8000-000000000004",
        type: "expense",
        amount: "850.50",
        currency: CURRENCY,
        date: "2026-12-02",
        category_id: "ca000000-0000-4000-8000-000000000002",
        custodian_id: "c0000000-0000-4000-8000-000000000002",
        custodian_to_id: null,
        note: "Súper",
        source: "import",
        external_id: "import-1",
        status: "confirmed",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "10000000-0000-4000-8000-000000000005",
        type: "expense",
        amount: "240.00",
        currency: CURRENCY,
        date: "2026-12-01",
        category_id: null,
        custodian_id: "c0000000-0000-4000-8000-000000000004",
        custodian_to_id: null,
        note: null,
        source: "onchain",
        external_id: null,
        status: "pending",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
      {
        id: "10000000-0000-4000-8000-000000000006",
        type: "expense",
        amount: "200.00",
        currency: CURRENCY,
        date: "2025-11-15",
        category_id: "ca000000-0000-4000-8000-000000000003",
        custodian_id: null,
        custodian_to_id: null,
        note: "Cine",
        source: "manual",
        external_id: null,
        status: "confirmed",
        created_at: SEEDED_AT,
        updated_at: SEEDED_AT,
      },
    ],
    categories: [
      {
        id: "ca000000-0000-4000-8000-000000000001",
        name: "Necesario",
      },
      {
        id: "ca000000-0000-4000-8000-000000000002",
        name: "Opcional",
      },
      {
        id: "ca000000-0000-4000-8000-000000000003",
        name: "Cultura",
      },
    ],
    custodians: [
      {
        id: "c0000000-0000-4000-8000-000000000001",
        name: "Revolut",
        type: "bank",
        active: true,
      },
      {
        id: "c0000000-0000-4000-8000-000000000002",
        name: "Mercado Pago",
        type: "wallet",
        active: true,
      },
      {
        id: "c0000000-0000-4000-8000-000000000003",
        name: "Bitso",
        type: "exchange",
        active: true,
      },
      {
        id: "c0000000-0000-4000-8000-000000000004",
        name: "Tangem",
        type: "wallet",
        active: true,
      },
    ],
    nextId: 10,
  }
}

function problem(status: number, code: string, detail: string) {
  return HttpResponse.json(
    { type: "about:blank", title: code, status, code, detail },
    { status }
  )
}

function notFoundResponse() {
  return problem(404, "transaction_not_found", "transaction not found")
}

function unauthorizedResponse() {
  return problem(401, "token_invalid", "invalid or missing access token")
}

function validationResponse(detail: string) {
  return problem(422, "validation_error", detail)
}

function pickTransactionId(store: TransactionMockStore) {
  const id = `10000000-0000-4000-8000-${String(store.nextId).padStart(
    12,
    "0"
  )}`
  store.nextId += 1
  return id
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

function hasUnknownField(
  body: Record<string, unknown>,
  allowed: Set<string>
) {
  return Object.keys(body).some((key) => !allowed.has(key))
}

function normalizeNote(raw: unknown): string | null | undefined {
  if (raw === null) return null
  if (typeof raw !== "string") return undefined
  const trimmed = raw.trim()
  if (Array.from(trimmed).length > MAX_NOTE_LENGTH) return undefined
  return trimmed ? trimmed : null
}

function parseAmount(raw: unknown): string | null {
  if (typeof raw !== "string") return null
  const parsed = parseAmountInput(raw)
  if (!parsed || parsed.value <= 0) return null
  return parsed.canonical
}

function parseType(raw: unknown): TransactionType | null {
  return typeof raw === "string" && isTransactionType(raw) ? raw : null
}

function parseSource(raw: unknown): TransactionSource | null {
  return typeof raw === "string" && isTransactionSource(raw) ? raw : null
}

function parseOptionalId(raw: unknown): string | null | undefined {
  if (raw === null) return null
  if (typeof raw !== "string" || !raw) return undefined
  return raw
}

type ValidationResult =
  | { ok: true }
  | { ok: false; status: number; code: string; detail: string }

function validateReferences(
  store: TransactionMockStore,
  categoryId: string | null,
  custodianId: string | null,
  custodianToId: string | null
): ValidationResult {
  if (
    categoryId &&
    !store.categories.some((category) => category.id === categoryId)
  ) {
    return {
      ok: false,
      status: 422,
      code: "invalid_reference",
      detail: "unknown category reference",
    }
  }
  const custodianIds = new Set(store.custodians.map((custodian) => custodian.id))
  if (custodianId && !custodianIds.has(custodianId)) {
    return {
      ok: false,
      status: 422,
      code: "invalid_reference",
      detail: "unknown custodian reference",
    }
  }
  if (custodianToId && !custodianIds.has(custodianToId)) {
    return {
      ok: false,
      status: 422,
      code: "invalid_reference",
      detail: "unknown custodian reference",
    }
  }
  return { ok: true }
}

function validateInvariants(value: {
  type: TransactionType
  amount: string
  category_id: string | null
  custodian_id: string | null
  custodian_to_id: string | null
}): ValidationResult {
  const amount = Number(value.amount)
  if (!Number.isFinite(amount) || amount <= 0) {
    return {
      ok: false,
      status: 422,
      code: "validation_error",
      detail: "amount must be greater than zero",
    }
  }

  if (value.type === "transfer") {
    if (!value.custodian_id) {
      return {
        ok: false,
        status: 422,
        code: "invalid_transfer",
        detail: "transfers require a source custodian",
      }
    }
    if (!value.custodian_to_id) {
      return {
        ok: false,
        status: 422,
        code: "invalid_transfer",
        detail: "transfers require a destination custodian",
      }
    }
    if (value.custodian_id === value.custodian_to_id) {
      return {
        ok: false,
        status: 422,
        code: "invalid_transfer",
        detail: "source and destination custodians must differ",
      }
    }
    if (value.category_id) {
      return {
        ok: false,
        status: 422,
        code: "invalid_transfer",
        detail: "transfers cannot have a category",
      }
    }
    return { ok: true }
  }

  if (value.custodian_to_id) {
    return {
      ok: false,
      status: 422,
      code: "validation_error",
      detail: "custodian_to_id is only valid for transfers",
    }
  }
  return { ok: true }
}

function listResponse(store: TransactionMockStore, request: Request) {
  const url = new URL(request.url)
  const from = url.searchParams.get("from") ?? undefined
  const to = url.searchParams.get("to") ?? undefined
  const categoryId = url.searchParams.get("category_id") ?? undefined
  const rawSource = url.searchParams.get("source") ?? undefined
  const q = (url.searchParams.get("q") ?? "").trim().toLowerCase()
  const rawType = url.searchParams.get("type") ?? undefined
  const rawPage = url.searchParams.get("page")
  const rawLimit = url.searchParams.get("limit")

  if (from && !isValidIsoDate(from)) return validationResponse("invalid from")
  if (to && !isValidIsoDate(to)) return validationResponse("invalid to")
  if (from && to && from > to) {
    return validationResponse("from must be on or before to")
  }

  let source: TransactionSource | undefined
  if (rawSource) {
    const parsed = parseSource(rawSource)
    if (!parsed) return validationResponse("invalid source")
    source = parsed
  }

  let type: TransactionType | undefined
  if (rawType) {
    const parsed = parseType(rawType)
    if (!parsed) return validationResponse("invalid type")
    type = parsed
  }

  const page = rawPage ? Number(rawPage) : 1
  const limit = rawLimit ? Number(rawLimit) : 50
  if (!Number.isInteger(page) || page < 1) {
    return validationResponse("page must be at least 1")
  }
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_PAGE_LIMIT) {
    return validationResponse(`limit must be between 1 and ${MAX_PAGE_LIMIT}`)
  }

  const items = store.transactions
    .filter((transaction) => {
      if (from && transaction.date < from) return false
      if (to && transaction.date > to) return false
      if (categoryId && transaction.category_id !== categoryId) return false
      if (source && transaction.source !== source) return false
      if (type && transaction.type !== type) return false
      if (
        q &&
        !(transaction.note ?? "").toLowerCase().includes(q)
      ) {
        return false
      }
      return true
    })
    .sort(
      (left, right) =>
        right.date.localeCompare(left.date) || right.id.localeCompare(left.id)
    )

  const total = items.length
  const start = (page - 1) * limit

  return HttpResponse.json({
    items: items.slice(start, start + limit),
    page,
    limit,
    total,
  })
}

export function transactionHandlers(
  store: TransactionMockStore,
  options: TransactionMockOptions = {}
) {
  const guard = () => (options.unauthorized ? unauthorizedResponse() : null)

  return [
    http.get("*/api/v1/transactions", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      return listResponse(store, request)
    }),

    http.post("*/api/v1/transactions", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked

      const body = await readBody(request)
      if (!body) return validationResponse("invalid request body")
      if (hasUnknownField(body, CREATE_FIELDS)) {
        return problem(422, "invalid_body", "unknown request field")
      }

      const type = parseType(body.type)
      if (!type) return validationResponse("invalid type")

      const amount = parseAmount(body.amount)
      if (!amount) return validationResponse("invalid amount")

      const date = typeof body.date === "string" ? body.date : ""
      if (!isValidIsoDate(date)) return validationResponse("invalid date")

      const categoryId = parseOptionalId(body.category_id ?? null)
      if (categoryId === undefined) {
        return validationResponse("invalid category_id")
      }

      const custodianId = parseOptionalId(body.custodian_id ?? null)
      if (custodianId === undefined) {
        return validationResponse("invalid custodian_id")
      }

      const custodianToId = parseOptionalId(body.custodian_to_id ?? null)
      if (custodianToId === undefined) {
        return validationResponse("invalid custodian_to_id")
      }

      const note = normalizeNote(body.note ?? null)
      if (note === undefined) return validationResponse("invalid note")

      const references = validateReferences(
        store,
        categoryId,
        custodianId,
        custodianToId
      )
      if (!references.ok) {
        return problem(references.status, references.code, references.detail)
      }

      const invariants = validateInvariants({
        type,
        amount,
        category_id: categoryId,
        custodian_id: custodianId,
        custodian_to_id: custodianToId,
      })
      if (!invariants.ok) {
        return problem(invariants.status, invariants.code, invariants.detail)
      }

      const transaction: TransactionDto = {
        id: pickTransactionId(store),
        type,
        amount,
        currency: CURRENCY,
        date,
        category_id: categoryId,
        custodian_id: custodianId,
        custodian_to_id: custodianToId,
        note,
        source: "manual",
        external_id: null,
        status: "confirmed",
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
      }
      store.transactions.push(transaction)
      return HttpResponse.json(transaction, { status: 201 })
    }),

    http.get<{ id: string }>(
      "*/api/v1/transactions/:id",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const transaction = store.transactions.find(
          (item) => item.id === params.id
        )
        if (!transaction) return notFoundResponse()
        return HttpResponse.json(transaction)
      }
    ),

    http.patch<{ id: string }>(
      "*/api/v1/transactions/:id",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked

        const index = store.transactions.findIndex(
          (item) => item.id === params.id
        )
        if (index < 0) return notFoundResponse()

        const body = await readBody(request)
        if (!body) return validationResponse("invalid request body")
        if (hasUnknownField(body, UPDATE_FIELDS)) {
          return problem(422, "invalid_body", "unknown request field")
        }

        const current = store.transactions[index]
        const touchesLockedFields =
          body.type !== undefined ||
          body.amount !== undefined ||
          body.currency !== undefined ||
          body.date !== undefined ||
          body.custodian_id !== undefined ||
          body.custodian_to_id !== undefined

        if (current.source !== "manual" && touchesLockedFields) {
          return problem(
            409,
            "transaction_locked",
            "imported transactions only allow category and note edits"
          )
        }

        let type = current.type
        if (body.type !== undefined) {
          const parsed = parseType(body.type)
          if (!parsed) return validationResponse("invalid type")
          type = parsed
        }

        let amount = current.amount
        if (body.amount !== undefined) {
          const parsed = parseAmount(body.amount)
          if (!parsed) return validationResponse("invalid amount")
          amount = parsed
        }

        let date = current.date
        if (body.date !== undefined) {
          if (typeof body.date !== "string" || !isValidIsoDate(body.date)) {
            return validationResponse("invalid date")
          }
          date = body.date
        }

        let categoryId = current.category_id
        if (body.category_id !== undefined) {
          const parsed = parseOptionalId(body.category_id)
          if (parsed === undefined) {
            return validationResponse("invalid category_id")
          }
          categoryId = parsed
        }

        let custodianId = current.custodian_id
        if (body.custodian_id !== undefined) {
          const parsed = parseOptionalId(body.custodian_id)
          if (parsed === undefined) {
            return validationResponse("invalid custodian_id")
          }
          custodianId = parsed
        }

        let custodianToId = current.custodian_to_id
        if (body.custodian_to_id !== undefined) {
          const parsed = parseOptionalId(body.custodian_to_id)
          if (parsed === undefined) {
            return validationResponse("invalid custodian_to_id")
          }
          custodianToId = parsed
        }

        let note = current.note
        if (body.note !== undefined) {
          const parsed = normalizeNote(body.note)
          if (parsed === undefined) {
            return validationResponse("invalid note")
          }
          note = parsed
        }

        const references = validateReferences(
          store,
          categoryId,
          custodianId,
          custodianToId
        )
        if (!references.ok) {
          return problem(references.status, references.code, references.detail)
        }

        const invariants = validateInvariants({
          type,
          amount,
          category_id: categoryId,
          custodian_id: custodianId,
          custodian_to_id: custodianToId,
        })
        if (!invariants.ok) {
          return problem(invariants.status, invariants.code, invariants.detail)
        }

        const updated: TransactionDto = {
          ...current,
          type,
          amount,
          date,
          category_id: categoryId,
          custodian_id: custodianId,
          custodian_to_id: custodianToId,
          note,
          updated_at: new Date().toISOString(),
        }
        store.transactions[index] = updated
        return HttpResponse.json(updated)
      }
    ),

    http.delete<{ id: string }>(
      "*/api/v1/transactions/:id",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const index = store.transactions.findIndex(
          (item) => item.id === params.id
        )
        if (index < 0) return notFoundResponse()
        store.transactions.splice(index, 1)
        return new HttpResponse(null, { status: 204 })
      }
    ),

    http.get("*/api/v1/categories", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      return HttpResponse.json(catalogPage(store.categories, request))
    }),

    http.get("*/api/v1/custodians", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      return HttpResponse.json(catalogPage(store.custodians, request))
    }),
  ]
}

function catalogPage(items: CatalogOption[], request: Request) {
  const url = new URL(request.url)
  const limit = Math.min(
    Math.max(Number(url.searchParams.get("limit") ?? 100), 1),
    100
  )
  const offset = Math.max(Number(url.searchParams.get("offset") ?? 0), 0)
  const total = items.length
  return {
    items: items.slice(offset, offset + limit),
    total,
    limit,
    offset,
  }
}
