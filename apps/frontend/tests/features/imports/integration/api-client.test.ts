import { http, HttpResponse } from "msw"
import { beforeAll, describe, expect, it } from "vitest"

import {
  cancelImport,
  confirmImport,
  getImport,
  listImports,
  patchImportMapping,
  patchImportRows,
  uploadImport,
} from "@/features/imports/api/client"
import {
  IMPORT_MOCK_IDS,
  createImportMockStore,
  importBatchFor,
  importHandlers,
} from "@/features/imports/api/msw"
import { MAX_UPLOAD_BYTES } from "@/features/imports/domain/types"
import { ApiError } from "@/lib/api-client"

import { server } from "../../../mocks/server"
import { installMultipartFetch } from "../multipart-fetch"

beforeAll(() => {
  installMultipartFetch()
})

function csvFile(name = "nuevo.csv", size = 32) {
  return new File([new Uint8Array(size)], name, { type: "text/csv" })
}

describe("given the imports API handlers", () => {
  it("when a CSV is uploaded then the multipart body is sent without a manual content type", async () => {
    const store = createImportMockStore()
    let contentType: string | null = null
    let dataset: FormDataEntryValue | null = null
    server.use(
      http.post("*/api/v1/imports", async ({ request }) => {
        contentType = request.headers.get("content-type")
        const body = await request.text()
        dataset =
          /name="dataset_kind"\r\n\r\n([^\r]*)/.exec(body)?.[1] ?? null
        return HttpResponse.json(store.batches[0], { status: 201 })
      })
    )

    const batch = await uploadImport(csvFile(), "transactions", "source_csv")

    expect(batch.id).toBe(IMPORT_MOCK_IDS.pending)
    expect(contentType).toContain("multipart/form-data")
    expect(contentType).toContain("boundary=")
    expect(dataset).toBe("transactions")
  })

  it("when a file is uploaded then the batch is persisted and listed", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    const batch = await uploadImport(csvFile(), "transactions")
    const history = await listImports()

    expect(batch.status).toBe("pending_review")
    expect(history.items[0]?.id).toBe(batch.id)
    expect(history.items[0]?.filename).toBe("nuevo.csv")
  })

  it("when an xlsx is uploaded then it is rejected as unsupported", async () => {
    server.use(...importHandlers(createImportMockStore()))

    await expect(
      uploadImport(csvFile("gastos.xlsx"), "transactions")
    ).rejects.toMatchObject({ status: 422, code: "unsupported_file" })
  })

  it("when the file exceeds the limit then it is rejected as too large", async () => {
    server.use(...importHandlers(createImportMockStore()))

    await expect(
      uploadImport(
        csvFile("grande.csv", MAX_UPLOAD_BYTES + 1),
        "transactions"
      )
    ).rejects.toMatchObject({ status: 413, code: "file_too_large" })
  })

  it("when a pending batch already has the same file then it returns 409", async () => {
    server.use(
      ...importHandlers(
        createImportMockStore({ duplicateOnUpload: true })
      )
    )

    await expect(
      uploadImport(csvFile(), "transactions")
    ).rejects.toMatchObject({ status: 409, code: "duplicate_batch" })
  })

  it("when a batch is fetched then its mapping and rows are returned", async () => {
    server.use(...importHandlers(createImportMockStore()))

    const detail = await getImport(IMPORT_MOCK_IDS.pending, {
      row_limit: 1000,
    })

    expect(detail.batch.filename).toBe("gastos-2025-09.csv")
    expect(detail.batch.mapping.date.header).toBe("Fecha")
    expect(detail.rows).toHaveLength(5)
    expect(detail.rows.map((row) => row.status)).toContain("duplicate")
  })

  it("when the mapping is corrected then extraction is marked manual", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    const current = importBatchFor(store, IMPORT_MOCK_IDS.pending)
    const batch = await patchImportMapping(IMPORT_MOCK_IDS.pending, {
      header_row: 2,
      mapping: {
        date: { header: "Fecha", index: 0 },
        income_amount: { header: "Ingreso", index: 1 },
        expense_amount: { header: "Gasto", index: 2 },
        category: { header: "Categoría", index: 4 },
        note: { header: "Custodio", index: 5 },
      },
    })

    expect(batch.mapping_source).toBe("manual")
    expect(batch.header_row).toBe(2)
    expect(batch.mapping.note?.header).toBe("Custodio")
    expect(batch.mapping.custodian).toBeUndefined()
    expect(current?.mapping_source).toBe("manual")
  })

  it("when rows are bulk updated then the batch counts change", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    const detail = await getImport(IMPORT_MOCK_IDS.pending)
    const duplicate = detail.rows.find((row) => row.status === "duplicate")

    await patchImportRows(IMPORT_MOCK_IDS.pending, {
      row_ids: [duplicate?.id ?? ""],
      include: true,
    })

    const updated = await getImport(IMPORT_MOCK_IDS.pending)
    const row = updated.rows.find((item) => item.id === duplicate?.id)
    expect(row?.include).toBe(true)
  })

  it("when a category is assigned in bulk then exactly those rows change", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    const detail = await getImport(IMPORT_MOCK_IDS.pending)
    const target = detail.rows[0]
    const categoryId = store.categories[1].id

    const batch = await patchImportRows(IMPORT_MOCK_IDS.pending, {
      row_ids: [target.id],
      category_id: categoryId,
    })
    const updated = await getImport(IMPORT_MOCK_IDS.pending)

    expect(batch.mapping_source).toBe(detail.batch.mapping_source)
    expect(
      updated.rows.find((row) => row.id === target.id)?.category_id
    ).toBe(categoryId)
    expect(
      updated.rows.find((row) => row.id !== target.id)?.category_id
    ).not.toBe(categoryId)
  })

  it("when a batch is confirmed then totals and rejected rows are returned", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    const result = await confirmImport(IMPORT_MOCK_IDS.pending)

    expect(result.status).toBe("confirmed")
    expect(result.imported_rows).toBe(2)
    expect(result.rejected_rows).toBe(2)
    expect(result.rejected).toHaveLength(2)
    expect(result.skipped_duplicates).toBe(0)

    const again = await confirmImport(IMPORT_MOCK_IDS.pending)
    expect(again.imported_rows).toBe(result.imported_rows)
  })

  it("when a pending batch is cancelled then it becomes read-only", async () => {
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    await cancelImport(IMPORT_MOCK_IDS.pending)
    const detail = await getImport(IMPORT_MOCK_IDS.pending)

    expect(detail.batch.status).toBe("cancelled")
    await expect(cancelImport(IMPORT_MOCK_IDS.pending)).rejects.toMatchObject({
      status: 409,
      code: "invalid_state",
    })
  })

  it("when the session is missing then every endpoint reports 401", async () => {
    server.use(
      ...importHandlers(createImportMockStore(), { unauthorized: true })
    )

    await expect(listImports()).rejects.toBeInstanceOf(ApiError)
    await expect(listImports()).rejects.toMatchObject({
      status: 401,
      code: "token_invalid",
    })
    await expect(
      uploadImport(csvFile(), "transactions")
    ).rejects.toMatchObject({ status: 401 })
    await expect(
      getImport(IMPORT_MOCK_IDS.pending)
    ).rejects.toMatchObject({ status: 401 })
  })
})
