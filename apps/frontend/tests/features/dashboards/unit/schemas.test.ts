import { describe, expect, it } from "vitest"

import {
  requestFromFormValues,
  validateForecastParamsForm,
} from "@/features/dashboards/domain/params"
import {
  forecastParamsFormSchema,
  forecastParamsRequestSchema,
  forecastParamsResponseSchema,
  type ForecastParamsFormValues,
} from "@/features/dashboards/domain/schemas"

function validForm(): ForecastParamsFormValues {
  return {
    plannedMonthlySavings: "7500",
    conservativeHaircutPct: "10",
    annualChangeVolatilesPct: "0",
    annualYieldStablesPct: "-5",
  }
}

describe("given the forecast parameters form", () => {
  it("when valid then it converts percentages to fractions", () => {
    const parsed = forecastParamsFormSchema.parse(validForm())
    expect(requestFromFormValues(parsed)).toEqual({
      planned_monthly_savings: "7500.00",
      conservative_haircut: "0.10",
      annual_change_volatiles: "0.00",
      annual_yield_stables: "-0.05",
    })
  })

  it("when the planned savings is negative or over-precise then it is rejected", () => {
    expect(
      validateForecastParamsForm({
        ...validForm(),
        plannedMonthlySavings: "-1",
      }).success
    ).toBe(false)
    expect(
      validateForecastParamsForm({
        ...validForm(),
        plannedMonthlySavings: "10.123",
      }).success
    ).toBe(false)
  })

  it("when percentages fall outside their range then they are rejected", () => {
    expect(
      validateForecastParamsForm({
        ...validForm(),
        conservativeHaircutPct: "110",
      }).success
    ).toBe(false)
    expect(
      validateForecastParamsForm({
        ...validForm(),
        annualChangeVolatilesPct: "-150",
      }).success
    ).toBe(false)
    expect(
      validateForecastParamsForm({
        ...validForm(),
        annualYieldStablesPct: "150",
      }).success
    ).toBe(false)
  })
})

describe("given the forecast params wire contract", () => {
  it("when the response has decimal strings then it parses", () => {
    expect(
      forecastParamsResponseSchema.safeParse({
        planned_monthly_savings: "7500.00",
        conservative_haircut: "0.10",
        annual_change_volatiles: "0.00",
        annual_yield_stables: "0.05",
        is_default: true,
        updated_at: null,
      }).success
    ).toBe(true)
  })

  it("when the request has extra or out-of-range fields then it is rejected", () => {
    const request = {
      planned_monthly_savings: "7500.00",
      conservative_haircut: "0.10",
      annual_change_volatiles: "0.00",
      annual_yield_stables: "0.00",
    }
    expect(forecastParamsRequestSchema.safeParse(request).success).toBe(true)
    expect(
      forecastParamsRequestSchema.safeParse({ ...request, extra: "1" }).success
    ).toBe(false)
    expect(
      forecastParamsRequestSchema.safeParse({
        ...request,
        conservative_haircut: "1.5",
      }).success
    ).toBe(false)
  })
})
