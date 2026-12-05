import type { Metadata } from "next"
import { connection } from "next/server"

import { lastCompleteMonth } from "@/features/dashboards/domain/month"
import {
  InsightsPage,
  type InsightsRange,
  type InsightsTab,
} from "@/features/dashboards/ui/insights-page"

export const metadata: Metadata = {
  title: "Análisis",
}

type InsightsRoutePageProps = {
  searchParams: Promise<Record<string, string | string[] | undefined>>
}

function pick(value: string | string[] | undefined) {
  return Array.isArray(value) ? value[0] : value
}

function parseTab(value: string | undefined): InsightsTab {
  if (value === "kpis" || value === "forecast" || value === "savings") {
    return value
  }
  return "savings"
}

function parseRange(value: string | undefined): InsightsRange {
  return value === "6" ? 6 : 12
}

export default async function InsightsRoutePage({
  searchParams,
}: InsightsRoutePageProps) {
  await connection()
  const params = await searchParams

  return (
    <InsightsPage
      initialTab={parseTab(pick(params.tab))}
      initialRange={parseRange(pick(params.range))}
      asOf={lastCompleteMonth()}
    />
  )
}
