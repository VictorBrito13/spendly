import { describe, expect, it } from "vitest"

import {
  headerColumnsAt,
  loadImportHeaderColumns,
  parseCsvRows,
  saveImportHeaderColumns,
} from "@/features/imports/domain/csv"

describe("given a CSV export", () => {
  it("when rows contain quoted commas then cells are kept intact", () => {
    const rows = parseCsvRows(
      'Fecha,Nota,Gasto\r\n2025-09-03,"Comida, café",145.00\r\n'
    )

    expect(rows).toEqual([
      ["Fecha", "Nota", "Gasto"],
      ["2025-09-03", "Comida, café", "145.00"],
    ])
  })

  it("when the file starts with a BOM then the first header is clean", () => {
    const rows = parseCsvRows("\uFEFFFecha,Gasto\n2025-09-03,145.00\n")
    expect(rows[0]?.[0]).toBe("Fecha")
  })

  it("when escaped quotes appear then they are unescaped", () => {
    const rows = parseCsvRows('Fecha,Nota\n2025-09-03,"Dijo ""hola"""\n')
    expect(rows[1]?.[1]).toBe('Dijo "hola"')
  })

  it("when the header row is selected then columns carry their index", () => {
    const rows = parseCsvRows("basura\n\nFecha,Gasto,Nota\n")
    expect(headerColumnsAt(rows, 2)).toEqual([
      { header: "Fecha", index: 0 },
      { header: "Gasto", index: 1 },
      { header: "Nota", index: 2 },
    ])
  })

  it("when columns are stored for a batch then they can be reloaded", () => {
    saveImportHeaderColumns("batch-1", [
      { header: "Fecha", index: 0 },
      { header: "Gasto", index: 1 },
    ])

    expect(loadImportHeaderColumns("batch-1")).toEqual([
      { header: "Fecha", index: 0 },
      { header: "Gasto", index: 1 },
    ])
    expect(loadImportHeaderColumns("batch-missing")).toBeNull()
  })
})
