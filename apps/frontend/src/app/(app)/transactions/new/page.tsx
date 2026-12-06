import type { Metadata } from "next"

import { isTransactionType } from "@/features/transactions/domain/types"
import { TransactionNewPage } from "@/features/transactions/ui/transaction-new-page"

export const metadata: Metadata = {
  title: "Nuevo movimiento",
}

type NewTransactionPageProps = {
  searchParams: Promise<Record<string, string | string[] | undefined>>
}

export default async function NewTransactionRoutePage({
  searchParams,
}: NewTransactionPageProps) {
  const params = await searchParams
  const rawType = Array.isArray(params.type) ? params.type[0] : params.type
  const initialType =
    rawType && isTransactionType(rawType) ? rawType : undefined

  return <TransactionNewPage initialType={initialType} />
}
