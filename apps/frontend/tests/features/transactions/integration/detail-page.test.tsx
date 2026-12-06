import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import {
  createTransactionMockStore,
  transactionHandlers,
} from "@/features/transactions/api/msw"
import { TransactionDetailPage } from "@/features/transactions/ui/transaction-detail-page"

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

const EXPENSE_ID = "10000000-0000-4000-8000-000000000001"
const IMPORTED_ID = "10000000-0000-4000-8000-000000000004"

describe("given an imported transaction", () => {
  it("when it is opened then locked fields are read-only and only category and note can change", async () => {
    const user = userEvent.setup()
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    render(<TransactionDetailPage id={IMPORTED_ID} />)

    expect(
      await screen.findByRole("heading", { name: "Detalle de movimiento" })
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        "Este movimiento viene de una importación. Solo puedes cambiar la categoría y la nota."
      )
    ).toBeInTheDocument()
    expect(screen.getByLabelText("Monto")).toBeDisabled()
    expect(screen.getByLabelText("Fecha")).toBeDisabled()

    const note = screen.getByLabelText("Nota")
    expect(note).toBeEnabled()
    await user.clear(note)
    await user.type(note, "Súper corregido")
    await user.click(
      screen.getByRole("button", { name: "Guardar cambios" })
    )

    await waitFor(() => {
      expect(
        store.transactions.find((item) => item.id === IMPORTED_ID)?.note
      ).toBe("Súper corregido")
    })
    expect(
      store.transactions.find((item) => item.id === IMPORTED_ID)?.amount
    ).toBe("850.50")
  })
})

describe("given a manual transaction", () => {
  it("when it is edited and then deleted then the changes persist and it leaves the list", async () => {
    const user = userEvent.setup()
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    render(<TransactionDetailPage id={EXPENSE_ID} />)

    expect(
      await screen.findByRole("heading", { name: "Detalle de movimiento" })
    ).toBeInTheDocument()

    const amount = screen.getByLabelText("Monto")
    await user.clear(amount)
    await user.type(amount, "200.00")
    await user.click(
      screen.getByRole("button", { name: "Guardar cambios" })
    )

    await waitFor(() => {
      expect(
        store.transactions.find((item) => item.id === EXPENSE_ID)?.amount
      ).toBe("200.00")
    })

    await user.click(screen.getByRole("button", { name: "Eliminar" }))

    const dialog = await screen.findByRole("alertdialog")
    expect(
      within(dialog).getByText("¿Eliminar este movimiento?")
    ).toBeInTheDocument()
    expect(within(dialog).getByText(/05\/12\/2026/)).toBeInTheDocument()
    expect(within(dialog).getByText(/−\$200\.00/)).toBeInTheDocument()

    await user.click(within(dialog).getByRole("button", { name: "Eliminar" }))

    await waitFor(() => {
      expect(
        store.transactions.find((item) => item.id === EXPENSE_ID)
      ).toBeUndefined()
    })
    expect(navigation.push).toHaveBeenCalledWith("/transactions")
  })
})

describe("given a missing transaction", () => {
  it("when it is not found then it shows the 404 state", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(
      <TransactionDetailPage id="99999999-9999-4999-8999-999999999999" />
    )

    expect(
      await screen.findByText("No encontramos este movimiento")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Volver a movimientos" })
    ).toHaveAttribute("href", "/transactions")
  })
})

describe("given a transaction that fails to load", () => {
  it("when retry is pressed then it reloads", async () => {
    const user = userEvent.setup()
    server.use(
      http.get("*/api/v1/transactions/:id", () =>
        HttpResponse.json(
          { code: "internal_error", detail: "boom" },
          { status: 500 }
        )
      )
    )

    render(<TransactionDetailPage id={EXPENSE_ID} />)

    expect(
      await screen.findByText("No pudimos cargar el movimiento")
    ).toBeInTheDocument()

    server.resetHandlers()
    server.use(...transactionHandlers(createTransactionMockStore()))

    await user.click(screen.getByRole("button", { name: "Reintentar" }))

    expect(
      await screen.findByRole("heading", { name: "Detalle de movimiento" })
    ).toBeInTheDocument()
  })
})
