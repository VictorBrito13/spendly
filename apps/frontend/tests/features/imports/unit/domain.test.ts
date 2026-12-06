import { describe, expect, it } from "vitest"

import {
  describeImportError,
  describeMappingWarning,
  describeRowError,
} from "@/features/imports/domain/errors"
import {
  formatCount,
  formatImportDate,
  formatQuantity,
  formatSignedMoney,
} from "@/features/imports/domain/format"
import {
  duplicateMappingHeaders,
  formatConfidence,
  mappingHeaders,
  missingRequiredMappingFields,
  missingMappingSummary,
} from "@/features/imports/domain/mapping"
import { ApiError } from "@/lib/api-client"

describe("given the import formatting helpers", () => {
  it("when a date is formatted then it uses day/month/year", () => {
    expect(formatImportDate("2025-09-03")).toBe("03/09/2025")
    expect(formatImportDate(null)).toBe("—")
  })

  it("when an amount is formatted then it uses es-MX money", () => {
    expect(formatSignedMoney("145", { sign: "negative" })).toBe("−$145.00")
    expect(formatSignedMoney("7710", { sign: "positive" })).toBe("+$7,710.00")
  })

  it("when quantities and counts are formatted then they are localized", () => {
    expect(formatQuantity("0.00057")).toBe("0.00057")
    expect(formatCount(20000)).toBe("20,000")
  })

  it("when confidence is available then it becomes a percentage", () => {
    expect(formatConfidence("0.9")).toBe("90 %")
    expect(formatConfidence("1")).toBe("100 %")
    expect(formatConfidence(null)).toBeNull()
  })
})

describe("given the mapping helpers", () => {
  it("when transaction required fields are missing then they are reported", () => {
    expect(missingRequiredMappingFields("transactions", {})).toEqual([
      "date",
      "income_amount",
    ])
    expect(
      missingRequiredMappingFields("transactions", {
        date: { header: "Fecha", index: 0 },
      })
    ).toEqual(["income_amount"])
    expect(
      missingRequiredMappingFields("transactions", {
        date: { header: "Fecha", index: 0 },
        expense_amount: { header: "Gasto", index: 1 },
      })
    ).toEqual([])
  })

  it("when investment required fields are missing then they are reported", () => {
    expect(missingRequiredMappingFields("investments", {})).toEqual([
      "date",
      "asset",
      "op_type",
      "quantity",
    ])
  })

  it("when headers repeat then duplicates are reported", () => {
    expect(
      duplicateMappingHeaders({
        date: { header: "Fecha", index: 0 },
        note: { header: "Fecha", index: 1 },
      })
    ).toEqual(["Fecha"])
  })

  it("when headers are listed then they follow the source column order", () => {
    expect(
      mappingHeaders({
        note: { header: "Nota", index: 2 },
        date: { header: "Fecha", index: 0 },
      })
    ).toEqual(["Fecha", "Nota"])
  })

  it("when required fields are missing then the summary names them", () => {
    expect(
      missingMappingSummary("transactions", ["date", "income_amount"])
    ).toContain("Fecha")
    expect(
      missingMappingSummary("transactions", ["income_amount"])
    ).toContain("ingreso o de gasto")
  })
})

describe("given import errors", () => {
  it("when a known code arrives then it maps to Spanish copy", () => {
    expect(
      describeImportError(new ApiError(409, "duplicate_batch"))
    ).toContain("pendiente")
    expect(
      describeImportError(new ApiError(422, "unsupported_file"))
    ).toContain("CSV")
    expect(
      describeImportError(new ApiError(409, "invalid_state"))
    ).toContain("confirmada o descartada")
  })

  it("when a row error or warning arrives then it maps to Spanish copy", () => {
    expect(describeRowError("unknown_category")).toContain("categoría")
    expect(describeRowError("invalid_date")).toContain("fecha")
    expect(describeRowError(undefined)).toBeNull()
    expect(describeMappingWarning("mapping_ai_failed")).toContain("IA")
  })
})
