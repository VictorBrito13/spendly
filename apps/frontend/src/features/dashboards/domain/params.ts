import { z } from "zod"

import {
  canonicalMoneyString,
  fractionToPercent,
  percentToFraction,
  trimDecimalZeros,
} from "./format"
import {
  forecastParamsFormSchema,
  forecastParamsResponseSchema,
  type ForecastParamsFormValues,
  type ForecastParamsRequest,
} from "./schemas"

export type ForecastParamsResponse = z.infer<
  typeof forecastParamsResponseSchema
>

export const DEFAULT_FORECAST_PARAMS_FORM: ForecastParamsFormValues = {
  plannedMonthlySavings: "0",
  conservativeHaircutPct: "10",
  annualChangeVolatilesPct: "0",
  annualYieldStablesPct: "0",
}

export function formValuesFromResponse(
  response: ForecastParamsResponse
): ForecastParamsFormValues {
  return {
    plannedMonthlySavings: trimDecimalZeros(
      response.planned_monthly_savings
    ),
    conservativeHaircutPct:
      fractionToPercent(response.conservative_haircut) ?? "0",
    annualChangeVolatilesPct:
      fractionToPercent(response.annual_change_volatiles) ?? "0",
    annualYieldStablesPct:
      fractionToPercent(response.annual_yield_stables) ?? "0",
  }
}

export function requestFromFormValues(
  values: ForecastParamsFormValues
): ForecastParamsRequest {
  return {
    planned_monthly_savings:
      canonicalMoneyString(values.plannedMonthlySavings) ?? "0.00",
    conservative_haircut:
      percentToFraction(values.conservativeHaircutPct) ?? "0.00",
    annual_change_volatiles:
      percentToFraction(values.annualChangeVolatilesPct) ?? "0.00",
    annual_yield_stables:
      percentToFraction(values.annualYieldStablesPct) ?? "0.00",
  }
}

export function validateForecastParamsForm(values: ForecastParamsFormValues) {
  return forecastParamsFormSchema.safeParse(values)
}
