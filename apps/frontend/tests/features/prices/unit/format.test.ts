import { describe, expect, it } from "vitest"

import {
  formatDecimal,
  formatFxRate,
  formatMxnPrice,
  formatPriceDate,
  formatUsdPrice,
  isFutureIsoDate,
  isPositiveDecimal,
  isValidIsoDate,
  parseDecimal,
  parsePositiveDecimal,
  todayIsoDate,
} from "@/features/prices/domain/format"

describe("given a decimal price typed with es-MX separators", () => {
  it("when it has grouping then it parses to a canonical decimal string", () => {
    expect(parsePositiveDecimal("1,234.50")).toBe("1234.5")
    expect(parsePositiveDecimal("$ 60,000.00")).toBe("60000")
    expect(parsePositiveDecimal("0.00000001")).toBe("0.00000001")
  })

  it("when it has up to eight decimals then it is accepted", () => {
    expect(parseDecimal("123.12345678")?.scale).toBe(8)
    expect(parsePositiveDecimal("123.12345678")).toBe("123.12345678")
  })

  it("when it is zero, negative, malformed or too precise then it is rejected", () => {
    expect(parsePositiveDecimal("0")).toBeNull()
    expect(parsePositiveDecimal("-5")).toBeNull()
    expect(parsePositiveDecimal("abc")).toBeNull()
    expect(parsePositiveDecimal("")).toBeNull()
    expect(parsePositiveDecimal("1.123456789")).toBeNull()
    expect(isPositiveDecimal("0.5")).toBe(true)
    expect(isPositiveDecimal("0")).toBe(false)
  })

  it("when it has European separators then it is rejected rather than guessed", () => {
    expect(parsePositiveDecimal("1.234,56")).toBeNull()
  })
})

describe("given a canonical decimal string", () => {
  it("when it is formatted as USD then es-MX grouping is used", () => {
    expect(formatUsdPrice("60000.00")).toBe("USD 60,000.00")
    expect(formatUsdPrice(null)).toBe("USD —")
  })

  it("when it is formatted as MXN then cents are kept", () => {
    expect(formatMxnPrice("1050000.5")).toBe("$1,050,000.50")
    expect(formatMxnPrice("17")).toBe("$17.00")
  })

  it("when it is a rate then up to eight decimals are shown", () => {
    expect(formatFxRate("17.5")).toBe("17.50")
    expect(formatFxRate("17.12345678")).toBe("17.12345678")
  })

  it("when it is missing then the placeholder is used", () => {
    expect(formatDecimal(null)).toBe("—")
  })
})

describe("given a calendar date", () => {
  it("when it is valid then it formats as dd/MM/yyyy", () => {
    expect(formatPriceDate("2026-12-04")).toBe("04/12/2026")
    expect(isValidIsoDate("2026-02-30")).toBe(false)
    expect(isValidIsoDate("2026-12-04")).toBe(true)
  })

  it("when it is after today then it is future", () => {
    expect(isFutureIsoDate("2999-01-01")).toBe(true)
    expect(isFutureIsoDate(todayIsoDate())).toBe(false)
  })
})
