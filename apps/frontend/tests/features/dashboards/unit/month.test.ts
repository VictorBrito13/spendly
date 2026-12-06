import { describe, expect, it } from "vitest"

import {
  addMonths,
  formatMonthLabel,
  formatMonthRange,
  isMonth,
  lastCompleteMonth,
  lastNMonths,
  monthFromDate,
  monthRange,
  monthToDate,
  parseMonth,
} from "@/features/dashboards/domain/month"

describe("given a YYYY-MM month", () => {
  it("when parsing then valid months round-trip and invalid months fail", () => {
    expect(parseMonth("2026-08")).toBe("2026-08")
    expect(parseMonth(" 2026-12 ")).toBe("2026-12")
    expect(parseMonth("2026-13")).toBeNull()
    expect(parseMonth("2026-8")).toBeNull()
    expect(parseMonth(null)).toBeNull()
    expect(isMonth("2026-01")).toBe(true)
  })

  it("when moving across year boundaries then the month advances correctly", () => {
    expect(addMonths("2026-12", 1)).toBe("2027-01")
    expect(addMonths("2026-01", -1)).toBe("2025-12")
    expect(lastNMonths("2026-11", 6)).toEqual([
      "2026-06",
      "2026-07",
      "2026-08",
      "2026-09",
      "2026-10",
      "2026-11",
    ])
    expect(monthRange("2026-10", "2026-12")).toEqual([
      "2026-10",
      "2026-11",
      "2026-12",
    ])
  })

  it("when computing the last complete month then it uses the previous month", () => {
    expect(lastCompleteMonth(new Date(2026, 11, 5))).toBe("2026-11")
    expect(lastCompleteMonth(new Date(2026, 0, 1))).toBe("2025-12")
    expect(monthFromDate(new Date(2026, 7, 15))).toBe("2026-08")
    expect(monthFromDate(monthToDate("2026-08"))).toBe("2026-08")
  })

  it("when formatting labels then copy is Spanish", () => {
    expect(formatMonthLabel("2026-08")).toBe("Ago 2026")
    expect(formatMonthLabel("2026-08", "long")).toBe("agosto de 2026")
    expect(formatMonthRange("2026-06", "2026-11")).toBe("Jun – Nov 2026")
    expect(formatMonthRange("2025-12", "2026-01")).toBe(
      "Dic 2025 – Ene 2026"
    )
  })
})
