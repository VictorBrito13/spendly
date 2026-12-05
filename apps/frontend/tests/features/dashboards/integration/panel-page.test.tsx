import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import {
  createDashboardMockStore,
  dashboardHandlers,
} from "@/features/dashboards/api/msw"
import { PanelPage } from "@/features/dashboards/ui/panel-page"

import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({
  replace: vi.fn(),
  push: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({
    push: navigation.push,
    replace: navigation.replace,
  }),
}))

describe("given a month with data", () => {
  it("when the Panel renders then it shows the month KPIs, portfolio and quick links", async () => {
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(<PanelPage initialMonth="2026-11" />)

    expect(
      screen.getByRole("heading", { name: "Panel" })
    ).toBeInTheDocument()
    expect(await screen.findByText("+$6,500.00")).toBeInTheDocument()
    expect(screen.getByText("Ingresos")).toBeInTheDocument()
    expect(screen.getAllByText("$9,500.00").length).toBeGreaterThan(0)
    expect(screen.getByText("$3,000.00")).toBeInTheDocument()
    expect(screen.getByText("68.42 %")).toBeInTheDocument()
    expect(screen.getByText("Patrimonio")).toBeInTheDocument()
    expect(screen.getByText("$58,042.09")).toBeInTheDocument()

    expect(await screen.findByText("$50,656.95")).toBeInTheDocument()
    expect(screen.getByText("Portafolio")).toBeInTheDocument()

    expect(screen.getByRole("link", { name: "Gasto" })).toHaveAttribute(
      "href",
      "/transactions/new?type=expense"
    )
    expect(screen.getByRole("link", { name: "Ingreso" })).toHaveAttribute(
      "href",
      "/transactions/new?type=income"
    )
    expect(screen.getByRole("link", { name: "Inversión" })).toHaveAttribute(
      "href",
      "/investments/new"
    )
    expect(
      screen.getByRole("link", { name: "Ver todos" })
    ).toHaveAttribute("href", "/transactions")
  })

  it("when the month changes then the URL keeps the selected month", async () => {
    const user = userEvent.setup()
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(<PanelPage initialMonth="2026-11" />)
    await screen.findByText("+$6,500.00")

    await user.click(screen.getByRole("button", { name: "Mes siguiente" }))

    expect(navigation.replace).toHaveBeenCalledWith("/?month=2026-12")
  })
})

describe("given an empty month", () => {
  it("when the Panel renders then it shows the empty state", async () => {
    server.use(...dashboardHandlers(createDashboardMockStore({ empty: true })))

    render(<PanelPage initialMonth="2026-11" />)

    expect(
      await screen.findByText("Sin movimientos en este mes")
    ).toBeInTheDocument()
    expect(
      screen.getAllByRole("link", { name: "Registrar movimiento" }).length
    ).toBeGreaterThan(0)
    expect(screen.getAllByText("—").length).toBeGreaterThan(0)
  })
})

describe("given a failed dashboard request", () => {
  it("when retry succeeds then the Panel renders again", async () => {
    const user = userEvent.setup()
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))
    server.use(
      http.get("*/api/v1/dashboard", () =>
        HttpResponse.json(
          { code: "internal_error", detail: "boom" },
          { status: 500 }
        )
      )
    )

    render(<PanelPage initialMonth="2026-11" />)

    expect(
      await screen.findByText("No pudimos cargar el panel")
    ).toBeInTheDocument()

    server.use(...dashboardHandlers(store))
    await user.click(screen.getByRole("button", { name: "Reintentar" }))

    expect(await screen.findByText("+$6,500.00")).toBeInTheDocument()
  })
})
