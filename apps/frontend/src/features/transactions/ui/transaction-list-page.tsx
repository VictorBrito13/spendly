"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { Plus, SearchX, Wallet } from "lucide-react"

import { EmptyState, ErrorState, PageHeader } from "@/components/molecules"
import { Alert, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"

import { describeTransactionError } from "../domain/errors"
import {
  transactionListHref,
} from "../domain/filters"
import {
  DEFAULT_PAGE_LIMIT,
  hasActiveFilters,
  type TransactionFilters,
} from "../domain/types"
import { TRANSACTION_COPY } from "./transaction-copy"
import { TransactionFilterBar } from "./transaction-filter-bar"
import {
  TransactionList,
  TransactionListSkeleton,
} from "./transaction-list"
import { useCatalogOptions } from "./use-catalog-options"
import { useTransactions } from "./use-transactions"

type TransactionListPageProps = {
  initialFilters?: TransactionFilters
  initialPage?: number
  initialLimit?: number
}

function cleanFilters(filters: TransactionFilters): TransactionFilters {
  return {
    from: filters.from || undefined,
    to: filters.to || undefined,
    categoryId: filters.categoryId || undefined,
    source: filters.source || undefined,
    q: filters.q?.trim() || undefined,
    type: filters.type || undefined,
  }
}

function PaginationBar({
  page,
  pageCount,
  total,
  onPageChange,
}: {
  page: number
  pageCount: number
  total: number
  onPageChange: (page: number) => void
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-2">
      <p className="text-sm text-muted-foreground">
        {total}{" "}
        {total === 1
          ? TRANSACTION_COPY.totalOne
          : TRANSACTION_COPY.totalMany}{" "}
        · {TRANSACTION_COPY.page} {page} {TRANSACTION_COPY.of} {pageCount}
      </p>
      <div className="flex items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={page <= 1}
          onClick={() => onPageChange(page - 1)}
        >
          {TRANSACTION_COPY.previous}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={page >= pageCount}
          onClick={() => onPageChange(page + 1)}
        >
          {TRANSACTION_COPY.next}
        </Button>
      </div>
    </div>
  )
}

function TransactionListPage({
  initialFilters = {},
  initialPage = 1,
  initialLimit = DEFAULT_PAGE_LIMIT,
}: TransactionListPageProps) {
  const router = useRouter()
  const [draft, setDraft] = React.useState<TransactionFilters>(initialFilters)
  const [filters, setFilters] =
    React.useState<TransactionFilters>(initialFilters)
  const [page, setPage] = React.useState(initialPage)

  const { status, items, total, error, reload } = useTransactions(
    filters,
    page,
    initialLimit
  )
  const catalogs = useCatalogOptions()

  const pageCount = Math.max(1, Math.ceil(total / initialLimit))
  const pendingCount = items.filter(
    (transaction) => transaction.status === "pending"
  ).length

  const applyFilters = () => {
    const next = cleanFilters(draft)
    setDraft(next)
    setFilters(next)
    setPage(1)
    router.replace(transactionListHref(next, 1, initialLimit))
  }

  const clearFilters = () => {
    setDraft({})
    setFilters({})
    setPage(1)
    router.replace(transactionListHref({}, 1, initialLimit))
  }

  const goToPage = (nextPage: number) => {
    setPage(nextPage)
    router.replace(transactionListHref(filters, nextPage, initialLimit))
  }

  const content = (() => {
    if (status === "loading") {
      return <TransactionListSkeleton />
    }

    if (status === "error") {
      return (
        <ErrorState
          title="No pudimos cargar los movimientos"
          description={describeTransactionError(error)}
          onRetry={reload}
        />
      )
    }

    if (items.length === 0) {
      if (hasActiveFilters(filters)) {
        return (
          <EmptyState
            icon={<SearchX aria-hidden="true" />}
            title={TRANSACTION_COPY.noResultsTitle}
            description={TRANSACTION_COPY.noResultsDescription}
            action={
              <Button type="button" variant="outline" onClick={clearFilters}>
                {TRANSACTION_COPY.clearFilters}
              </Button>
            }
          />
        )
      }

      return (
        <EmptyState
          icon={<Wallet aria-hidden="true" />}
          title={TRANSACTION_COPY.emptyTitle}
          description={TRANSACTION_COPY.emptyDescription}
          action={
            <Button asChild>
              <Link href="/transactions/new">
                <Plus aria-hidden="true" />
                {TRANSACTION_COPY.emptyRegister}
              </Link>
            </Button>
          }
        />
      )
    }

    return (
      <TransactionList
        items={items}
        categories={catalogs.categories}
        custodians={catalogs.custodians}
      />
    )
  })()

  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <PageHeader
        title={TRANSACTION_COPY.listTitle}
        description={TRANSACTION_COPY.listDescription}
        actions={
          <Button asChild>
            <Link href="/transactions/new">
              <Plus aria-hidden="true" />
              {TRANSACTION_COPY.createAction}
            </Link>
          </Button>
        }
      />

      <TransactionFilterBar
        value={draft}
        categories={catalogs.categories}
        onChange={setDraft}
        onSubmit={applyFilters}
        onClear={clearFilters}
      />

      {pendingCount > 0 ? (
        <Alert>
          <AlertTitle>
            {pendingCount === 1
              ? "Hay 1 movimiento por categorizar"
              : `Hay ${pendingCount} movimientos por categorizar`}
          </AlertTitle>
        </Alert>
      ) : null}

      {status === "success" && total > 0 ? (
        <PaginationBar
          page={page}
          pageCount={pageCount}
          total={total}
          onPageChange={goToPage}
        />
      ) : null}

      {content}

      {status === "success" && total > 0 ? (
        <PaginationBar
          page={page}
          pageCount={pageCount}
          total={total}
          onPageChange={goToPage}
        />
      ) : null}
    </div>
  )
}

export { TransactionListPage }
