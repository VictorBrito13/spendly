"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { toast } from "sonner"

import { PageHeader } from "@/components/molecules"

import { createTransaction } from "../api/client"
import { toCreateInput } from "../api/payloads"
import type { TransactionFormValues } from "../domain/schemas"
import type { TransactionType } from "../domain/types"
import { TRANSACTION_COPY } from "./transaction-copy"
import {
  TransactionForm,
  type TransactionFormSubmitOptions,
} from "./transaction-form"
import { useCatalogOptions } from "./use-catalog-options"

type TransactionNewPageProps = {
  initialType?: TransactionType
}

function TransactionNewPage({ initialType }: TransactionNewPageProps) {
  const router = useRouter()
  const catalogs = useCatalogOptions()

  const handleSubmit = async (
    values: TransactionFormValues,
    options: TransactionFormSubmitOptions
  ) => {
    await createTransaction(toCreateInput(values))
    toast.success(TRANSACTION_COPY.saved)
    if (!options.saveAndAdd) {
      router.push("/transactions")
    }
  }

  return (
    <div className="mx-auto flex w-full max-w-2xl flex-col gap-4 lg:gap-6">
      <PageHeader
        title={TRANSACTION_COPY.newTitle}
        description={TRANSACTION_COPY.newDescription}
      />
      <TransactionForm
        mode="create"
        initialType={initialType}
        categories={catalogs.categories}
        custodians={catalogs.custodians}
        optionsStatus={catalogs.status}
        onRetryOptions={catalogs.reload}
        onSubmit={handleSubmit}
        onCancel={() => router.push("/transactions")}
      />
    </div>
  )
}

export { TransactionNewPage }
