import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { beforeAll, describe, expect, it, vi } from "vitest"

import {
  createImportMockStore,
  importHandlers,
} from "@/features/imports/api/msw"
import { ImportsPage } from "@/features/imports/ui/imports-page"

import { server } from "../../../mocks/server"
import { installMultipartFetch } from "../multipart-fetch"

beforeAll(() => {
  installMultipartFetch()
})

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

function fileInput() {
  const input = document.querySelector<HTMLInputElement>('input[type="file"]')
  if (!input) throw new Error("file input not found")
  return input
}

describe("given the imports page", () => {
  it("when history loads then it shows past imports and their status", async () => {
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportsPage />)

    expect(
      screen.getByRole("heading", { name: "Importar" })
    ).toBeInTheDocument()
    expect(
      await screen.findByText("gastos-2025-09.csv")
    ).toBeInTheDocument()
    expect(screen.getByText("inversiones-2025.csv")).toBeInTheDocument()
    expect(screen.getByText("En revisión")).toBeInTheDocument()
    expect(screen.getByText("Confirmada")).toBeInTheDocument()
  })

  it("when a CSV is selected then it uploads and opens the review page", async () => {
    const user = userEvent.setup()
    const store = createImportMockStore()
    server.use(...importHandlers(store))

    render(<ImportsPage />)
    await screen.findByText("gastos-2025-09.csv")

    const file = new File(
      ["fecha,monto\n2025-10-01,100"],
      "nuevo.csv",
      { type: "text/csv" }
    )
    await user.upload(fileInput(), file)

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith(
        "/imports/30000000-0000-4000-8000-000000000010"
      )
    })
    expect(store.batches[0]?.filename).toBe("nuevo.csv")
    await waitFor(() => {
      expect(
        screen.queryByText(/Analizando archivo/)
      ).not.toBeInTheDocument()
    })
    expect(
      screen.getByRole("combobox", { name: "Tipo de datos" })
    ).toBeEnabled()
  })

  it("when an xlsx is selected then it shows the accepted format alert", async () => {
    const user = userEvent.setup({ applyAccept: false })
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportsPage />)
    await screen.findByText("gastos-2025-09.csv")

    await user.upload(
      fileInput(),
      new File(["binary"], "gastos.xlsx")
    )

    expect(
      await screen.findByText("No se pudo importar el archivo")
    ).toBeInTheDocument()
    expect(screen.getByText(/Solo aceptamos archivos CSV/)).toBeInTheDocument()
    expect(navigation.push).not.toHaveBeenCalled()
  })

  it("when the upload is a duplicate batch then the 409 copy is shown", async () => {
    const user = userEvent.setup()
    server.use(
      ...importHandlers(
        createImportMockStore({ duplicateOnUpload: true })
      )
    )

    render(<ImportsPage />)
    await screen.findByText("gastos-2025-09.csv")

    await user.upload(
      fileInput(),
      new File(["fecha,monto\n2025-10-01,100"], "nuevo.csv", {
        type: "text/csv",
      })
    )

    expect(
      await screen.findByText(/Ya existe una importación pendiente/)
    ).toBeInTheDocument()
    expect(navigation.push).not.toHaveBeenCalled()
  })

  it("when there is no history then it shows the empty state", async () => {
    server.use(
      ...importHandlers(createImportMockStore({ emptyHistory: true }))
    )

    render(<ImportsPage />)

    expect(
      await screen.findByText("Aún no importas archivos.")
    ).toBeInTheDocument()
  })

  it("when the history fails then retry reloads it", async () => {
    const user = userEvent.setup()
    server.use(
      http.get("*/api/v1/imports", () =>
        HttpResponse.json(
          { code: "internal_error", detail: "boom" },
          { status: 500 }
        )
      )
    )

    render(<ImportsPage />)

    expect(
      await screen.findByText("No pudimos cargar las importaciones")
    ).toBeInTheDocument()

    server.resetHandlers()
    server.use(...importHandlers(createImportMockStore()))

    await user.click(screen.getByRole("button", { name: "Reintentar" }))

    expect(await screen.findByText("gastos-2025-09.csv")).toBeInTheDocument()
  })

  it("when a pending import is discarded then it becomes discarded", async () => {
    const user = userEvent.setup()
    server.use(...importHandlers(createImportMockStore()))

    render(<ImportsPage />)
    const filename = await screen.findByText("gastos-2025-09.csv")
    const row = filename.closest("tr")
    if (!row) throw new Error("row not found")

    await user.click(within(row).getByRole("button", { name: "Descartar" }))
    const dialog = await screen.findByRole("alertdialog")
    await user.click(
      within(dialog).getByRole("button", {
        name: "Descartar importación",
      })
    )

    expect(await screen.findByText("Descartada")).toBeInTheDocument()
  })
})
