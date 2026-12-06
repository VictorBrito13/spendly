import { describe, expect, it } from "vitest"

import {
  createTransaction,
  deleteTransaction,
  getTransaction,
  listTransactions,
  updateTransaction,
} from "@/features/transactions/api/client"
import {
  createTransactionMockStore,
  transactionHandlers,
} from "@/features/transactions/api/msw"

import { server } from "../../../mocks/server"

const EXPENSE_ID = "10000000-0000-4000-8000-000000000001"
const TRANSFER_ID = "10000000-0000-4000-8000-000000000002"
const INCOME_ID = "10000000-0000-4000-8000-000000000003"
const IMPORTED_ID = "10000000-0000-4000-8000-000000000004"
const CUSTODIAN_REVOLUT = "c0000000-0000-4000-8000-000000000001"
const CUSTODIAN_BITSO = "c0000000-0000-4000-8000-000000000003"

describe("given the transactions API adapter", () => {
  it("when listing without filters then it returns the newest page with snake_case fields", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    const page = await listTransactions()

    expect(page.total).toBe(6)
    expect(page.page).toBe(1)
    expect(page.limit).toBe(50)
    expect(page.items[0]).toMatchObject({
      id: TRANSFER_ID,
      type: "transfer",
      amount: "1000.00",
      custodian_id: CUSTODIAN_REVOLUT,
      custodian_to_id: CUSTODIAN_BITSO,
      source: "bitso",
    })
  })

  it("when filtering by text, source, type and date range then only matches remain", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    await expect(listTransactions({ q: "comida" })).resolves.toMatchObject({
      total: 1,
    })
    await expect(listTransactions({ source: "bitso" })).resolves.toMatchObject({
      total: 1,
    })
    await expect(listTransactions({ type: "expense" })).resolves.toMatchObject({
      total: 4,
    })
    await expect(
      listTransactions({ from: "2026-12-03", to: "2026-12-05" })
    ).resolves.toMatchObject({ total: 3 })
  })

  it("when paging then pages are disjoint and ordered by date and id descending", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    const second = await listTransactions({ page: 2, limit: 2 })

    expect(second.total).toBe(6)
    expect(second.items.map((item) => item.id)).toEqual([
      INCOME_ID,
      IMPORTED_ID,
    ])
  })

  it("when the range is inverted then it is rejected as a validation error", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    await expect(
      listTransactions({ from: "2026-12-05", to: "2026-12-01" })
    ).rejects.toMatchObject({ status: 422, code: "validation_error" })
  })
})

describe("given a transaction to create", () => {
  it("when it is a valid expense then the server sets source and status", async () => {
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    const created = await createTransaction({
      type: "expense",
      amount: "200.00",
      date: "2026-12-06",
      category_id: null,
      custodian_id: CUSTODIAN_REVOLUT,
      custodian_to_id: null,
      note: "Café",
    })

    expect(created).toMatchObject({
      type: "expense",
      amount: "200.00",
      source: "manual",
      status: "confirmed",
      external_id: null,
    })
    expect(store.transactions).toHaveLength(7)
  })

  it("when a transfer has no destination then it is rejected", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    await expect(
      createTransaction({
        type: "transfer",
        amount: "1000.00",
        date: "2026-12-06",
        category_id: null,
        custodian_id: CUSTODIAN_REVOLUT,
        custodian_to_id: null,
        note: null,
      })
    ).rejects.toMatchObject({ status: 422, code: "invalid_transfer" })
  })
})

describe("given an imported transaction", () => {
  it("when a locked field changes then the API returns transaction_locked", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    await expect(
      updateTransaction(IMPORTED_ID, { amount: "900.00" })
    ).rejects.toMatchObject({ status: 409, code: "transaction_locked" })
  })

  it("when only category and note change then the update succeeds", async () => {
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    const updated = await updateTransaction(IMPORTED_ID, {
      category_id: null,
      note: "Súper actualizado",
    })

    expect(updated.note).toBe("Súper actualizado")
    expect(updated.category_id).toBeNull()
    expect(updated.amount).toBe("850.50")
  })
})

describe("given a soft-deleted transaction", () => {
  it("when it is deleted then it disappears from reads", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    await deleteTransaction(EXPENSE_ID)

    await expect(getTransaction(EXPENSE_ID)).rejects.toMatchObject({
      status: 404,
      code: "transaction_not_found",
    })
  })
})

describe("given an unauthenticated request", () => {
  it("when the session is invalid then the API returns 401", async () => {
    server.use(
      ...transactionHandlers(createTransactionMockStore(), {
        unauthorized: true,
      })
    )

    await expect(listTransactions()).rejects.toMatchObject({
      status: 401,
      code: "token_invalid",
    })
  })
})
