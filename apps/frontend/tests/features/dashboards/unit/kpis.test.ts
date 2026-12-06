import { describe, expect, it } from "vitest"

import {
  FORECAST_SCENARIOS,
  scenarioDefinition,
  scenarioLabel,
} from "@/features/dashboards/domain/forecast"
import { FORMULAS } from "@/features/dashboards/domain/formulas"
import {
  describeKpiUnavailable,
  kpiDefinition,
  kpiLabel,
} from "@/features/dashboards/domain/kpis"
import type { Kpi } from "@/features/dashboards/api/types"

function kpi(overrides: Partial<Kpi>): Kpi {
  return {
    id: "period_income",
    value: "154705.00",
    unit: "money_mxn",
    available: true,
    reason: null,
    formula_key: "F0",
    period: { from: "2025-12", to: "2026-11" },
    ...overrides,
  }
}

describe("given the KPI copy", () => {
  it("when labeling a period KPI then it uses the Spanish workbook label", () => {
    expect(kpiLabel(kpi({}))).toBe("Ingresos")
    expect(kpiDefinition(kpi({}))).toBe(FORMULAS.F0)
  })

  it("when a window KPI repeats then the label names the window", () => {
    const average = kpi({
      id: "average_surplus",
      formula_key: "F8",
      period: { from: "2026-06", to: "2026-11" },
    })
    expect(kpiLabel(average)).toBe("Promedio de ahorro (6 meses)")
  })

  it("when a category KPI is returned then its label is humanized", () => {
    expect(
      kpiLabel(
        kpi({
          id: "spending_by_category_necesario",
          formula_key: "F17",
        })
      )
    ).toBe("Gasto en Necesario")
    expect(
      kpiLabel(
        kpi({
          id: "spending_by_category_opcional_all_time",
          formula_key: "F17",
          period: null,
        })
      )
    ).toBe("Gasto histórico en Opcional")
  })

  it("when an indicator is unavailable then the reason is explained", () => {
    expect(describeKpiUnavailable("insufficient_history")).toBe(
      "Necesitas al menos 3 meses de datos para este indicador."
    )
    expect(describeKpiUnavailable("not_modeled")).toBe(
      "Este indicador aún no está disponible."
    )
  })

  it("when labeling scenarios then it uses Plan, Histórico and Conservador", () => {
    expect(FORECAST_SCENARIOS.map((scenario) => scenario.label)).toEqual([
      "Plan",
      "Histórico",
      "Conservador",
    ])
    expect(scenarioLabel("historical")).toBe("Histórico")
    expect(scenarioDefinition("conservative")).toBe(FORMULAS.F23)
  })
})
