import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import NewTransactionRoutePage from "@/app/(app)/transactions/new/page"
import {
  createTransactionMockStore,
  transactionHandlers,
} from "@/features/transactions/api/msw"
import { TransactionNewPage } from "@/features/transactions/ui/transaction-new-page"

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

async function selectOption(
  user: ReturnType<typeof userEvent.setup>,
  label: string,
  option: string
) {
  await user.click(screen.getByRole("combobox", { name: label }))
  await user.click(await screen.findByRole("option", { name: option }))
}

describe("given the new transaction page", () => {
  it("when the type changes to transfer then the category hides and from/to appear", async () => {
    const user = userEvent.setup()
    server.use(...transactionHandlers(createTransactionMockStore()))

    render(<TransactionNewPage />)

    expect(screen.getByText("Categoría")).toBeInTheDocument()

    await user.click(screen.getByText("Transferencia"))

    expect(screen.queryByText("Categoría")).not.toBeInTheDocument()
    expect(screen.getByText("Desde")).toBeInTheDocument()
    expect(screen.getByText("Hacia")).toBeInTheDocument()
  })

  it("when the query prefills transfer then it starts as a transfer", async () => {
    server.use(...transactionHandlers(createTransactionMockStore()))

    const element = await NewTransactionRoutePage({
      searchParams: Promise.resolve({ type: "transfer" }),
    })
    render(element)

    expect(screen.queryByText("Categoría")).not.toBeInTheDocument()
    expect(
      await screen.findByRole("combobox", { name: "Desde" })
    ).toBeInTheDocument()
  })

  it("when a transfer uses the same custodian then it is blocked until from and to differ", async () => {
    const user = userEvent.setup()
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    render(<TransactionNewPage initialType="transfer" />)

    await waitFor(() => {
      expect(screen.getByRole("combobox", { name: "Desde" })).toBeEnabled()
    })

    await user.type(screen.getByLabelText("Monto"), "1000")
    await selectOption(user, "Desde", "Revolut")
    await selectOption(user, "Hacia", "Revolut")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText("El origen y el destino deben ser distintos.")
    ).toBeInTheDocument()
    expect(store.transactions).toHaveLength(6)
    expect(navigation.push).not.toHaveBeenCalled()

    await selectOption(user, "Hacia", "Bitso")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(store.transactions).toHaveLength(7)
    })
    expect(store.transactions[6]).toMatchObject({
      type: "transfer",
      amount: "1000.00",
      custodian_id: "c0000000-0000-4000-8000-000000000001",
      custodian_to_id: "c0000000-0000-4000-8000-000000000003",
      category_id: null,
      source: "manual",
    })
    expect(navigation.push).toHaveBeenCalledWith("/transactions")
  })

  it("when saving and adding another then the form resets but stays on the page", async () => {
    const user = userEvent.setup()
    const store = createTransactionMockStore()
    server.use(...transactionHandlers(store))

    render(<TransactionNewPage />)

    await waitFor(() => {
      expect(screen.getByRole("combobox", { name: "Categoría" })).toBeEnabled()
    })

    await user.type(screen.getByLabelText("Monto"), "145.00")
    await user.click(
      screen.getByRole("button", { name: "Guardar y registrar otro" })
    )

    await waitFor(() => {
      expect(store.transactions).toHaveLength(7)
    })
    expect(screen.getByLabelText("Monto")).toHaveValue("")
    expect(navigation.push).not.toHaveBeenCalled()
  })

  it("when the server rejects the create then the form shows the reason", async () => {
    const user = userEvent.setup()
    server.use(...transactionHandlers(createTransactionMockStore()))
    server.use(
      http.post("*/api/v1/transactions", () =>
        HttpResponse.json(
          { code: "validation_error", detail: "invalid" },
          { status: 422 }
        )
      )
    )

    render(<TransactionNewPage />)

    await waitFor(() => {
      expect(screen.getByRole("combobox", { name: "Categoría" })).toBeEnabled()
    })

    await user.type(screen.getByLabelText("Monto"), "145.00")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText("Revisa los datos e inténtalo de nuevo.")
    ).toBeInTheDocument()
    expect(navigation.push).not.toHaveBeenCalled()
  })
})
