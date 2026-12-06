import { describe, expect, it } from "vitest"

import {
  getDashboard,
  getForecast,
  getForecastParams,
  getKpis,
  getSavings,
  saveForecastParams,
} from "@/features/dashboards/api/client"
import {
  createDashboardMockStore,
  dashboardHandlers,
} from "@/features/dashboards/api/msw"

import { server } from "../../../mocks/server"

describe("given the dashboards API adapter", () => {
  it("when a month has data then the Panel summary carries every figure", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const summary = await getDashboard("2026-08")

    expect(summary.month).toBe("2026-08")
    expect(summary.has_data).toBe(true)
    expect(summary.income).toBe("24831.00")
    expect(summary.real_spending).toBe("6950.90")
    expect(summary.surplus).toBe("17880.10")
    expect(summary.savings_rate_pct).toBe("72.01")
    expect(summary.contributed_to_savings).toBe("20052.12")
    expect(summary.portfolio?.fees_mxn_total).toBe("229.25")
  })

  it("when a month has no data then the API still answers 200 with zeros", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const summary = await getDashboard("2024-01")

    expect(summary.has_data).toBe(false)
    expect(summary.income).toBe("0.00")
    expect(summary.surplus).toBe("0.00")
  })

  it("when savings are requested then monthly rows and 6/12 summaries are returned", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const report = await getSavings({ from: "2026-06", to: "2026-11" })

    expect(report.months).toHaveLength(6)
    expect(report.summary.last_6_months.months_used).toBe(6)
    expect(report.summary.last_6_months.income).toBe("88337.00")
    expect(report.summary.last_6_months.average_surplus).toBe("6542.78")
    expect(report.summary.last_12_months.income).toBe("154705.00")
    expect(report.summary.last_12_months.positive_months).toBe(8)
  })

  it("when KPIs are requested then unavailable indicators keep a stable reason", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const kpis = await getKpis({ from: "2025-12", to: "2026-11" })

    const fees = kpis.find((kpi) => kpi.id === "fees_paid_lifetime")
    expect(fees?.value).toBe("229.25")
    expect(fees?.formula_key).toBe("F26")

    const emergency = kpis.find(
      (kpi) => kpi.id === "emergency_coverage_months"
    )
    expect(emergency?.available).toBe(false)
    expect(emergency?.reason).toBe("not_modeled")
  })

  it("when history is insufficient then window KPIs are unavailable", async () => {
    const store = createDashboardMockStore({ insufficientHistory: true })
    server.use(...dashboardHandlers(store))

    const kpis = await getKpis({ from: "2026-06", to: "2026-11" })
    const average = kpis.find(
      (kpi) => kpi.id === "average_surplus" && kpi.period?.from === "2026-06"
    )

    expect(average?.available).toBe(false)
    expect(average?.reason).toBe("insufficient_history")
  })

  it("when the forecast is requested then all three scenarios match the workbook", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const forecast = await getForecast({ months: 6, asOf: "2026-11" })

    expect(forecast.scenarios.map((scenario) => scenario.scenario)).toEqual([
      "plan",
      "historical",
      "conservative",
    ])
    expect(forecast.scenarios[0].summary_6m.cumulative_savings).toBe("45000.00")
    expect(forecast.scenarios[0].summary_6m.net_worth).toBe("103034.09")
    expect(forecast.scenarios[1].summary_6m.cumulative_savings).toBe("39256.66")
    expect(forecast.scenarios[2].summary_6m.cumulative_savings).toBe("27787.90")
    expect(forecast.scenarios[2].summary_12m.net_worth).toBe("113609.88")
    expect(forecast.scenarios[0].points).toHaveLength(6)
  })

  it("when params are saved then the forecast picks up the new Plan", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    const before = await getForecastParams()
    expect(before.is_default).toBe(true)

    const saved = await saveForecastParams({
      planned_monthly_savings: "8000.00",
      conservative_haircut: "0.20",
      annual_change_volatiles: "0.00",
      annual_yield_stables: "0.00",
    })
    expect(saved.is_default).toBe(false)
    expect(saved.planned_monthly_savings).toBe("8000.00")
    expect(store.forecastParams.planned_monthly_savings).toBe("8000.00")

    const forecast = await getForecast({ months: 12, asOf: "2026-11" })
    expect(forecast.scenarios[0].monthly_savings).toBe("8000.00")
    expect(forecast.scenarios[2].monthly_savings).toBe("4116.73")
  })

  it("when params are invalid then the API rejects them with 422", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store))

    await expect(
      saveForecastParams({
        planned_monthly_savings: "7500.00",
        conservative_haircut: "1.5",
        annual_change_volatiles: "0.00",
        annual_yield_stables: "0.00",
      })
    ).rejects.toMatchObject({
      status: 422,
      code: "invalid_forecast_params",
    })
  })

  it("when the session is missing then the API answers 401", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store, { unauthorized: true }))

    await expect(getDashboard("2026-11")).rejects.toMatchObject({
      status: 401,
      code: "unauthorized",
    })
  })

  it("when the owner cannot read dashboards then the API answers 403", async () => {
    const store = createDashboardMockStore()
    server.use(...dashboardHandlers(store, { forbidden: true }))

    await expect(
      getSavings({ from: "2026-06", to: "2026-11" })
    ).rejects.toMatchObject({
      status: 403,
      code: "forbidden",
    })
  })
})
