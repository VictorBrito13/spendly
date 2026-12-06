import { http, HttpResponse } from "msw"

import { addMonths } from "../domain/month"
import {
  forecastParamsRequestSchema,
  type ForecastParamsRequest,
} from "../domain/schemas"
import type {
  ForecastParamsResponse,
  ForecastResponse,
  Kpi,
  KpiList,
  MonthlySummary,
  PortfolioBrief,
  SavingsResponse,
  ScenarioProjection,
  WindowSummary,
} from "./types"

const LAST_MONTH = "2026-11"
const FIRST_MONTH = "2025-12"
const HISTORY_START_CUMULATIVE_CENTS = 326174

type MonthSeed = {
  month: string
  income: number
  spending: number
  nonReal: number
  contributed: number
}

const MONTH_SEEDS: MonthSeed[] = [
  { month: "2025-12", income: 6000, spending: 8000, nonReal: 0, contributed: 2000 },
  { month: "2026-01", income: 14668, spending: 7000, nonReal: 0, contributed: 2000 },
  { month: "2026-02", income: 9000, spending: 7200, nonReal: 0, contributed: 2000 },
  { month: "2026-03", income: 7300, spending: 7300, nonReal: 2000, contributed: 3000 },
  { month: "2026-04", income: 7400, spending: 7400, nonReal: 3000, contributed: 4000 },
  { month: "2026-05", income: 22000, spending: 6973.78, nonReal: 0, contributed: 6645.68 },
  { month: "2026-06", income: 14000, spending: 16614.1, nonReal: 0, contributed: 8000 },
  { month: "2026-07", income: 15000, spending: 10000, nonReal: 0, contributed: 9000 },
  { month: "2026-08", income: 24831, spending: 6950.9, nonReal: 0, contributed: 20052.12 },
  { month: "2026-09", income: 15000, spending: 8000, nonReal: 1970.53, contributed: 9000 },
  { month: "2026-10", income: 10006, spending: 4515.34, nonReal: 0, contributed: 8000 },
  { month: "2026-11", income: 9500, spending: 3000, nonReal: 0, contributed: 6150.5 },
]

function toCents(value: number) {
  return Math.round(value * 100)
}

function fromCents(value: number) {
  return (value / 100).toFixed(2)
}

function round2(value: number) {
  return (Math.round((value + Number.EPSILON) * 100) / 100).toFixed(2)
}

function ratePct(numerator: number, denominator: number) {
  if (denominator === 0) return "0.00"
  return round2((numerator / denominator) * 100)
}

const EMPTY_PORTFOLIO: PortfolioBrief = {
  total_value_mxn: "0.00",
  net_invested_mxn: "0.00",
  pnl_mxn: "0.00",
  realized_pnl_mxn: "0.00",
  unrealized_pnl_mxn: "0.00",
  fees_usd_total: "0.00",
  fees_mxn_total: "0.00",
  return_pct: null,
  liquid_value_mxn: "0.00",
  volatile_value_mxn: "0.00",
  liquid_pct: "0.00",
  volatile_pct: "0.00",
  priced_at: null,
  stale_prices: [],
  unpriced_assets: [],
}

const SEEDED_PORTFOLIO: PortfolioBrief = {
  total_value_mxn: "50656.95",
  net_invested_mxn: "53983.91",
  pnl_mxn: "-3326.96",
  realized_pnl_mxn: "-1144.67",
  unrealized_pnl_mxn: "-2182.29",
  fees_usd_total: "12.50",
  fees_mxn_total: "229.25",
  return_pct: "-6.16",
  liquid_value_mxn: "26100.67",
  volatile_value_mxn: "24556.28",
  liquid_pct: "51.52",
  volatile_pct: "48.48",
  priced_at: "2026-11-30",
  stale_prices: [],
  unpriced_assets: [],
}

type SeededMonth = {
  summary: MonthlySummary
  incomeCents: number
  spendingCents: number
  nonRealCents: number
  contributedCents: number
  surplusCents: number
  netCents: number
}

function buildMonths(empty = false): SeededMonth[] {
  let cumulative = HISTORY_START_CUMULATIVE_CENTS
  return MONTH_SEEDS.map((seed) => {
    const income = empty ? 0 : toCents(seed.income)
    const spending = empty ? 0 : toCents(seed.spending)
    const nonReal = empty ? 0 : toCents(seed.nonReal)
    const contributed = empty ? 0 : toCents(seed.contributed)
    const surplus = income - spending
    const net = surplus - nonReal
    cumulative += net
    const summary: MonthlySummary = {
      month: seed.month,
      has_data: !empty,
      income: fromCents(income),
      real_spending: fromCents(spending),
      surplus: fromCents(surplus),
      savings_rate_pct: ratePct(surplus, income),
      non_real_spending: fromCents(nonReal),
      net_savings: fromCents(net),
      contributed_to_savings: fromCents(contributed),
      cumulative_net_worth: fromCents(cumulative),
      net_worth_basis: "cumulative_net_savings",
      liquid_balance: null,
      portfolio: null,
    }
    return {
      summary,
      incomeCents: income,
      spendingCents: spending,
      nonRealCents: nonReal,
      contributedCents: contributed,
      surplusCents: surplus,
      netCents: net,
    }
  })
}

function summarizeWindow(
  months: SeededMonth[],
  window: number
): WindowSummary {
  const used = Math.min(window, months.length)
  if (used === 0) {
    return {
      window,
      months_used: 0,
      income: "0.00",
      real_spending: "0.00",
      non_real_spending: "0.00",
      surplus: "0.00",
      contributed_to_savings: "0.00",
      net_savings: "0.00",
      average_surplus: "0.00",
      average_spending: "0.00",
      average_income: "0.00",
      savings_rate_pct: "0.00",
      contribution_rate_pct: "0.00",
      positive_months: 0,
      positive_months_pct: "0.00",
      best_month: null,
      worst_month: null,
    }
  }

  const slice = months.slice(months.length - used)
  const totals = slice.reduce(
    (accumulator, month) => ({
      income: accumulator.income + month.incomeCents,
      spending: accumulator.spending + month.spendingCents,
      nonReal: accumulator.nonReal + month.nonRealCents,
      contributed: accumulator.contributed + month.contributedCents,
      net: accumulator.net + month.netCents,
      positive:
        accumulator.positive + (month.surplusCents > 0 ? 1 : 0),
    }),
    { income: 0, spending: 0, nonReal: 0, contributed: 0, net: 0, positive: 0 }
  )
  const surplus = totals.income - totals.spending
  const best = slice.reduce((current, month) =>
    month.surplusCents > current.surplusCents ? month : current
  )
  const worst = slice.reduce((current, month) =>
    month.surplusCents < current.surplusCents ? month : current
  )

  return {
    window,
    months_used: used,
    income: fromCents(totals.income),
    real_spending: fromCents(totals.spending),
    non_real_spending: fromCents(totals.nonReal),
    surplus: fromCents(surplus),
    contributed_to_savings: fromCents(totals.contributed),
    net_savings: fromCents(totals.net),
    average_surplus: round2(surplus / 100 / used),
    average_spending: round2(totals.spending / 100 / used),
    average_income: round2(totals.income / 100 / used),
    savings_rate_pct: ratePct(surplus, totals.income),
    contribution_rate_pct: ratePct(totals.contributed, totals.income),
    positive_months: totals.positive,
    positive_months_pct: round2((totals.positive / used) * 100),
    best_month: {
      month: best.summary.month,
      surplus: best.summary.surplus,
    },
    worst_month: {
      month: worst.summary.month,
      surplus: worst.summary.surplus,
    },
  }
}

export function seededSavingsResponse(empty = false): SavingsResponse {
  const seeds = buildMonths(empty)
  const months = seeds.map((month) => month.summary)
  const history = empty ? [] : seeds
  const last6 = summarizeWindow(history, 6)
  const last12 = summarizeWindow(history, 12)
  return {
    from: FIRST_MONTH,
    to: LAST_MONTH,
    months,
    summary: {
      last_6_months: last6,
      last_12_months: last12,
      positive_months: last12.positive_months,
      positive_months_pct: last12.positive_months_pct,
      best_month: last12.best_month,
      worst_month: last12.worst_month,
    },
  }
}

type KpiSeed = {
  id: string
  value: string
  unit: Kpi["unit"]
  formulaKey: string
  period?: { from: string; to: string } | null
}

const PERIOD_12 = { from: FIRST_MONTH, to: LAST_MONTH }
const PERIOD_6 = { from: "2026-06", to: LAST_MONTH }

const KPI_SEEDS: KpiSeed[] = [
  { id: "period_income", value: "154705.00", unit: "money_mxn", formulaKey: "F0", period: PERIOD_12 },
  { id: "period_real_spending", value: "92954.12", unit: "money_mxn", formulaKey: "F1", period: PERIOD_12 },
  { id: "period_surplus", value: "61750.88", unit: "money_mxn", formulaKey: "F2", period: PERIOD_12 },
  { id: "period_savings_rate", value: "39.92", unit: "percent", formulaKey: "F3", period: PERIOD_12 },
  { id: "period_non_real_spending", value: "6970.53", unit: "money_mxn", formulaKey: "F4", period: PERIOD_12 },
  { id: "period_net_savings", value: "54780.35", unit: "money_mxn", formulaKey: "F5", period: PERIOD_12 },
  { id: "cumulative_net_worth", value: "58042.09", unit: "money_mxn", formulaKey: "F6", period: PERIOD_12 },
  { id: "period_contributed_to_savings", value: "79848.30", unit: "money_mxn", formulaKey: "F7", period: PERIOD_12 },
  { id: "period_contribution_rate", value: "51.61", unit: "percent", formulaKey: "F11", period: PERIOD_12 },
  { id: "period_fees_paid", value: "229.25", unit: "money_mxn", formulaKey: "F26", period: PERIOD_12 },
  { id: "average_surplus", value: "6542.78", unit: "money_mxn", formulaKey: "F8", period: PERIOD_6 },
  { id: "average_spending", value: "8180.06", unit: "money_mxn", formulaKey: "F9", period: PERIOD_6 },
  { id: "average_income", value: "14722.83", unit: "money_mxn", formulaKey: "F9", period: PERIOD_6 },
  { id: "window_savings_rate", value: "44.44", unit: "percent", formulaKey: "F10", period: PERIOD_6 },
  { id: "average_surplus", value: "5145.91", unit: "money_mxn", formulaKey: "F8", period: PERIOD_12 },
  { id: "average_spending", value: "7746.18", unit: "money_mxn", formulaKey: "F9", period: PERIOD_12 },
  { id: "average_income", value: "12892.08", unit: "money_mxn", formulaKey: "F9", period: PERIOD_12 },
  { id: "window_savings_rate", value: "39.92", unit: "percent", formulaKey: "F10", period: PERIOD_12 },
  { id: "positive_months", value: "8", unit: "count", formulaKey: "F12", period: PERIOD_12 },
  { id: "positive_months_pct", value: "66.67", unit: "percent", formulaKey: "F12", period: PERIOD_12 },
  { id: "best_month", value: "17880.10", unit: "money_mxn", formulaKey: "F13", period: { from: "2026-08", to: "2026-08" } },
  { id: "worst_month", value: "-2614.10", unit: "money_mxn", formulaKey: "F13", period: { from: "2026-06", to: "2026-06" } },
  { id: "spending_by_category_necesario", value: "30342.92", unit: "money_mxn", formulaKey: "F17", period: PERIOD_12 },
  { id: "spending_by_category_opcional", value: "30000.00", unit: "money_mxn", formulaKey: "F17", period: PERIOD_12 },
  { id: "spending_by_category_cultura", value: "12611.20", unit: "money_mxn", formulaKey: "F17", period: PERIOD_12 },
  { id: "spending_by_category_extraordinario", value: "20000.00", unit: "money_mxn", formulaKey: "F17", period: PERIOD_12 },
  { id: "money_into_crypto", value: "4090.65", unit: "money_mxn", formulaKey: "F18", period: PERIOD_12 },
  { id: "portfolio_liquid_pct", value: "51.52", unit: "percent", formulaKey: "F19", period: null },
  { id: "portfolio_volatile_pct", value: "48.48", unit: "percent", formulaKey: "F19", period: null },
  { id: "total_income_all_time", value: "177565.00", unit: "money_mxn", formulaKey: "F14", period: null },
  { id: "salary_income_all_time", value: "147780.00", unit: "money_mxn", formulaKey: "F14", period: null },
  { id: "total_saved_all_time", value: "58042.09", unit: "money_mxn", formulaKey: "F15", period: null },
  { id: "savings_rate_all_time", value: "39.27", unit: "percent", formulaKey: "F16", period: null },
  { id: "savings_rate_all_time_all_income", value: "32.69", unit: "percent", formulaKey: "F16", period: null },
  { id: "spending_by_category_opcional_all_time", value: "43033.25", unit: "money_mxn", formulaKey: "F17", period: null },
  { id: "spending_by_category_extraordinario_all_time", value: "28656.37", unit: "money_mxn", formulaKey: "F17", period: null },
  { id: "spending_by_category_cultura_all_time", value: "90268.86", unit: "money_mxn", formulaKey: "F17", period: null },
  { id: "spending_by_category_necesario_all_time", value: "36342.92", unit: "money_mxn", formulaKey: "F17", period: null },
  { id: "fees_paid_lifetime", value: "229.25", unit: "money_mxn", formulaKey: "F26", period: null },
]

const WINDOW_IDS = new Set([
  "average_surplus",
  "average_spending",
  "average_income",
  "window_savings_rate",
  "positive_months",
  "positive_months_pct",
  "best_month",
  "worst_month",
])

const LIFETIME_IDS = new Set([
  "total_income_all_time",
  "salary_income_all_time",
  "total_saved_all_time",
  "savings_rate_all_time",
  "savings_rate_all_time_all_income",
])

export function seededKpis(options: {
  empty?: boolean
  insufficientHistory?: boolean
} = {}): KpiList {
  const kpis: Kpi[] = KPI_SEEDS.map((seed) => {
    const unavailable =
      (options.empty && (WINDOW_IDS.has(seed.id) || LIFETIME_IDS.has(seed.id))) ||
      (options.insufficientHistory && WINDOW_IDS.has(seed.id))
    return {
      id: seed.id,
      value: unavailable ? null : seed.value,
      unit: seed.unit,
      available: !unavailable,
      reason: unavailable ? "insufficient_history" : null,
      formula_key: seed.formulaKey,
      period: seed.period ?? null,
    }
  })

  kpis.push({
    id: "emergency_coverage_months",
    value: null,
    unit: "months",
    available: false,
    reason: "not_modeled",
    formula_key: "F20",
    period: null,
  })

  return kpis
}

export const DEFAULT_FORECAST_PARAMS: ForecastParamsResponse = {
  planned_monthly_savings: "7500.00",
  conservative_haircut: "0.10",
  annual_change_volatiles: "0.00",
  annual_yield_stables: "0.00",
  is_default: true,
  updated_at: null,
}

const BASE_NET_WORTH = 58034.09
const VOLATILE_VALUE = 24556.27307
const STABLE_VALUE = 33477.81693
const HISTORICAL_MONTHLY = 6542.776667
const CONSERVATIVE_MONTHLY = 5145.906667

function buildScenario(
  scenario: ScenarioProjection["scenario"],
  monthly: number,
  available: boolean,
  monthsUsed: number,
  asOf: string,
  months: number,
  growthPerYear: number
): ScenarioProjection {
  const points = Array.from({ length: months }, (_, index) => {
    const step = index + 1
    const cumulative = monthly * step
    const growth = (growthPerYear * step) / 12
    return {
      month: addMonths(asOf, step),
      index: step,
      cumulative_savings: round2(cumulative),
      net_worth: round2(BASE_NET_WORTH + cumulative + growth),
    }
  })

  const summary = (step: number) => {
    const cumulative = monthly * step
    const growth = (growthPerYear * step) / 12
    return {
      months: step,
      cumulative_savings: round2(cumulative),
      net_worth: round2(BASE_NET_WORTH + cumulative + growth),
    }
  }

  return {
    scenario,
    monthly_savings: round2(monthly),
    available,
    months_used: monthsUsed,
    points,
    summary_6m: summary(6),
    summary_12m: summary(12),
  }
}

export function seededForecast(
  params: ForecastParamsResponse = DEFAULT_FORECAST_PARAMS,
  options: { empty?: boolean; insufficientHistory?: boolean } = {}
): ForecastResponse {
  const planned = Number(params.planned_monthly_savings)
  const haircut = Number(params.conservative_haircut)
  const change = Number(params.annual_change_volatiles)
  const yieldStables = Number(params.annual_yield_stables)
  const growthPerYear = VOLATILE_VALUE * change + STABLE_VALUE * yieldStables
  const insufficient = Boolean(options.empty || options.insufficientHistory)
  const asOf = LAST_MONTH

  const scenarios = [
    buildScenario("plan", planned, true, 0, asOf, 12, growthPerYear),
    buildScenario(
      "historical",
      insufficient ? 0 : HISTORICAL_MONTHLY,
      !insufficient,
      insufficient ? 2 : 6,
      asOf,
      12,
      growthPerYear
    ),
    buildScenario(
      "conservative",
      insufficient ? 0 : CONSERVATIVE_MONTHLY * (1 - haircut),
      !insufficient,
      insufficient ? 2 : 12,
      asOf,
      12,
      growthPerYear
    ),
  ]

  return {
    as_of: asOf,
    start_month: addMonths(asOf, 1),
    months: 12,
    params,
    insufficient_history: insufficient,
    cumulative_net_worth_base: round2(BASE_NET_WORTH),
    volatile_value: round2(VOLATILE_VALUE),
    stable_value: round2(STABLE_VALUE),
    stable_negative: false,
    scenarios,
  }
}

export type DashboardMockStore = {
  dashboard: MonthlySummary
  savings: SavingsResponse
  kpis: KpiList
  forecast: ForecastResponse
  forecastParams: ForecastParamsResponse
}

export type DashboardMockOptions = {
  empty?: boolean
  insufficientHistory?: boolean
  unauthorized?: boolean
  forbidden?: boolean
}

export function createDashboardMockStore(
  options: DashboardMockOptions = {}
): DashboardMockStore {
  const savings = seededSavingsResponse(options.empty)
  const lastMonth =
    savings.months.find((month) => month.month === LAST_MONTH) ??
    savings.months[savings.months.length - 1]
  const dashboard: MonthlySummary = {
    ...lastMonth,
    portfolio: options.empty ? EMPTY_PORTFOLIO : SEEDED_PORTFOLIO,
  }
  const forecastParams = { ...DEFAULT_FORECAST_PARAMS }

  return {
    dashboard,
    savings,
    kpis: seededKpis(options),
    forecast: seededForecast(forecastParams, options),
    forecastParams,
  }
}

function problem(status: number, code: string, detail: string) {
  return HttpResponse.json(
    { type: "about:blank", title: code, status, code, detail },
    { status }
  )
}

function emptySummary(month: string): MonthlySummary {
  return {
    month,
    has_data: false,
    income: "0.00",
    real_spending: "0.00",
    surplus: "0.00",
    savings_rate_pct: "0.00",
    non_real_spending: "0.00",
    net_savings: "0.00",
    contributed_to_savings: "0.00",
    cumulative_net_worth: "0.00",
    net_worth_basis: "cumulative_net_savings",
    liquid_balance: null,
    portfolio: null,
  }
}

async function readBody(
  request: Request
): Promise<Record<string, unknown> | null> {
  try {
    const body: unknown = await request.json()
    if (typeof body !== "object" || body === null) return null
    return body as Record<string, unknown>
  } catch {
    return null
  }
}

function toParams(body: ForecastParamsRequest): ForecastParamsResponse {
  return {
    planned_monthly_savings: body.planned_monthly_savings,
    conservative_haircut: body.conservative_haircut,
    annual_change_volatiles: body.annual_change_volatiles,
    annual_yield_stables: body.annual_yield_stables,
    is_default: false,
    updated_at: new Date().toISOString(),
  }
}

export function dashboardHandlers(
  store: DashboardMockStore,
  options: DashboardMockOptions = {}
) {
  const guard = () => {
    if (options.unauthorized) {
      return problem(401, "unauthorized", "authentication required")
    }
    if (options.forbidden) {
      return problem(403, "forbidden", "insufficient permissions")
    }
    return null
  }

  return [
    http.get("*/api/v1/dashboard", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const month = url.searchParams.get("month") ?? store.savings.to
      const summary = store.savings.months.find(
        (item) => item.month === month
      )
      if (options.empty || !summary) {
        return HttpResponse.json({
          ...emptySummary(month),
          portfolio: options.empty ? EMPTY_PORTFOLIO : store.dashboard.portfolio,
        })
      }
      return HttpResponse.json({
        ...summary,
        portfolio: store.dashboard.portfolio,
      })
    }),

    http.get("*/api/v1/insights/savings", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const from = url.searchParams.get("from") ?? store.savings.from
      const to = url.searchParams.get("to") ?? store.savings.to
      const months = store.savings.months.filter(
        (item) => item.month >= from && item.month <= to
      )
      return HttpResponse.json({
        ...store.savings,
        from,
        to,
        months,
      })
    }),

    http.get("*/api/v1/insights/kpis", () => {
      const blocked = guard()
      if (blocked) return blocked
      return HttpResponse.json(store.kpis)
    }),

    http.get("*/api/v1/insights/forecast-params", () => {
      const blocked = guard()
      if (blocked) return blocked
      return HttpResponse.json(store.forecastParams)
    }),

    http.put("*/api/v1/insights/forecast-params", async ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const body = await readBody(request)
      const parsed = forecastParamsRequestSchema.safeParse(body)
      if (!parsed.success) {
        return problem(
          422,
          "invalid_forecast_params",
          "invalid forecast parameters body"
        )
      }
      store.forecastParams = toParams(parsed.data)
      store.forecast = seededForecast(store.forecastParams, {
        insufficientHistory: store.forecast.insufficient_history,
      })
      return HttpResponse.json(store.forecastParams)
    }),

    http.get("*/api/v1/insights/forecast", ({ request }) => {
      const blocked = guard()
      if (blocked) return blocked
      const url = new URL(request.url)
      const rawMonths = Number(url.searchParams.get("months") ?? 12)
      if (!Number.isInteger(rawMonths) || rawMonths < 1 || rawMonths > 12) {
        return problem(
          422,
          "invalid_period",
          "months must be between 1 and 12"
        )
      }
      const asOf = url.searchParams.get("as_of")
      if (asOf && asOf > LAST_MONTH) {
        return problem(422, "invalid_period", "as_of must not be in the future")
      }
      const forecast = store.forecast
      const scenarios = forecast.scenarios.map((scenario) => ({
        ...scenario,
        points: scenario.points.filter((point) => point.index <= rawMonths),
      }))
      return HttpResponse.json({
        ...forecast,
        as_of: asOf ?? forecast.as_of,
        months: rawMonths,
        scenarios,
      })
    }),
  ]
}
