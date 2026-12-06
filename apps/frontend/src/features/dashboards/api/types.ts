import type { z } from "zod"

import type {
  ForecastParamsFormValues,
  ForecastParamsRequest,
} from "../domain/schemas"
import {
  forecastParamsResponseSchema,
  forecastPointSchema,
  forecastResponseSchema,
  forecastSummarySchema,
  kpiListSchema,
  kpiSchema,
  kpiUnitSchema,
  monthlySummarySchema,
  monthSurplusSchema,
  portfolioBriefSchema,
  savingsResponseSchema,
  savingsSummarySchema,
  scenarioProjectionSchema,
  windowSummarySchema,
} from "../domain/schemas"

export type PortfolioBrief = z.infer<typeof portfolioBriefSchema>
export type MonthlySummary = z.infer<typeof monthlySummarySchema>
export type MonthSurplus = z.infer<typeof monthSurplusSchema>
export type WindowSummary = z.infer<typeof windowSummarySchema>
export type SavingsSummary = z.infer<typeof savingsSummarySchema>
export type SavingsResponse = z.infer<typeof savingsResponseSchema>
export type Kpi = z.infer<typeof kpiSchema>
export type KpiUnit = z.infer<typeof kpiUnitSchema>
export type KpiList = z.infer<typeof kpiListSchema>
export type ForecastParamsResponse = z.infer<
  typeof forecastParamsResponseSchema
>
export type ForecastPoint = z.infer<typeof forecastPointSchema>
export type ForecastSummary = z.infer<typeof forecastSummarySchema>
export type ScenarioProjection = z.infer<typeof scenarioProjectionSchema>
export type ForecastResponse = z.infer<typeof forecastResponseSchema>

export type { ForecastParamsFormValues, ForecastParamsRequest }

export type PeriodQuery = {
  from: string
  to: string
}

export type ForecastQuery = {
  months: number
  asOf?: string
}
