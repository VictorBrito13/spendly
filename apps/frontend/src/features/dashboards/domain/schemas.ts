import { z } from "zod"

export const monthStringSchema = z
  .string()
  .regex(/^\d{4}-(0[1-9]|1[0-2])$/, "Usa el formato AAAA-MM.")

export const decimalStringSchema = z
  .string()
  .regex(/^-?\d+(\.\d+)?$/, "Usa un número decimal.")

export const portfolioBriefSchema = z.object({
  total_value_mxn: decimalStringSchema,
  net_invested_mxn: decimalStringSchema,
  pnl_mxn: decimalStringSchema,
  realized_pnl_mxn: decimalStringSchema,
  unrealized_pnl_mxn: decimalStringSchema,
  fees_usd_total: decimalStringSchema,
  fees_mxn_total: decimalStringSchema,
  return_pct: decimalStringSchema.nullable(),
  liquid_value_mxn: decimalStringSchema,
  volatile_value_mxn: decimalStringSchema,
  liquid_pct: decimalStringSchema,
  volatile_pct: decimalStringSchema,
  priced_at: z.string().nullable(),
  stale_prices: z.array(z.string()),
  unpriced_assets: z.array(z.string()),
})

export const monthlySummarySchema = z.object({
  month: monthStringSchema,
  has_data: z.boolean(),
  income: decimalStringSchema,
  real_spending: decimalStringSchema,
  surplus: decimalStringSchema,
  savings_rate_pct: decimalStringSchema,
  non_real_spending: decimalStringSchema,
  net_savings: decimalStringSchema,
  contributed_to_savings: decimalStringSchema,
  cumulative_net_worth: decimalStringSchema,
  net_worth_basis: z.string(),
  liquid_balance: decimalStringSchema.nullable(),
  portfolio: portfolioBriefSchema.nullable(),
})

export const monthSurplusSchema = z.object({
  month: monthStringSchema,
  surplus: decimalStringSchema,
})

export const windowSummarySchema = z.object({
  window: z.number().int().nonnegative(),
  months_used: z.number().int().nonnegative(),
  income: decimalStringSchema,
  real_spending: decimalStringSchema,
  non_real_spending: decimalStringSchema,
  surplus: decimalStringSchema,
  contributed_to_savings: decimalStringSchema,
  net_savings: decimalStringSchema,
  average_surplus: decimalStringSchema,
  average_spending: decimalStringSchema,
  average_income: decimalStringSchema,
  savings_rate_pct: decimalStringSchema,
  contribution_rate_pct: decimalStringSchema,
  positive_months: z.number().int().nonnegative(),
  positive_months_pct: decimalStringSchema,
  best_month: monthSurplusSchema.nullable(),
  worst_month: monthSurplusSchema.nullable(),
})

export const savingsSummarySchema = z.object({
  last_6_months: windowSummarySchema,
  last_12_months: windowSummarySchema,
  positive_months: z.number().int().nonnegative(),
  positive_months_pct: decimalStringSchema,
  best_month: monthSurplusSchema.nullable(),
  worst_month: monthSurplusSchema.nullable(),
})

export const savingsResponseSchema = z.object({
  from: monthStringSchema,
  to: monthStringSchema,
  months: z.array(monthlySummarySchema),
  summary: savingsSummarySchema,
})

export const kpiUnitSchema = z.enum([
  "money_mxn",
  "percent",
  "count",
  "months",
])

export const kpiSchema = z.object({
  id: z.string(),
  value: decimalStringSchema.nullable(),
  unit: kpiUnitSchema,
  available: z.boolean(),
  reason: z.string().nullable(),
  formula_key: z.string(),
  period: z
    .object({
      from: monthStringSchema,
      to: monthStringSchema,
    })
    .nullable(),
})

export const kpiListSchema = z.array(kpiSchema)

export const forecastParamsResponseSchema = z.object({
  planned_monthly_savings: decimalStringSchema,
  conservative_haircut: decimalStringSchema,
  annual_change_volatiles: decimalStringSchema,
  annual_yield_stables: decimalStringSchema,
  is_default: z.boolean(),
  updated_at: z.string().nullable(),
})

const fractionStringSchema = z
  .string()
  .trim()
  .regex(/^-?\d+(\.\d{1,8})?$/, "Usa una fracción decimal de hasta 8 decimales.")

export const forecastParamsRequestSchema = z
  .object({
    planned_monthly_savings: z
      .string()
      .trim()
      .regex(/^\d+(\.\d{1,2})?$/, "Usa un monto positivo con hasta 2 decimales."),
    conservative_haircut: fractionStringSchema.refine(
      (value) => {
        const parsed = Number(value)
        return parsed >= 0 && parsed <= 1
      },
      { message: "El recorte debe estar entre 0 y 1." }
    ),
    annual_change_volatiles: fractionStringSchema.refine(
      (value) => {
        const parsed = Number(value)
        return parsed >= -1 && parsed <= 1
      },
      { message: "El cambio anual debe estar entre -1 y 1." }
    ),
    annual_yield_stables: fractionStringSchema.refine(
      (value) => {
        const parsed = Number(value)
        return parsed >= -1 && parsed <= 1
      },
      { message: "El rendimiento anual debe estar entre -1 y 1." }
    ),
  })
  .strict()

export const forecastPointSchema = z.object({
  month: monthStringSchema,
  index: z.number().int().nonnegative(),
  cumulative_savings: decimalStringSchema,
  net_worth: decimalStringSchema,
})

export const forecastSummarySchema = z.object({
  months: z.number().int().nonnegative(),
  cumulative_savings: decimalStringSchema,
  net_worth: decimalStringSchema,
})

export const scenarioProjectionSchema = z.object({
  scenario: z.enum(["plan", "historical", "conservative"]),
  monthly_savings: decimalStringSchema,
  available: z.boolean(),
  months_used: z.number().int().nonnegative(),
  points: z.array(forecastPointSchema),
  summary_6m: forecastSummarySchema,
  summary_12m: forecastSummarySchema,
})

export const forecastResponseSchema = z.object({
  as_of: monthStringSchema,
  start_month: monthStringSchema,
  months: z.number().int().positive(),
  params: forecastParamsResponseSchema,
  insufficient_history: z.boolean(),
  cumulative_net_worth_base: decimalStringSchema,
  volatile_value: decimalStringSchema,
  stable_value: decimalStringSchema,
  stable_negative: z.boolean(),
  scenarios: z.array(scenarioProjectionSchema),
})

const percentageInputSchema = (min: number, max: number) =>
  z
    .string()
    .trim()
    .regex(/^-?\d+(\.\d{1,6})?$/, "Usa un porcentaje con hasta 6 decimales.")
    .refine(
      (value) => {
        const parsed = Number(value)
        return parsed >= min && parsed <= max
      },
      { message: `Usa un porcentaje entre ${min} y ${max}.` }
    )

export const forecastParamsFormSchema = z.object({
  plannedMonthlySavings: z
    .string()
    .trim()
    .regex(/^\d+(\.\d{1,2})?$/, "Usa un monto positivo con hasta 2 decimales."),
  conservativeHaircutPct: percentageInputSchema(0, 100),
  annualChangeVolatilesPct: percentageInputSchema(-100, 100),
  annualYieldStablesPct: percentageInputSchema(-100, 100),
})

export type ForecastParamsFormValues = z.infer<typeof forecastParamsFormSchema>

export type ForecastParamsRequest = z.infer<typeof forecastParamsRequestSchema>
