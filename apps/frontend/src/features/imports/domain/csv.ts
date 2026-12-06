import type { MappingColumn } from "./mapping"

const HEADER_STORAGE_PREFIX = "spendly.import.headers."

export function parseCsvRows(text: string, limit = 10): string[][] {
  const rows: string[][] = []
  let row: string[] = []
  let cell = ""
  let quoted = false
  let index = 0

  const pushCell = () => {
    row.push(cell)
    cell = ""
  }

  const pushRow = () => {
    pushCell()
    if (row.some((value) => value.trim() !== "")) {
      rows.push(row)
    }
    row = []
  }

  while (index < text.length && rows.length < limit) {
    const character = text[index]

    if (quoted) {
      if (character === '"') {
        if (text[index + 1] === '"') {
          cell += '"'
          index += 2
          continue
        }
        quoted = false
        index += 1
        continue
      }
      cell += character
      index += 1
      continue
    }

    if (character === '"') {
      quoted = true
      index += 1
      continue
    }
    if (character === ",") {
      pushCell()
      index += 1
      continue
    }
    if (character === "\r") {
      if (text[index + 1] === "\n") index += 1
      pushRow()
      index += 1
      continue
    }
    if (character === "\n") {
      pushRow()
      index += 1
      continue
    }

    cell += character
    index += 1
  }

  if (rows.length < limit && (cell !== "" || row.length > 0)) {
    pushRow()
  }

  if (rows[0]?.[0]) {
    rows[0][0] = rows[0][0].replace(/^\uFEFF/, "")
  }

  return rows
}

export async function readImportHeaderRows(
  file: File,
  limit = 10
): Promise<string[][]> {
  return parseCsvRows(await file.text(), limit)
}

export function headerColumnsAt(
  rows: string[][],
  headerRow: number
): MappingColumn[] {
  const cells = rows[headerRow - 1] ?? []
  return cells
    .map((header, index) => ({ header: header.trim(), index }))
    .filter((column) => column.header !== "")
}

export function saveImportHeaderColumns(
  batchId: string,
  columns: MappingColumn[]
) {
  if (typeof window === "undefined" || columns.length === 0) return
  try {
    window.sessionStorage.setItem(
      `${HEADER_STORAGE_PREFIX}${batchId}`,
      JSON.stringify(columns)
    )
  } catch {
    return
  }
}

export function clearImportHeaderColumns(batchId: string) {
  if (typeof window === "undefined") return
  try {
    window.sessionStorage.removeItem(`${HEADER_STORAGE_PREFIX}${batchId}`)
  } catch {
    return
  }
}

export function loadImportHeaderColumns(
  batchId: string
): MappingColumn[] | null {  if (typeof window === "undefined") return null
  try {
    const raw = window.sessionStorage.getItem(`${HEADER_STORAGE_PREFIX}${batchId}`)
    if (!raw) return null
    const parsed: unknown = JSON.parse(raw)
    if (!Array.isArray(parsed)) return null
    const columns = parsed.filter(
      (column): column is MappingColumn =>
        typeof column === "object" &&
        column !== null &&
        typeof (column as MappingColumn).header === "string" &&
        typeof (column as MappingColumn).index === "number"
    )
    return columns.length > 0 ? columns : null
  } catch {
    return null
  }
}
