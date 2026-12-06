import type { Metadata } from "next"

import { InvestmentDetailPage } from "@/features/investments/ui/investment-detail-page"

export const metadata: Metadata = {
  title: "Detalle de operación",
}

type InvestmentDetailRouteProps = {
  params: Promise<{ id: string }>
}

export default async function InvestmentDetailRoutePage({
  params,
}: InvestmentDetailRouteProps) {
  const { id } = await params
  return <InvestmentDetailPage id={id} />
}
