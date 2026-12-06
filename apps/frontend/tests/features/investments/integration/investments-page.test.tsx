import { render, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it } from "vitest"

import {
  createInvestmentMockStore,
  investmentHandlers,
  seededPortfolio,
} from "@/features/investments/api/msw"
import { InvestmentsPage } from "@/features/investments/ui/investments-page"

import { server } from "../../../mocks/server"

describe("given a loaded portfolio", () => {
  it("when the dashboard renders then it shows values, PNL, fees and liquidity", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    render(<InvestmentsPage />)

    expect(
      screen.getByRole("heading", { name: "Inversiones" })
    ).toBeInTheDocument()

    expect(await screen.findByText("$50,656.95")).toBeInTheDocument()
    expect(screen.getByText("USD 2,762.10")).toBeInTheDocument()
    expect(screen.getByText("−$3,326.96")).toBeInTheDocument()
    expect(screen.getByText("Realizada: −$1,144.67")).toBeInTheDocument()
    expect(screen.getByText("No realizada: −$2,182.29")).toBeInTheDocument()
    expect(screen.getByText("−6.16 %")).toBeInTheDocument()
    expect(screen.getByText("51.52 % / 48.48 %")).toBeInTheDocument()

    expect(screen.getByText("Comisiones")).toBeInTheDocument()
    expect(screen.getByText("$229.25")).toBeInTheDocument()
    expect(screen.getByText("USD 12.50")).toBeInTheDocument()

    expect(screen.getByText("Pesos")).toBeInTheDocument()
    expect(screen.getByText("Stablecoins")).toBeInTheDocument()
    expect(screen.getByText("Cripto")).toBeInTheDocument()
    expect(screen.getByText("Oro")).toBeInTheDocument()

    expect(screen.getByText("BTC")).toBeInTheDocument()
    expect(screen.getByText("0.00643065")).toBeInTheDocument()
  })

  it("when positions are grouped by custodian then the unassigned row is shown", async () => {
    const user = userEvent.setup()
    server.use(...investmentHandlers(createInvestmentMockStore()))

    render(<InvestmentsPage />)
    await screen.findByText("$50,656.95")

    await user.click(screen.getByRole("radio", { name: "Por custodio" }))

    expect(await screen.findByText("Sin asignar")).toBeInTheDocument()
    expect(screen.getByText("Bitso")).toBeInTheDocument()
    expect(screen.getByText("Tangem")).toBeInTheDocument()
  })

  it("when the operations tab is opened then recent operations are listed", async () => {
    const user = userEvent.setup()
    server.use(...investmentHandlers(createInvestmentMockStore()))

    render(<InvestmentsPage />)
    await screen.findByText("$50,656.95")

    await user.click(screen.getByRole("tab", { name: "Operaciones" }))

    expect(await screen.findByText("Compra inicial")).toBeInTheDocument()
    expect(screen.getAllByText("Compra").length).toBeGreaterThan(0)
    expect(
      screen.getByRole("link", { name: /Compra inicial/ })
    ).toHaveAttribute("href", "/investments/op-btc-buy")
  })
})

describe("given an empty portfolio", () => {
  it("when the dashboard renders then it shows the investments empty state", async () => {
    server.use(
      ...investmentHandlers(createInvestmentMockStore({ empty: true }))
    )

    render(<InvestmentsPage />)

    expect(
      await screen.findByText("Aún no registras inversiones")
    ).toBeInTheDocument()
    const newOperationLinks = screen.getAllByRole("link", {
      name: "Nueva operación",
    })
    expect(
      newOperationLinks.some(
        (link) => link.getAttribute("href") === "/investments/new"
      )
    ).toBe(true)
  })
})

describe("given portfolio warnings", () => {
  it("when prices are stale or unpriced then the dashboard warns", async () => {
    const store = createInvestmentMockStore()
    store.portfolio = {
      ...seededPortfolio(),
      stale_prices: ["asset-btc"],
      unpriced_assets: ["asset-paxg"],
      estimated_fx: true,
      warnings: ["unpaired_conversion"],
    }
    server.use(...investmentHandlers(store))

    render(<InvestmentsPage />)

    expect(
      await screen.findByText("Hay precios desactualizados en 1 activo.")
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        "1 activo no tiene precio; se excluyen del valor total."
      )
    ).toBeInTheDocument()
    expect(
      screen.getByText("El tipo de cambio usado es estimado.")
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        "Hay una conversión sin par vinculado; revisa sus dos movimientos."
      )
    ).toBeInTheDocument()
  })
})

describe("given the API rejects the session", () => {
  it("when the portfolio cannot load then it offers a retry", async () => {
    server.use(
      ...investmentHandlers(createInvestmentMockStore(), {
        unauthorized: true,
      })
    )

    render(<InvestmentsPage />)

    expect(
      await screen.findByText("No pudimos cargar tu portafolio")
    ).toBeInTheDocument()
    expect(
      screen.getByText("Tu sesión expiró. Inicia sesión de nuevo.")
    ).toBeInTheDocument()
    expect(
      within(screen.getByRole("alert")).getByRole("button", {
        name: "Reintentar",
      })
    ).toBeInTheDocument()
  })
})
