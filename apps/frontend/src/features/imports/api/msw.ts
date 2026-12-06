import { HttpResponse, http } from "msw"

import {
  MAX_BULK_ROWS,
  MAX_UPLOAD_BYTES,
  MAPPING_FIELDS_BY_DATASET,
  type DatasetKind,
  type ImportSourceKind,
} from "../domain/types"
import { missingRequiredMappingFields } from "../domain/mapping"
import type {
  CatalogOption,
  ImportBatchDto,
  ImportHistoryResponse,
  ImportRowDto,
  MappingColumnInput,
} from "./types"

export type ImportMockStore = {
  batches: ImportBatchDto[]
  rows: Record<string, ImportRowDto[]>
  categories: CatalogOption[]
  nextId: number
  duplicateOnUpload: boolean
}

export type ImportMockOptions = {
  unauthorized?: boolean
}

const SEEDED_AT = "2026-12-04T18:30:00Z"
const PENDING_ID = "20000000-0000-4000-8000-000000000001"
const CONFIRMED_ID = "20000000-0000-4000-8000-000000000002"

const CATEGORIES: CatalogOption[] = [
  { id: "ca000000-0000-4000-8000-000000000001", name: "Necesario" },
  { id: "ca000000-0000-4000-8000-000000000002", name: "Opcional" },
  { id: "ca000000-0000-4000-8000-000000000003", name: "Cultura" },
]

const TRANSACTION_MAPPING = {
  date: { header: "Fecha", index: 0, confidence: "1" },
  income_amount: { header: "Ingreso", index: 1, confidence: "1" },
  expense_amount: { header: "Gasto", index: 2, confidence: "1" },
  note: { header: "Nota", index: 3, confidence: "1" },
  category: { header: "Categoría", index: 4, confidence: "1" },
  custodian: { header: "Custodio", index: 5, confidence: "0.9" },
}

const INVESTMENT_MAPPING = {
  date: { header: "Fecha", index: 0, confidence: "1" },
  asset: { header: "Activo", index: 1, confidence: "1" },
  op_type: { header: "Tipo", index: 2, confidence: "1" },
  quantity: { header: "Cantidad", index: 3, confidence: "1" },
  fiat_amount: { header: "Monto Fiat", index: 4, confidence: "1" },
  price_usd: { header: "Precio", index: 5, confidence: "0.8" },
  note: { header: "Nota", index: 6, confidence: "1" },
}

function pendingBatch(): ImportBatchDto {
  return {
    id: PENDING_ID,
    filename: "gastos-2025-09.csv",
    source_kind: "sheets_export",
    dataset_kind: "transactions",
    status: "pending_review",
    total_rows: 5,
    imported_rows: 0,
    duplicate_rows: 1,
    rejected_rows: 0,
    header_row: 1,
    mapping: structuredClone(TRANSACTION_MAPPING),
    mapping_source: "deterministic",
    mapping_warnings: [],
    created_at: SEEDED_AT,
    confirmed_at: null,
  }
}

function confirmedBatch(): ImportBatchDto {
  return {
    id: CONFIRMED_ID,
    filename: "inversiones-2025.csv",
    source_kind: "source_csv",
    dataset_kind: "investments",
    status: "confirmed",
    total_rows: 2,
    imported_rows: 2,
    duplicate_rows: 0,
    rejected_rows: 0,
    header_row: 1,
    mapping: structuredClone(INVESTMENT_MAPPING),
    mapping_source: "deterministic",
    mapping_warnings: [],
    created_at: "2026-11-20T10:00:00Z",
    confirmed_at: "2026-11-20T10:05:00Z",
  }
}

function row(
  batchId: string,
  index: number,
  overrides: Partial<ImportRowDto> &
    Pick<ImportRowDto, "kind" | "status" | "include">
): ImportRowDto {
  return {
    id: `40000000-0000-4000-8000-${String(index).padStart(12, "0")}`,
    row_number: index,
    external_id: `import:v1:${batchId}:${index}`,
    date_format_warning: false,
    ...overrides,
  }
}

function pendingRows(): ImportRowDto[] {
  return [
    row(PENDING_ID, 1, {
      kind: "transaction",
      status: "new",
      include: true,
      date: "2025-09-03",
      transaction_type: "expense",
      amount: "145.00",
      currency: "MXN",
      note: "Comida",
      category_id: "ca000000-0000-4000-8000-000000000001",
      category_name: "Necesario",
    }),
    row(PENDING_ID, 2, {
      kind: "transaction",
      status: "new",
      include: true,
      date: "2025-09-01",
      transaction_type: "income",
      amount: "7710.00",
      currency: "MXN",
      note: "Nómina",
    }),
    row(PENDING_ID, 3, {
      kind: "transaction",
      status: "duplicate",
      include: false,
      date: "2025-09-04",
      transaction_type: "expense",
      amount: "24.00",
      currency: "MXN",
      note: "Pasajes",
    }),
    row(PENDING_ID, 4, {
      kind: "transaction",
      status: "invalid",
      include: false,
      note: "Sin fecha",
      error_code: "invalid_date",
      error_detail: "invalid date",
    }),
    row(PENDING_ID, 5, {
      kind: "transaction",
      status: "invalid",
      include: false,
      date: "2025-09-06",
      transaction_type: "expense",
      amount: "300.00",
      currency: "MXN",
      note: "Súper",
      error_code: "unknown_category",
      error_detail: "unknown category",
    }),
  ]
}

function confirmedRows(): ImportRowDto[] {
  return [
    row(CONFIRMED_ID, 1, {
      kind: "investment",
      status: "imported",
      include: true,
      date: "2025-08-05",
      asset_symbol: "BTC",
      op_type: "buy",
      quantity: "0.00057",
      price_usd: "60000",
      fee_usd: "1.20",
      note: "Compra inicial",
    }),
    row(CONFIRMED_ID, 2, {
      kind: "investment",
      status: "imported",
      include: true,
      date: "2025-08-12",
      asset_symbol: "ETH",
      op_type: "sell",
      quantity: "0.5",
      price_usd: "2600",
      fee_usd: "0",
      note: "Venta parcial",
    }),
  ]
}

export function createImportMockStore(
  options: { emptyHistory?: boolean; duplicateOnUpload?: boolean } = {}
): ImportMockStore {
  if (options.emptyHistory) {
    return {
      batches: [],
      rows: {},
      categories: structuredClone(CATEGORIES),
      nextId: 10,
      duplicateOnUpload: options.duplicateOnUpload ?? false,
    }
  }

  return {
    batches: [pendingBatch(), confirmedBatch()],
    rows: {
      [PENDING_ID]: pendingRows(),
      [CONFIRMED_ID]: confirmedRows(),
    },
    categories: structuredClone(CATEGORIES),
    nextId: 10,
    duplicateOnUpload: options.duplicateOnUpload ?? false,
  }
}

function problem(status: number, code: string, detail: string) {
  return HttpResponse.json(
    { type: "about:blank", title: code, status, code, detail },
    { status }
  )
}

function unauthorizedResponse() {
  return problem(401, "token_invalid", "invalid or missing access token")
}

function notFoundResponse() {
  return problem(404, "import_not_found", "import batch not found")
}

function invalidStateResponse() {
  return problem(409, "invalid_state", "the import batch cannot be modified")
}

function validationResponse(code: string, detail: string) {
  return problem(422, code, detail)
}

function recomputeCounts(batch: ImportBatchDto, rows: ImportRowDto[]) {
  batch.total_rows = rows.length
  batch.duplicate_rows = rows.filter(
    (item) => item.status === "duplicate"
  ).length
  batch.imported_rows = rows.filter(
    (item) => item.status === "imported"
  ).length
  batch.rejected_rows = rows.filter(
    (item) => item.status === "rejected"
  ).length
}

function batchOf(store: ImportMockStore, id: string) {
  return store.batches.find((batch) => batch.id === id)
}

function rowsOf(store: ImportMockStore, id: string) {
  return store.rows[id] ?? []
}


type ParsedUploadPart = {
  name: string
  filename: string | null
  contentType: string | null
  text: string
}

async function readMultipart(request: Request): Promise<ParsedUploadPart[] | null> {
  const contentType = request.headers.get("content-type") ?? ""
  const boundaryMatch = /boundary=(?:"([^"]+)"|([^;]+))/i.exec(contentType)
  const boundary = boundaryMatch?.[1] ?? boundaryMatch?.[2]
  if (!boundary) return null

  const bytes = new Uint8Array(await request.arrayBuffer())
  const raw = new TextDecoder("latin1").decode(bytes)
  const parts: ParsedUploadPart[] = []

  for (const segment of raw.split(`--${boundary}`)) {
    if (!segment || segment === "--\r\n" || segment === "--") continue
    const normalized = segment.replace(/^\r\n/, "")
    const headerEnd = normalized.indexOf("\r\n\r\n")
    if (headerEnd < 0) continue
    const headerBlock = normalized.slice(0, headerEnd)
    const body = normalized.slice(headerEnd + 4).replace(/\r\n$/, "")
    const name = /name="([^"]*)"/i.exec(headerBlock)?.[1]
    if (!name) continue
    parts.push({
      name,
      filename: /filename="([^"]*)"/i.exec(headerBlock)?.[1] ?? null,
      contentType: /content-type:\s*([^\r\n]+)/i.exec(headerBlock)?.[1] ?? null,
      text: body,
    })
  }

  return parts
}

async function readJson(request: Request): Promise<Record<string, unknown> | null> {
  try {
    const body: unknown = await request.json()
    if (typeof body !== "object" || body === null) return null
    return body as Record<string, unknown>
  } catch {
    return null
  }
}

function previewFor(
  dataset: DatasetKind,
  id: string,
  filename: string,
  sourceKind: ImportSourceKind
): { batch: ImportBatchDto; rows: ImportRowDto[] } {
  const now = new Date().toISOString()
  if (dataset === "transactions") {
    const mapping = {
      date: { header: "Fecha", index: 0, confidence: "1" },
      income_amount: { header: "Ingreso", index: 1, confidence: "0.8" },
      expense_amount: { header: "Gasto", index: 2, confidence: "0.8" },
      note: { header: "Nota", index: 3, confidence: "0.9" },
    }
    const rows = [
      row(id, 1, {
        kind: "transaction",
        status: "new",
        include: true,
        date: "2025-10-02",
        transaction_type: "expense",
        amount: "89.50",
        currency: "MXN",
        note: "Café",
      }),
      row(id, 2, {
        kind: "transaction",
        status: "new",
        include: true,
        date: "2025-10-05",
        transaction_type: "income",
        amount: "2500.00",
        currency: "MXN",
        note: "Freelance",
      }),
      row(id, 3, {
        kind: "transaction",
        status: "duplicate",
        include: false,
        date: "2025-10-05",
        transaction_type: "income",
        amount: "2500.00",
        currency: "MXN",
        note: "Freelance",
      }),
      row(id, 4, {
        kind: "transaction",
        status: "invalid",
        include: false,
        note: "Monto vacío",
        error_code: "invalid_number",
      }),
    ]
    return {
      batch: {
        id,
        filename,
        source_kind: sourceKind,
        dataset_kind: dataset,
        status: "pending_review",
        total_rows: rows.length,
        imported_rows: 0,
        duplicate_rows: 1,
        rejected_rows: 0,
        header_row: 1,
        mapping,
        mapping_source: "ai",
        mapping_warnings: [
          {
            code: "ambiguous_header",
            detail: "more than one column matches note",
          },
        ],
        created_at: now,
        confirmed_at: null,
      },
      rows,
    }
  }

  const mapping = {
    date: { header: "Fecha", index: 0, confidence: "1" },
    asset: { header: "Activo", index: 1, confidence: "1" },
    op_type: { header: "Tipo", index: 2, confidence: "1" },
    quantity: { header: "Cantidad", index: 3, confidence: "1" },
    fiat_amount: { header: "Monto", index: 4, confidence: "0.75" },
  }
  const rows = [
    row(id, 1, {
      kind: "investment",
      status: "new",
      include: true,
      date: "2025-10-03",
      asset_symbol: "BTC",
      op_type: "buy",
      quantity: "0.001",
      price_usd: "61000",
      fee_usd: "1",
    }),
    row(id, 2, {
      kind: "investment",
      status: "invalid",
      include: false,
      date: "2025-10-04",
      asset_symbol: "ETH",
      op_type: "sell",
      quantity: "0",
      error_code: "invalid_number",
    }),
  ]
  return {
    batch: {
      id,
      filename,
      source_kind: sourceKind,
      dataset_kind: dataset,
      status: "pending_review",
      total_rows: rows.length,
      imported_rows: 0,
      duplicate_rows: 0,
      rejected_rows: 0,
      header_row: 1,
      mapping,
      mapping_source: "ai",
      mapping_warnings: [],
      created_at: now,
      confirmed_at: null,
    },
    rows,
  }
}

function parseMapping(
  dataset: DatasetKind,
  raw: unknown,
  current: ImportBatchDto["mapping"]
): ImportBatchDto["mapping"] | null {
  if (typeof raw !== "object" || raw === null) return null
  const fields = MAPPING_FIELDS_BY_DATASET[dataset]
  const result: ImportBatchDto["mapping"] = {}
  const used = new Set<number>()

  for (const [field, value] of Object.entries(raw as Record<string, unknown>)) {
    if (!fields.includes(field)) return null
    let input: MappingColumnInput | null = null
    if (typeof value === "string") {
      input = { header: value }
    } else if (typeof value === "object" && value !== null) {
      input = value as MappingColumnInput
    }
    if (!input || typeof input.header !== "string" || !input.header.trim()) {
      return null
    }
    const known = Object.values(current).find(
      (column) => column.header === input?.header
    )
    const index =
      typeof input.index === "number" ? input.index : (known?.index ?? -1)
    if (!Number.isInteger(index) || index < 0 || used.has(index)) return null
    used.add(index)
    result[field] = {
      header: input.header,
      index,
      confidence: input.confidence ?? null,
    }
  }

  if (missingRequiredMappingFields(dataset, result).length > 0) return null
  return result
}

function updateRowCategory(
  row: ImportRowDto,
  category: CatalogOption | null
) {
  row.category_id = category?.id
  row.category_name = category?.name
  if (row.error_code === "unknown_category") {
    row.error_code = undefined
    row.error_detail = undefined
    if (category) row.status = "new"
  }
}

function confirmRows(rows: ImportRowDto[]) {
  let skipped = 0
  const rejected: { row_number: number; error_code?: string }[] = []

  for (const item of rows) {
    if (item.status === "invalid") {
      item.status = "rejected"
      item.include = false
      rejected.push({
        row_number: item.row_number,
        error_code: item.error_code,
      })
      continue
    }
    if (item.status === "new" && item.include) {
      item.status = "imported"
      continue
    }
    if (item.status === "duplicate" && item.include) {
      item.status = "skipped"
      skipped += 1
    }
  }

  return { rejected, skipped }
}

export function importHandlers(
  store: ImportMockStore,
  options: ImportMockOptions = {}
) {
  const guard = () => (options.unauthorized ? unauthorizedResponse() : null)

  return [
    http.post("*/api/v1/imports", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked

      const parts = await readMultipart(request)
      if (!parts) {
        return validationResponse("invalid_body", "invalid multipart body")
      }

      const file = parts.find((part) => part.name === "file")
      const datasetRaw = parts.find(
        (part) => part.name === "dataset_kind"
      )?.text
      const sourceRaw = parts.find((part) => part.name === "source_kind")?.text

      if (!file || file.filename === null || datasetRaw === undefined) {
        return validationResponse(
          "invalid_body",
          "file and dataset_kind are required"
        )
      }
      if (!file.filename.toLowerCase().endsWith(".csv")) {
        return validationResponse(
          "unsupported_file",
          "only CSV exports are supported"
        )
      }
      if (new TextEncoder().encode(file.text).length > MAX_UPLOAD_BYTES) {
        return problem(413, "file_too_large", "the file exceeds the 5 MiB limit")
      }
      if (datasetRaw !== "transactions" && datasetRaw !== "investments") {
        return validationResponse("invalid_body", "invalid dataset_kind")
      }
      const sourceKind =
        sourceRaw === "sheets_export" || sourceRaw === "source_csv"
          ? sourceRaw
          : "source_csv"
      if (store.duplicateOnUpload) {
        return problem(
          409,
          "duplicate_batch",
          `a pending import of this file already exists: ${PENDING_ID}`
        )
      }

      const id = `30000000-0000-4000-8000-${String(store.nextId).padStart(
        12,
        "0"
      )}`
      store.nextId += 1
      const preview = previewFor(datasetRaw, id, file.filename, sourceKind)
      store.batches.unshift(preview.batch)
      store.rows[id] = preview.rows
      return HttpResponse.json(preview.batch, { status: 201 })
    }),

    http.get("*/api/v1/imports", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const status = url.searchParams.get("status")
      const limit = Number(url.searchParams.get("limit") ?? 20)
      const items = store.batches
        .filter((batch) => (status ? batch.status === status : true))
        .slice(0, Number.isFinite(limit) ? limit : 20)
      const response: ImportHistoryResponse = { items, next_cursor: null }
      return HttpResponse.json(response)
    }),

    http.get<{ id: string }>("*/api/v1/imports/:id", ({ request, params }) => {
      const blocked = guard()
      if (blocked) return blocked
      const batch = batchOf(store, params.id)
      if (!batch) return notFoundResponse()
      const url = new URL(request.url)
      const rowStatus = url.searchParams.get("row_status")
      const rowCursor = Number(url.searchParams.get("row_cursor") ?? 0)
      const rowLimit = Number(url.searchParams.get("row_limit") ?? 200)
      const allRows = rowsOf(store, params.id)
      const stats = {
        new_rows: allRows.filter((item) => item.status === "new").length,
        invalid_rows: allRows.filter((item) => item.status === "invalid")
          .length,
        included_rows: allRows.filter(
          (item) =>
            (item.status === "new" || item.status === "duplicate") &&
            item.include
        ).length,
        skipped_rows: allRows.filter((item) => item.status === "skipped")
          .length,
      }
      const all = allRows
        .filter((item) => (rowStatus ? item.status === rowStatus : true))
        .filter((item) => (rowCursor ? item.row_number > rowCursor : true))
      const rows = all.slice(
        0,
        Number.isFinite(rowLimit) ? Math.min(rowLimit, 1000) : 200
      )
      const next =
        all.length > rows.length
          ? rows[rows.length - 1]?.row_number ?? null
          : null
      return HttpResponse.json({
        batch,
        rows,
        stats,
        next_cursor: next,
      })
    }),

    http.patch<{ id: string }>(
      "*/api/v1/imports/:id/mapping",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const batch = batchOf(store, params.id)
        if (!batch) return notFoundResponse()
        if (batch.status !== "pending_review") return invalidStateResponse()

        const body = await readJson(request)
        if (!body) return validationResponse("invalid_body", "invalid body")
        const mapping = parseMapping(
          batch.dataset_kind,
          body.mapping,
          batch.mapping
        )
        if (!mapping) {
          return validationResponse(
            "invalid_mapping",
            "missing required fields or duplicate columns"
          )
        }

        batch.mapping = mapping
        batch.mapping_source = "manual"
        batch.mapping_warnings = []
        if (typeof body.header_row === "number" && body.header_row >= 1) {
          batch.header_row = body.header_row
        }
        const rows = rowsOf(store, params.id)
        for (const item of rows) {
          if (item.error_code === "missing_mapping") {
            item.error_code = undefined
            item.error_detail = undefined
            item.status = "new"
          }
        }
        recomputeCounts(batch, rows)
        return HttpResponse.json(batch)
      }
    ),

    http.patch<{ id: string }>(
      "*/api/v1/imports/:id/rows",
      async ({ request, params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const batch = batchOf(store, params.id)
        if (!batch) return notFoundResponse()
        if (batch.status !== "pending_review") return invalidStateResponse()

        const body = await readJson(request)
        if (!body) return validationResponse("invalid_body", "invalid body")
        const rowIds = Array.isArray(body.row_ids)
          ? body.row_ids.filter((id): id is string => typeof id === "string")
          : []
        if (rowIds.length === 0 || rowIds.length > MAX_BULK_ROWS) {
          return validationResponse("validation_error", "invalid row_ids")
        }
        const hasCategory = Object.hasOwn(body, "category_id")
        const hasInclude = typeof body.include === "boolean"
        if (hasCategory === hasInclude) {
          return validationResponse(
            "validation_error",
            "exactly one of category_id or include must be provided"
          )
        }

        const rows = rowsOf(store, params.id).filter((item) =>
          rowIds.includes(item.id)
        )
        if (rows.length === 0) {
          return validationResponse("invalid_row", "no rows matched")
        }

        if (hasCategory) {
          const categoryId = body.category_id
          if (batch.dataset_kind === "investments") {
            return validationResponse(
              "invalid_row",
              "investment rows cannot have a category"
            )
          }
          if (
            categoryId !== null &&
            (typeof categoryId !== "string" ||
              !store.categories.some((category) => category.id === categoryId))
          ) {
            return validationResponse(
              "invalid_reference",
              "unknown category reference"
            )
          }
          const category =
            typeof categoryId === "string"
              ? store.categories.find((item) => item.id === categoryId) ?? null
              : null
          for (const item of rows) updateRowCategory(item, category)
        } else {
          const include = body.include === true
          for (const item of rows) {
            if (item.status === "new" || item.status === "duplicate") {
              item.include = include
            }
          }
        }

        recomputeCounts(batch, rowsOf(store, params.id))
        return HttpResponse.json(batch)
      }
    ),

    http.post<{ id: string }>(
      "*/api/v1/imports/:id/confirm",
      ({ params }) => {
        const blocked = guard()
        if (blocked) return blocked
        const batch = batchOf(store, params.id)
        if (!batch) return notFoundResponse()
        if (batch.status === "cancelled" || batch.status === "failed") {
          return invalidStateResponse()
        }
        const rows = rowsOf(store, params.id)
        if (batch.status === "confirmed") {
          return HttpResponse.json({
            ...batch,
            rejected: rows
              .filter((item) => item.status === "rejected")
              .map((item) => ({
                row_number: item.row_number,
                error_code: item.error_code,
              })),
            skipped_duplicates: 0,
          })
        }

        const result = confirmRows(rows)
        batch.status = "confirmed"
        batch.confirmed_at = new Date().toISOString()
        recomputeCounts(batch, rows)
        return HttpResponse.json({
          ...batch,
          rejected: result.rejected,
          skipped_duplicates: result.skipped,
        })
      }
    ),

    http.delete<{ id: string }>("*/api/v1/imports/:id", ({ params }) => {
      const blocked = guard()
      if (blocked) return blocked
      const batch = batchOf(store, params.id)
      if (!batch) return notFoundResponse()
      if (batch.status !== "pending_review") return invalidStateResponse()
      batch.status = "cancelled"
      for (const item of rowsOf(store, params.id)) {
        item.include = false
      }
      return new HttpResponse(null, { status: 204 })
    }),

    http.get("*/api/v1/categories", () => {
      const blocked = guard()
      if (blocked) return blocked
      return HttpResponse.json({
        items: store.categories,
        total: store.categories.length,
        limit: 100,
        offset: 0,
      })
    }),
  ]
}

export const importsHandlers = importHandlers

export const IMPORT_MOCK_IDS = {
  pending: PENDING_ID,
  confirmed: CONFIRMED_ID,
}

export function importRowsFor(store: ImportMockStore, id: string) {
  return rowsOf(store, id)
}

export function importBatchFor(store: ImportMockStore, id: string) {
  return batchOf(store, id)
}

