import { describe, expect, it } from "vitest"

import {
  canonicalAmount,
  formatDate,
  formatMxn,
  formatTransactionAmount,
  isValidIsoDate,
  parseAmountInput,
} from "@/features/transactions/domain/format"
import {
  hasActiveFilters,
  isImportedSource,
  transactionDisplayNote,
} from "@/features/transactions/domain/types"

describe("given an amount typed with es-MX or en-US separators", () => {
  it("when it has grouping separators then it parses to an exact decimal string", () => {
    expect(parseAmountInput("1,234.50")?.canonical).toBe("1234.50")
    expect(parseAmountInput("1.234,56")?.canonical).toBe("1234.56")
    expect(parseAmountInput("1,234")?.canonical).toBe("1234.00")
    expect(parseAmountInput("145")?.canonical).toBe("145.00")
    expect(parseAmountInput("0,5")?.canonical).toBe("0.50")
  })

  it("when it has more than 2 decimals or is not numeric then it is rejected", () => {
    expect(parseAmountInput("12.345")).toBeNull()
    expect(parseAmountInput("1234,567")).toBeNull()
    expect(parseAmountInput("abc")).toBeNull()
    expect(parseAmountInput("")).toBeNull()
  })

  it("when it is canonicalized then cents are padded without floats", () => {
    expect(canonicalAmount("145.5")).toBe("145.50")
    expect(canonicalAmount("1,234.5")).toBe("1234.50")
    expect(canonicalAmount("$ 12.00")).toBe("12.00")
    expect(canonicalAmount("-5")).toBe("-5.00")
  })
})

describe("given a transaction amount", () => {
  it("when it is an expense then it is formatted with a minus sign", () => {
    expect(formatTransactionAmount({ amount: "145.00", type: "expense" })).toBe(
      "−$145.00"
    )
  })

  it("when it is income then it is formatted with a plus sign", () => {
    expect(
      formatTransactionAmount({ amount: "13000.00", type: "income" })
    ).toBe("+$13,000.00")
  })

  it("when it is a transfer then it has no spending sign", () => {
    expect(
      formatTransactionAmount({ amount: "1000.00", type: "transfer" })
    ).toBe("$1,000.00")
  })

  it("when the amount is large then thousands are grouped exactly", () => {
    expect(formatMxn("1234567.8")).toBe("$1,234,567.80")
  })
})

describe("given a calendar date", () => {
  it("when it is valid then it formats as dd/MM/yyyy", () => {
    expect(formatDate("2026-12-05")).toBe("05/12/2026")
  })

  it("when it does not exist then it is rejected", () => {
    expect(isValidIsoDate("2026-02-30")).toBe(false)
    expect(isValidIsoDate("2026-12-05")).toBe(true)
  })
})

describe("given a transaction row", () => {
  it("when the note is empty then it falls back to the type label", () => {
    expect(
      transactionDisplayNote({
        id: "1",
        type: "transfer",
        amount: "10.00",
        date: "2026-12-05",
        note: null,
      })
    ).toBe("Transferencia")
  })

  it("when the source is not manual then it is imported", () => {
    expect(isImportedSource("import")).toBe(true)
    expect(isImportedSource("bitso")).toBe(true)
    expect(isImportedSource("manual")).toBe(false)
  })

  it("when no filter is set then the filter set is empty", () => {
    expect(hasActiveFilters({})).toBe(false)
    expect(hasActiveFilters({ q: "comida" })).toBe(true)
  })
})
