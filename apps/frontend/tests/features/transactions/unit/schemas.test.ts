import { describe, expect, it } from "vitest"

import {
  amountSchema,
  noteSchema,
  transactionDateSchema,
  transactionFormSchema,
} from "@/features/transactions/domain/schemas"

const validExpense = {
  type: "expense" as const,
  amount: "145.00",
  date: "2026-12-05",
  categoryId: "ca000000-0000-4000-8000-000000000001",
  custodianId: "c0000000-0000-4000-8000-000000000001",
  custodianToId: null,
  note: "Comida",
}

describe("given a transaction amount", () => {
  it("when it is zero or negative then it is rejected", () => {
    expect(amountSchema.safeParse("0").success).toBe(false)
    expect(amountSchema.safeParse("-5.00").success).toBe(false)
    expect(amountSchema.safeParse("0.00").success).toBe(false)
  })

  it("when it has more than 2 decimals then it is rejected", () => {
    const result = amountSchema.safeParse("12.345")

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe("Usa máximo 2 decimales.")
    }
  })

  it("when it uses a supported format then it is accepted", () => {
    expect(amountSchema.safeParse("1,234.50").success).toBe(true)
    expect(amountSchema.safeParse("1.234,50").success).toBe(true)
  })
})

describe("given a transaction date", () => {
  it("when it is missing or invalid then it is rejected", () => {
    expect(transactionDateSchema.safeParse("").success).toBe(false)
    expect(transactionDateSchema.safeParse("2026-02-30").success).toBe(false)
    expect(transactionDateSchema.safeParse("05/12/2026").success).toBe(false)
  })

  it("when it is a calendar date then it is accepted", () => {
    expect(transactionDateSchema.safeParse("2026-12-05").success).toBe(true)
  })
})

describe("given a transaction form", () => {
  it("when it is a valid expense then it is accepted", () => {
    expect(transactionFormSchema.safeParse(validExpense).success).toBe(true)
  })

  it("when a transfer lacks a destination then it is rejected", () => {
    const result = transactionFormSchema.safeParse({
      ...validExpense,
      type: "transfer",
      categoryId: null,
      custodianToId: null,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(
        result.error.issues.some(
          (issue) => issue.message === "Selecciona el custodio de destino."
        )
      ).toBe(true)
    }
  })

  it("when a transfer uses the same custodian on both sides then it is rejected", () => {
    const result = transactionFormSchema.safeParse({
      ...validExpense,
      type: "transfer",
      categoryId: null,
      custodianToId: validExpense.custodianId,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(
        result.error.issues.some(
          (issue) =>
            issue.message === "El origen y el destino deben ser distintos."
        )
      ).toBe(true)
    }
  })

  it("when a transfer carries a category then it is rejected", () => {
    const result = transactionFormSchema.safeParse({
      ...validExpense,
      type: "transfer",
      custodianToId: "c0000000-0000-4000-8000-000000000003",
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(
        result.error.issues.some(
          (issue) => issue.message === "Las transferencias no llevan categoría."
        )
      ).toBe(true)
    }
  })

  it("when an expense has a destination custodian then it is rejected", () => {
    const result = transactionFormSchema.safeParse({
      ...validExpense,
      custodianToId: "c0000000-0000-4000-8000-000000000003",
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(
        result.error.issues.some(
          (issue) =>
            issue.message ===
            "Solo las transferencias usan un custodio destino."
        )
      ).toBe(true)
    }
  })
})

describe("given a transaction note", () => {
  it("when it exceeds 1000 characters then it is rejected", () => {
    expect(noteSchema.safeParse("a".repeat(1001)).success).toBe(false)
    expect(noteSchema.safeParse("a".repeat(1000)).success).toBe(true)
  })

  it("when it has surrounding spaces then it is trimmed", () => {
    const result = noteSchema.safeParse("  Comida  ")

    expect(result.success).toBe(true)
    if (result.success) expect(result.data).toBe("Comida")
  })
})
