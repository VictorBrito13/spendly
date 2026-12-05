import { describe, expect, it } from "vitest"

import {
  fileSelectionSchema,
  parseMappingEdit,
  rowPatchSchema,
  validateFileSelection,
} from "@/features/imports/domain/schemas"
import {
  MAX_BULK_ROWS,
  MAX_UPLOAD_BYTES,
} from "@/features/imports/domain/types"

function csvFile(name = "gastos.csv", size = 28) {
  return new File([new Uint8Array(size)], name, { type: "text/csv" })
}

describe("given a file selection", () => {
  it("when it is a CSV within the limit then it is accepted", () => {
    const file = csvFile()
    expect(validateFileSelection(file)).toBeNull()
    expect(
      fileSelectionSchema.safeParse({
        name: "gastos.csv",
        size: MAX_UPLOAD_BYTES,
      }).success
    ).toBe(true)
  })

  it("when it is an xlsx then it is rejected with CSV guidance", () => {
    const message = validateFileSelection(
      new File(["binary"], "gastos.xlsx", { type: "application/xlsx" })
    )
    expect(message).toContain("CSV")
  })

  it("when it exceeds 5 MB then it is rejected", () => {
    const message = validateFileSelection(
      new File([new Uint8Array(MAX_UPLOAD_BYTES + 1)], "gastos.csv")
    )
    expect(message).toContain("5 MB")
  })

  it("when it is empty then it is rejected", () => {
    expect(validateFileSelection(csvFile("vacio.csv", 0))).toContain("vacío")
  })
})

describe("given a bulk row patch", () => {
  it("when a category is provided then it is valid", () => {
    expect(
      rowPatchSchema.safeParse({
        row_ids: ["row-1"],
        category_id: null,
      }).success
    ).toBe(true)
  })

  it("when include is provided then it is valid", () => {
    expect(
      rowPatchSchema.safeParse({ row_ids: ["row-1"], include: true }).success
    ).toBe(true)
  })

  it("when both operations are provided then it is rejected", () => {
    expect(
      rowPatchSchema.safeParse({
        row_ids: ["row-1"],
        include: true,
        category_id: null,
      }).success
    ).toBe(false)
  })

  it("when no operation is provided then it is rejected", () => {
    expect(rowPatchSchema.safeParse({ row_ids: ["row-1"] }).success).toBe(false)
  })

  it("when too many rows are selected then it is rejected", () => {
    const rowIds = Array.from({ length: MAX_BULK_ROWS + 1 }, (_, index) =>
      `row-${index}`
    )
    expect(
      rowPatchSchema.safeParse({ row_ids: rowIds, include: true }).success
    ).toBe(false)
  })
})

describe("given a mapping edit", () => {
  const valid = {
    header_row: 1,
    mapping: {
      date: { header: "Fecha", index: 0, confidence: "0.9" },
      expense_amount: { header: "Gasto", index: 1 },
    },
  }

  it("when every column is unique then it is accepted", () => {
    expect(parseMappingEdit("transactions", valid).ok).toBe(true)
  })

  it("when two fields use the same column then it is rejected", () => {
    const result = parseMappingEdit("transactions", {
      header_row: 1,
      mapping: {
        date: { header: "Fecha", index: 0 },
        expense_amount: { header: "Fecha", index: 0 },
      },
    })
    expect(result.ok).toBe(false)
  })

  it("when the canonical field does not belong to the dataset then it is rejected", () => {
    const result = parseMappingEdit("transactions", {
      header_row: 1,
      mapping: {
        date: { header: "Fecha", index: 0 },
        asset: { header: "Activo", index: 1 },
      },
    })
    expect(result.ok).toBe(false)
  })
})
