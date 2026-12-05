import type { Metadata } from "next"
import { connection } from "next/server"

import { PanelPage } from "@/features/dashboards/ui/panel-page"
import { currentMonth, parseMonth } from "@/features/dashboards/domain/month"

export const metadata: Metadata = {
  title: "Panel",
}

type PanelRoutePageProps = {
  searchParams: Promise<Record<string, string | string[] | undefined>>
}

export default async function PanelRoutePage({
  searchParams,
}: PanelRoutePageProps) {
  await connection()
  const params = await searchParams
  const rawMonth = Array.isArray(params.month) ? params.month[0] : params.month
  const month = parseMonth(rawMonth) ?? currentMonth()

  return <PanelPage initialMonth={month} />
}
