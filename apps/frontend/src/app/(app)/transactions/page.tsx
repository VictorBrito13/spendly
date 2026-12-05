import type { Metadata } from "next"

import { parseTransactionListSearchParams } from "@/features/transactions/domain/filters"
import { TransactionListPage } from "@/features/transactions/ui/transaction-list-page"

export const metadata: Metadata = {
  title: "Movimientos",
}

type TransactionsPageProps = {
  searchParams: Promise<Record<string, string | string[] | undefined>>
}

export default async function TransactionsRoutePage({
  searchParams,
}: TransactionsPageProps) {
  const params = await searchParams
  const { filters, page, limit } =
    parseTransactionListSearchParams(params)

  return (
    <TransactionListPage
      initialFilters={filters}
      initialPage={page}
      initialLimit={limit}
    />
  )
}
