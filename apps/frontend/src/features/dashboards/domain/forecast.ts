import { formulaText } from "./formulas"

export type ForecastScenarioId = "plan" | "historical" | "conservative"

export type ForecastScenarioMeta = {
  id: ForecastScenarioId
  label: string
  formulaKey: "F21" | "F22" | "F23"
}

export const FORECAST_SCENARIOS: ForecastScenarioMeta[] = [
  {
    id: "plan",
    label: "Plan",
    formulaKey: "F21",
  },
  {
    id: "historical",
    label: "Histórico",
    formulaKey: "F22",
  },
  {
    id: "conservative",
    label: "Conservador",
    formulaKey: "F23",
  },
]

export function isForecastScenario(
  value: unknown
): value is ForecastScenarioId {
  return (
    value === "plan" || value === "historical" || value === "conservative"
  )
}

export function scenarioMeta(
  id: ForecastScenarioId
): ForecastScenarioMeta {
  return (
    FORECAST_SCENARIOS.find((scenario) => scenario.id === id) ??
    FORECAST_SCENARIOS[0]
  )
}

export function scenarioLabel(id: ForecastScenarioId): string {
  return scenarioMeta(id).label
}

export function scenarioDefinition(id: ForecastScenarioId): string {
  return formulaText(scenarioMeta(id).formulaKey)
}
