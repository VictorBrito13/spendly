import { describe, expect, it } from "vitest"

import {
  canonicalMoneyString,
  formatCount,
  formatKpiValue,
  formatMoney,
  formatMonths,
  formatPercent,
  formatSignedMoney,
  fractionToPercent,
  parseDecimal,
  percentToFraction,
  trimDecimalZeros,
} from "@/features/dashboards/domain/format"

describe("given decimal strings from the dashboards API", () => {
  it("when formatting money then it uses es-MX and the minus sign", () => {
    expect(formatMoney("24831.00")).toBe("$24,831.00")
    expect(formatMoney("-2614.10")).toBe("−$2,614.10")
    expect(formatSignedMoney("17880.10")).toBe("+$17,880.10")
    expect(formatMoney(null)).toBe("—")
  })

  it("when formatting percentages then it keeps points and two decimals", () => {
    expect(formatPercent("44.44")).toBe("44.44 %")
    expect(formatPercent("66.67")).toBe("66.67 %")
    expect(formatPercent("10.00")).toBe("10 %")
    expect(formatPercent(null)).toBe("—")
  })

  it("when formatting counts, months and unavailable KPIs then it is explicit", () => {
    expect(formatCount("8")).toBe("8")
    expect(formatMonths("3.50")).toBe("3.5 meses")
    expect(formatKpiValue(null, "money_mxn")).toBe("—")
    expect(formatKpiValue("4090.65", "money_mxn")).toBe("$4,090.65")
  })

  it("when converting percentage inputs then the fraction is exact", () => {
    expect(percentToFraction("10")).toBe("0.10")
    expect(percentToFraction("-12.5")).toBe("-0.125")
    expect(fractionToPercent("0.1")).toBe("10")
    expect(percentToFraction("abc")).toBeNull()
  })

  it("when normalizing inputs then the wire values keep two decimals", () => {
    expect(canonicalMoneyString("7500")).toBe("7500.00")
    expect(canonicalMoneyString("7500.5")).toBe("7500.50")
    expect(canonicalMoneyString("7500.123")).toBeNull()
    expect(trimDecimalZeros("7500.00")).toBe("7500")
    expect(parseDecimal("123.45")).toBe(123.45)
    expect(parseDecimal("nope")).toBeNull()
  })
})
