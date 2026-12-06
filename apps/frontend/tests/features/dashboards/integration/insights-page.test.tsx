import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import {
  createDashboardMockStore,
  dashboardHandlers,
} from "@/features/dashboards/api/msw"
import { InsightsPage } from "@/features/dashboards/ui/insights-page"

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

describe("given the savings tab", () => {
  it("when it renders then it shows the monthly table, charts and 6/12 summaries", async () => {
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(
      <InsightsPage initialTab="savings" initialRange={6} asOf="2026-11" />
    )

    expect(
      screen.getByRole("heading", { name: "Análisis" })
    ).toBeInTheDocument()
    expect(await screen.findByText("Ahorro por mes")).toBeInTheDocument()
    expect(screen.getByText("Últimos 6 meses")).toBeInTheDocument()
    expect(screen.getByText("Últimos 12 meses")).toBeInTheDocument()
    expect(screen.getByText("$88,337.00")).toBeInTheDocument()
    expect(screen.getByText("$154,705.00")).toBeInTheDocument()
    expect(
      screen.getAllByText("Ago 2026 · $17,880.10").length
    ).toBeGreaterThan(0)
    expect(screen.getAllByText("Ago 2026").length).toBeGreaterThan(0)
  })

  it("when the range changes then the URL keeps tab and range", async () => {
    const user = userEvent.setup()
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(
      <InsightsPage initialTab="savings" initialRange={6} asOf="2026-11" />
    )
    await screen.findByText("Ahorro por mes")

    await user.click(screen.getByRole("radio", { name: "12 meses" }))

    expect(navigation.replace).toHaveBeenCalledWith(
      "/insights?tab=savings&range=12"
    )
  })

  it("when there is no history then it shows the savings empty state", async () => {
    server.use(...dashboardHandlers(createDashboardMockStore({ empty: true })))

    render(
      <InsightsPage initialTab="savings" initialRange={12} asOf="2026-11" />
    )

    expect(
      await screen.findByText("Aún no hay datos de ahorro")
    ).toBeInTheDocument()
  })
})

describe("given the indicators tab", () => {
  it("when it renders then every KPI has a definition and unavailable reasons", async () => {
    const user = userEvent.setup()
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(
      <InsightsPage initialTab="savings" initialRange={12} asOf="2026-11" />
    )
    await screen.findByText("Ahorro por mes")

    await user.click(screen.getByRole("tab", { name: "Indicadores" }))

    expect(
      await screen.findByText("Comisiones históricas")
    ).toBeInTheDocument()
    expect(screen.getAllByText("$229.25").length).toBeGreaterThan(0)
    expect(screen.getByText("Ingresos de salario")).toBeInTheDocument()
    expect(screen.getByText("Gasto en Necesario")).toBeInTheDocument()
    expect(screen.getByText("Cobertura de emergencia")).toBeInTheDocument()
    expect(
      screen.getByText("Este indicador aún no está disponible.")
    ).toBeInTheDocument()

    await user.click(
      screen.getByRole("button", {
        name: "Ver definición de Comisiones históricas",
      })
    )

    expect(
      await screen.findByText(/Comisiones pagadas en operaciones/)
    ).toBeInTheDocument()
  })

  it("when the history is insufficient then the KPI explains why", async () => {
    server.use(
      ...dashboardHandlers(
        createDashboardMockStore({ insufficientHistory: true })
      )
    )

    render(
      <InsightsPage initialTab="kpis" initialRange={12} asOf="2026-11" />
    )

    expect(
      await screen.findByText("Promedio de ahorro (6 meses)")
    ).toBeInTheDocument()
    expect(
      screen.getAllByText(
        "Necesitas al menos 3 meses de datos para este indicador."
      ).length
    ).toBeGreaterThan(0)
  })
})

describe("given the forecast tab", () => {
  it("when a scenario is selected then the API points are shown", async () => {
    const user = userEvent.setup()
    server.use(...dashboardHandlers(createDashboardMockStore()))

    render(
      <InsightsPage initialTab="forecast" initialRange={12} asOf="2026-11" />
    )

    expect(await screen.findByText("Proyección de ahorro")).toBeInTheDocument()
    expect(screen.getByRole("tab", { name: "Plan" })).toBeInTheDocument()
    expect(
      screen.getByRole("tab", { name: "Histórico" })
    ).toBeInTheDocument()
    expect(
      screen.getByRole("tab", { name: "Conservador" })
    ).toBeInTheDocument()
    expect(
      screen.getAllByText("$39,256.66").length
    ).toBeGreaterThan(0)
    expect(
      screen.getAllByText("$113,609.88").length
    ).toBeGreaterThan(0)

    await user.click(screen.getByRole("tab", { name: "Histórico" }))

    expect(
      await screen.findByText("6 meses usados para el cálculo")
    ).toBeInTheDocument()
  })

  it("when the parameters are saved then the forecast reloads", async () => {
    const user = userEvent.setup()
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    render(
      <InsightsPage initialTab="forecast" initialRange={12} asOf="2026-11" />
    )

    const input = await screen.findByLabelText("Ahorro mensual planeado")
    await user.clear(input)
    await user.type(input, "8000")
    await user.click(
      screen.getByRole("button", { name: "Guardar parámetros" })
    )

    await waitFor(() => {
      expect(store.forecastParams.planned_monthly_savings).toBe("8000.00")
    })
    expect(
      await screen.findByText(/8,000\.00 \/ mes/)
    ).toBeInTheDocument()
  })

  it("when insufficient history is reported then the scenario note is visible", async () => {
    server.use(
      ...dashboardHandlers(
        createDashboardMockStore({ insufficientHistory: true })
      )
    )

    render(
      <InsightsPage initialTab="forecast" initialRange={12} asOf="2026-11" />
    )

    expect(
      await screen.findByText(/Los escenarios Histórico y Conservador/)
    ).toBeInTheDocument()
  })
})
