import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import {
  createInvestmentMockStore,
  investmentHandlers,
} from "@/features/investments/api/msw"
import { InvestmentDetailPage } from "@/features/investments/ui/investment-detail-page"

import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({
  push: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: navigation.push }),
}))

describe("given an existing manual operation", () => {
  it("when it is edited then the update is saved and the list is shown", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    server.use(...investmentHandlers(store))

    render(<InvestmentDetailPage id="op-btc-buy" />)

    const quantity = await screen.findByLabelText("Cantidad")
    expect(quantity).toHaveValue("0.01")
    expect(screen.getByLabelText("Nota")).toHaveValue("Compra inicial")

    await user.clear(screen.getByLabelText("Nota"))
    await user.type(screen.getByLabelText("Nota"), "Compra editada")
    await user.click(
      screen.getByRole("button", { name: "Guardar cambios" })
    )

    await waitFor(() => {
      expect(
        store.operations.find((operation) => operation.id === "op-btc-buy")
          ?.note
      ).toBe("Compra editada")
    })
    expect(navigation.push).toHaveBeenCalledWith("/investments")
  })

  it("when delete is confirmed then the operation is soft-deleted", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    server.use(...investmentHandlers(store))

    render(<InvestmentDetailPage id="op-btc-buy" />)
    await screen.findByLabelText("Cantidad")

    await user.click(screen.getByRole("button", { name: "Eliminar" }))
    const dialog = await screen.findByRole("alertdialog")
    expect(
      within(dialog).getByText("¿Eliminar esta operación?")
    ).toBeInTheDocument()
    expect(
      within(dialog).getByText(
        "Se recalcularán tus posiciones y tu ganancia o pérdida."
      )
    ).toBeInTheDocument()
    await user.click(within(dialog).getByRole("button", { name: "Eliminar" }))

    await waitFor(() => {
      expect(
        store.operations.find((operation) => operation.id === "op-btc-buy")
          ?.deleted_at
      ).not.toBeNull()
    })
    expect(navigation.push).toHaveBeenCalledWith("/investments")
  })
})

describe("given a conversion operation", () => {
  it("when the detail renders then it is read-only but can be deleted", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    store.operations[0] = {
      ...store.operations[0],
      type: "conversion_in",
      conversion_id: "conversion-1",
      note: "Conversión BTC a USDC",
    }
    server.use(...investmentHandlers(store))

    render(<InvestmentDetailPage id="op-btc-buy" />)

    expect(
      await screen.findByText("Las conversiones se editan como par")
    ).toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Guardar cambios" })
    ).not.toBeInTheDocument()

    await user.click(screen.getByRole("button", { name: "Eliminar" }))
    const dialog = await screen.findByRole("alertdialog")
    await user.click(within(dialog).getByRole("button", { name: "Eliminar" }))

    await waitFor(() => {
      expect(
        store.operations.find((operation) => operation.id === "op-btc-buy")
          ?.deleted_at
      ).not.toBeNull()
    })
  })
})

describe("given an imported operation", () => {
  it("when the detail renders then it is read-only", async () => {
    const store = createInvestmentMockStore()
    store.operations[0] = {
      ...store.operations[0],
      source: "import",
      external_id: "ext-1",
    }
    server.use(...investmentHandlers(store))

    render(<InvestmentDetailPage id="op-btc-buy" />)

    expect(
      await screen.findByText(
        "Las operaciones importadas son de solo lectura"
      )
    ).toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Guardar cambios" })
    ).not.toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Eliminar" })
    ).not.toBeInTheDocument()
    expect(screen.getByText("Importada")).toBeInTheDocument()
  })
})

describe("given a missing operation", () => {
  it("when the API returns 404 then the detail shows the not found state", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    render(<InvestmentDetailPage id="op-missing" />)

    expect(
      await screen.findByText("No encontramos esta operación")
    ).toBeInTheDocument()
    expect(
      screen
        .getAllByRole("link", { name: "Volver a inversiones" })
        .some((link) => link.getAttribute("href") === "/investments")
    ).toBe(true)
  })
})
