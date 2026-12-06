import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import {
  IMPORT_MOCK_IDS,
  createImportMockStore,
  importBatchFor,
  importHandlers,
  importRowsFor,
} from "@/features/imports/api/msw"
import { saveImportHeaderColumns } from "@/features/imports/domain/csv"
import { ImportDetailPage } from "@/features/imports/ui/import-detail-page"

import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({
  push: vi.fn(),
  replace: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({
    push: navigation.push,
    replace: navigation.replace,
  }),
}))

describe("given a pending import review", () => {
  it("when it loads then it shows the summary, mapping and parsed rows", async () => {
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)

    expect(
      await screen.findByRole("heading", { name: "Revisar importación" })
    ).toBeInTheDocument()
    expect(screen.getByText("Nuevas")).toBeInTheDocument()
    expect(screen.getByText("Duplicadas")).toBeInTheDocument()
    expect(screen.getByText("Inválidas")).toBeInTheDocument()
    expect(screen.getByText("Importadas")).toBeInTheDocument()

    expect(await screen.findByText("Comida")).toBeInTheDocument()
    expect(screen.getByText("Pasajes")).toBeInTheDocument()
    expect(screen.getByText("La fecha no es válida.")).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Confirmar importación" })
    ).toBeEnabled()
  })

  it("when it loads then the row table is paginated", async () => {
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)

    await screen.findByText("Comida")
    expect(
      screen.getByRole("combobox", { name: "Filas por página" })
    ).toBeInTheDocument()
    expect(screen.getByText("Página 1 de 1")).toBeInTheDocument()
  })

  it("when rows span pages then totals use the whole import, not the page", async () => {
    const store = createImportMockStore()
    const rows = importRowsFor(store, IMPORT_MOCK_IDS.pending)
    const template = rows[0]
    if (template) {
      const start = rows.length
      const end = start + 7
      for (let index = start + 1; index <= end; index += 1) {
        rows.push({
          ...structuredClone(template),
          id: `40000000-0000-4000-8000-${String(index).padStart(12, "0")}`,
          row_number: index,
          external_id: `import:v1:${IMPORT_MOCK_IDS.pending}:${index}`,
        })
      }
    }
    const batch = importBatchFor(store, IMPORT_MOCK_IDS.pending)
    if (batch) batch.total_rows = rows.length
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)

    await screen.findAllByText("Comida")
    const newCard = screen
      .getByText("Nuevas")
      .closest("[data-slot='stat-card']")
    expect(newCard).not.toBeNull()
    expect(
      within(newCard as HTMLElement).getByText("9")
    ).toBeInTheDocument()
    expect(
      screen.getByText("9 movimientos listos para importar")
    ).toBeInTheDocument()
    expect(screen.getByText("Página 1 de 2")).toBeInTheDocument()
  })

  it("when required mapping is missing then confirm is disabled", async () => {
    const store = createImportMockStore()
    const batch = importBatchFor(store, IMPORT_MOCK_IDS.pending)
    if (batch) delete batch.mapping.date
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)

    expect(
      (await screen.findAllByText("Faltan columnas obligatorias")).length
    ).toBeGreaterThan(0)
    expect(
      screen.getByRole("button", { name: "Confirmar importación" })
    ).toBeDisabled()
  })

  it("when the mapping is corrected then it is saved and reanalyzed", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Comida")

    await user.click(screen.getByRole("combobox", { name: "Custodio" }))
    await user.click(await screen.findByRole("option", { name: "Sin asignar" }))

    await user.click(screen.getByRole("combobox", { name: "Nota" }))
    await user.click(await screen.findByRole("option", { name: "Custodio" }))

    await user.click(
      screen.getByRole("button", { name: "Guardar y reanalizar" })
    )

    await waitFor(() => {
      const batch = importBatchFor(store, IMPORT_MOCK_IDS.pending)
      expect(batch?.mapping_source).toBe("manual")
      expect(batch?.mapping.note?.header).toBe("Custodio")
      expect(batch?.mapping.custodian).toBeUndefined()
    })
  })

  it("when upload captured the headers then an unmapped column can be assigned", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    const batch = importBatchFor(store, IMPORT_MOCK_IDS.pending)
    if (batch) delete batch.mapping.custodian
    saveImportHeaderColumns(IMPORT_MOCK_IDS.pending, [
      { header: "Fecha", index: 0 },
      { header: "Ingreso", index: 1 },
      { header: "Gasto", index: 2 },
      { header: "Nota", index: 3 },
      { header: "Categoría", index: 4 },
      { header: "Custodio", index: 5 },
    ])
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Comida")

    await user.click(screen.getByRole("combobox", { name: "Custodio" }))
    await user.click(
      await screen.findByRole("option", { name: "Custodio" })
    )
    await user.click(
      screen.getByRole("button", { name: "Guardar y reanalizar" })
    )

    await waitFor(() => {
      expect(
        importBatchFor(store, IMPORT_MOCK_IDS.pending)?.mapping.custodian
          ?.header
      ).toBe("Custodio")
    })
  })

  it("when a category is applied to the selection then only those rows change", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Comida")

    await user.click(
      screen.getByRole("checkbox", { name: "Seleccionar fila 1" })
    )
    await user.click(
      screen.getByRole("checkbox", { name: "Seleccionar fila 2" })
    )

    await user.click(
      screen.getByRole("combobox", {
        name: "Categoría para las seleccionadas",
      })
    )
    await user.click(await screen.findByRole("option", { name: "Opcional" }))
    await user.click(
      screen.getByRole("button", { name: "Aplicar a las seleccionadas" })
    )

    await waitFor(() => {
      const rows = importRowsFor(store, IMPORT_MOCK_IDS.pending)
      const categoryId = store.categories.find(
        (category) => category.name === "Opcional"
      )?.id
      expect(rows.find((row) => row.row_number === 1)?.category_id).toBe(
        categoryId
      )
      expect(rows.find((row) => row.row_number === 2)?.category_id).toBe(
        categoryId
      )
      expect(rows.find((row) => row.row_number === 3)?.category_id).toBe(
        undefined
      )
    })
  })

  it("when a duplicate is forced in then it is included", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Pasajes")

    await user.click(screen.getByRole("checkbox", { name: "Incluir fila 3" }))

    await waitFor(() => {
      const rows = importRowsFor(store, IMPORT_MOCK_IDS.pending)
      expect(rows.find((row) => row.row_number === 3)?.include).toBe(true)
    })
  })

  it("when confirmed then totals and rejected rows are shown read-only", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Comida")

    await user.click(
      screen.getByRole("button", { name: "Confirmar importación" })
    )
    const dialog = await screen.findByRole("alertdialog")
    await user.click(
      within(dialog).getByRole("button", {
        name: "Confirmar importación",
      })
    )

    expect(
      await screen.findByText(/Se importaron 2 movimientos/)
    ).toBeInTheDocument()
    expect(
      await screen.findByText("Filas rechazadas (2)")
    ).toBeInTheDocument()
    expect(
      screen.getByText(/Fila 4 · La fecha no es válida/)
    ).toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Confirmar importación" })
    ).not.toBeInTheDocument()
    expect(
      screen.queryByText("Mapeo de columnas")
    ).not.toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Ver movimientos" })
    ).toHaveAttribute("href", "/transactions")
  })

  it("when the backend rejects the state then a 409 message is shown", async () => {
    const user = userEvent.setup()
    server.use(
      http.post("*/api/v1/imports/:id/confirm", () =>
        HttpResponse.json(
          {
            code: "invalid_state",
            detail: "the import batch cannot be modified",
          },
          { status: 409 }
        )
      ),
      ...importHandlers(createImportMockStore())
    )

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.pending} />)
    await screen.findByText("Comida")

    await user.click(
      screen.getByRole("button", { name: "Confirmar importación" })
    )
    const dialog = await screen.findByRole("alertdialog")
    await user.click(
      within(dialog).getByRole("button", {
        name: "Confirmar importación",
      })
    )

    expect(
      await screen.findByText("No se pudo completar la acción")
    ).toBeInTheDocument()
    expect(
      screen.getByText(/ya no se puede modificar/)
    ).toBeInTheDocument()
  })
})

describe("given a confirmed import", () => {
  it("when it opens then it is read-only and shows the imported totals", async () => {
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportDetailPage id={IMPORT_MOCK_IDS.confirmed} />)

    expect(
      await screen.findByText("Importación confirmada")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Ver inversiones" })
    ).toHaveAttribute("href", "/investments")
    expect(
      screen.getByRole("link", { name: "Nueva importación" })
    ).toHaveAttribute("href", "/imports")
    expect(
      screen.queryByRole("combobox", { name: "Filas por página" })
    ).not.toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Confirmar importación" })
    ).not.toBeInTheDocument()
    expect(screen.queryByText("Mapeo de columnas")).not.toBeInTheDocument()
  })
})

describe("given a missing import", () => {
  it("when it does not exist then it shows the not found state", async () => {
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportDetailPage id="import-missing" />)

    expect(
      await screen.findByText("No encontramos esta importación")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Volver a importaciones" })
    ).toHaveAttribute("href", "/imports")
  })
})
