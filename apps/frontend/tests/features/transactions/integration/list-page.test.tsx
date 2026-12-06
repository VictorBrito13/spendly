import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import {
  createTransactionMockStore,
  transactionHandlers,
} from "@/features/transactions/api/msw"
import { TransactionListPage } from "@/features/transactions/ui/transaction-list-page"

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

describe("given the transactions list", () => {
  it("when it renders then it shows rows, transfers distinct and pending banner", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(<TransactionListPage />)

    expect(
      screen.getByRole("heading", { name: "Movimientos" })
    ).toBeInTheDocument()
    expect(await screen.findByText("Comida")).toBeInTheDocument()
    expect(screen.getByText("Retiro Bitso")).toBeInTheDocument()
    expect(screen.getByText("Pago nómina")).toBeInTheDocument()
    expect(
      within(screen.getByRole("table")).getByText("Transferencia")
    ).toBeInTheDocument()
    expect(screen.getByText("−$145.00")).toBeInTheDocument()
    expect(screen.getByText("$1,000.00")).toBeInTheDocument()
    expect(
      screen.getByText("Hay 1 movimiento por categorizar")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Nuevo movimiento" })
    ).toHaveAttribute("href", "/transactions/new")
  })

  it("when a text filter is applied then only matches remain and the URL is updated", async () => {
    const user = userEvent.setup()
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(<TransactionListPage />)
    await screen.findByText("Comida")

    await user.type(screen.getByLabelText("Buscar por nota"), "comida")
    await user.click(screen.getByRole("button", { name: "Filtrar" }))

    await waitFor(() => {
      expect(screen.queryByText("Pago nómina")).not.toBeInTheDocument()
    })
    expect(screen.getByText("Comida")).toBeInTheDocument()
    expect(navigation.replace).toHaveBeenCalledWith("/transactions?q=comida")
  })

  it("when a filter has no matches then it shows the filtered empty state and can clear", async () => {
    const user = userEvent.setup()
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(<TransactionListPage />)
    await screen.findByText("Comida")

    await user.type(screen.getByLabelText("Buscar por nota"), "zzz")
    await user.click(screen.getByRole("button", { name: "Filtrar" }))

    expect(await screen.findByText("Sin resultados")).toBeInTheDocument()

    await user.click(
      screen.getAllByRole("button", { name: "Limpiar filtros" })[0]
    )

    expect(await screen.findByText("Comida")).toBeInTheDocument()
    expect(navigation.replace).toHaveBeenLastCalledWith("/transactions")
  })

  it("when paging then the next page is requested and rendered", async () => {
    const user = userEvent.setup()
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(<TransactionListPage initialLimit={2} />)
    await screen.findByText("Comida")

    expect(screen.getAllByText(/Página 1 de 3/).length).toBeGreaterThan(0)
    expect(screen.queryByText("Pago nómina")).not.toBeInTheDocument()

    await user.click(
      screen.getAllByRole("button", { name: "Siguiente" })[0]
    )

    expect(await screen.findByText("Pago nómina")).toBeInTheDocument()
    expect(screen.getAllByText(/Página 2 de 3/).length).toBeGreaterThan(0)
    expect(navigation.replace).toHaveBeenCalledWith(
      "/transactions?page=2&limit=2"
    )
  })

  it("when the list fails then it shows an error and retry reloads", async () => {
    const user = userEvent.setup()
    server.use(
      http.get("*/api/v1/transactions", () =>
        HttpResponse.json(
          { code: "internal_error", detail: "boom" },
          { status: 500 }
        )
      )
    )

    render(<TransactionListPage />)

    expect(
      await screen.findByText("No pudimos cargar los movimientos")
    ).toBeInTheDocument()

    server.resetHandlers()
    server.use(...transactionHandlers(createTransactionMockStore()))

    await user.click(screen.getByRole("button", { name: "Reintentar" }))

    expect(await screen.findByText("Comida")).toBeInTheDocument()
  })
})
