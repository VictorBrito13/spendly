import { request } from "@/lib/api-client"

import {
  forecastParamsResponseSchema,
  forecastResponseSchema,
  kpiListSchema,
  monthlySummarySchema,
  savingsResponseSchema,
} from "../domain/schemas"
import type {
  ForecastParamsRequest,
  ForecastParamsResponse,
  ForecastQuery,
  ForecastResponse,
  KpiList,
  MonthlySummary,
  PeriodQuery,
  SavingsResponse,
} from "./types"

function toQuery(params: Record<string, string | number | undefined>) {
  const query = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") query.set(key, String(value))
  }
  const suffix = query.toString()
  return suffix ? `?${suffix}` : ""
}

export async function getDashboard(
  month?: string,
  signal?: AbortSignal
): Promise<MonthlySummary> {
  const data = await request<unknown>(
    `/dashboard${toQuery({ month })}`,
    { auth: true, signal }
  )
  return monthlySummarySchema.parse(data)
}

export async function getSavings(
  query: PeriodQuery,
  signal?: AbortSignal
): Promise<SavingsResponse> {
  const data = await request<unknown>(
    `/insights/savings${toQuery(query)}`,
    { auth: true, signal }
  )
  return savingsResponseSchema.parse(data)
}

export async function getKpis(
  query: PeriodQuery,
  signal?: AbortSignal
): Promise<KpiList> {
  const data = await request<unknown>(
    `/insights/kpis${toQuery(query)}`,
    { auth: true, signal }
  )
  return kpiListSchema.parse(data)
}

export async function getForecast(
  query: ForecastQuery,
  signal?: AbortSignal
): Promise<ForecastResponse> {
  const data = await request<unknown>(
    `/insights/forecast${toQuery({
      months: query.months,
      as_of: query.asOf,
    })}`,
    { auth: true, signal }
  )
  return forecastResponseSchema.parse(data)
}

export async function getForecastParams(
  signal?: AbortSignal
): Promise<ForecastParamsResponse> {
  const data = await request<unknown>("/insights/forecast-params", {
    auth: true,
    signal,
  })
  return forecastParamsResponseSchema.parse(data)
}

export async function saveForecastParams(
  input: ForecastParamsRequest,
  signal?: AbortSignal
): Promise<ForecastParamsResponse> {
  const data = await request<unknown>("/insights/forecast-params", {
    method: "PUT",
    auth: true,
    body: input,
    signal,
  })
  return forecastParamsResponseSchema.parse(data)
}
