"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { SearchX } from "lucide-react"
import { toast } from "sonner"

import {
  EmptyState,
  ErrorState,
  PageHeader,
} from "@/components/molecules"
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"

import { deleteTransaction, updateTransaction } from "../api/client"
import { toUpdateInput } from "../api/payloads"
import {
  describeTransactionError,
  isTransactionNotFound,
} from "../domain/errors"
import type { TransactionFormValues } from "../domain/schemas"
import { TRANSACTION_COPY } from "./transaction-copy"
import { TransactionDeleteDialog } from "./transaction-delete-dialog"
import { TransactionForm } from "./transaction-form"
import { useCatalogOptions } from "./use-catalog-options"
import { useTransaction } from "./use-transaction"

type TransactionDetailPageProps = {
  id: string
}

function DetailSkeleton() {
  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <Skeleton className="h-4 w-40" />
      <Skeleton className="h-8 w-64" />
      <Skeleton className="h-96 w-full rounded-xl" />
    </div>
  )
}

function TransactionDetailPage({ id }: TransactionDetailPageProps) {
  const router = useRouter()
  const { status, transaction, error, reload, replaceTransaction } =
    useTransaction(id)
  const catalogs = useCatalogOptions()
  const [deleteOpen, setDeleteOpen] = React.useState(false)

  const handleSubmit = async (values: TransactionFormValues) => {
    if (!transaction) return
    const updated = await updateTransaction(
      transaction.id,
      toUpdateInput(transaction, values)
    )
    replaceTransaction(updated)
    toast.success(TRANSACTION_COPY.updated)
  }

  const handleDelete = async () => {
    if (!transaction) return
    await deleteTransaction(transaction.id)
    toast.success(TRANSACTION_COPY.deleted)
    router.push("/transactions")
  }

  const breadcrumb = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink asChild>
            <Link href="/transactions">{TRANSACTION_COPY.listTitle}</Link>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>Detalle</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )

  if (status === "loading") {
    return <DetailSkeleton />
  }

  if (status === "error") {
    if (isTransactionNotFound(error)) {
      return (
        <div className="flex flex-col gap-4 lg:gap-6">
          {breadcrumb}
          <EmptyState
            icon={<SearchX aria-hidden="true" />}
            title={TRANSACTION_COPY.notFoundTitle}
            description={TRANSACTION_COPY.notFoundDescription}
            action={
              <Button asChild>
                <Link href="/transactions">
                  {TRANSACTION_COPY.backToList}
                </Link>
              </Button>
            }
          />
        </div>
      )
    }

    return (
      <div className="flex flex-col gap-4 lg:gap-6">
        {breadcrumb}
        <ErrorState
          title="No pudimos cargar el movimiento"
          description={describeTransactionError(error)}
          onRetry={reload}
        />
      </div>
    )
  }

  if (!transaction) {
    return <DetailSkeleton />
  }

  return (
    <div className="mx-auto flex w-full max-w-2xl flex-col gap-4 lg:gap-6">
      {breadcrumb}
      <PageHeader
        title={TRANSACTION_COPY.detailTitle}
        description={TRANSACTION_COPY.detailDescription}
        actions={
          <Button
            type="button"
            variant="destructive"
            onClick={() => setDeleteOpen(true)}
          >
            {TRANSACTION_COPY.delete}
          </Button>
        }
      />

      <TransactionForm
        mode="edit"
        transaction={transaction}
        categories={catalogs.categories}
        custodians={catalogs.custodians}
        optionsStatus={catalogs.status}
        onRetryOptions={catalogs.reload}
        onSubmit={handleSubmit}
        onCancel={() => router.push("/transactions")}
      />

      <TransactionDeleteDialog
        transaction={transaction}
        open={deleteOpen}
        onOpenChange={setDeleteOpen}
        onDelete={handleDelete}
      />
    </div>
  )
}

export { TransactionDetailPage }
