import type { Metadata } from "next"

import { TransactionDetailPage } from "@/features/transactions/ui/transaction-detail-page"

export const metadata: Metadata = {
  title: "Detalle de movimiento",
}

type TransactionDetailRouteProps = {
  params: Promise<{ id: string }>
}

export default async function TransactionDetailRoutePage({
  params,
}: TransactionDetailRouteProps) {
  const { id } = await params

  return <TransactionDetailPage id={id} />
}
