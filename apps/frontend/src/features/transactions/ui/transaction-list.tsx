"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"

import {
  CategoryBadge,
  MoneyText,
  SourceBadge,
  StatusBadge,
} from "@/components/atoms"
import { TransactionRow } from "@/components/molecules"
import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useIsMobile } from "@/hooks/use-mobile"
import { cn } from "@/lib/utils"

import type {
  CatalogOption,
  CustodianOption,
  TransactionDto,
} from "../api/types"
import {
  amountToNumber,
  formatDate,
} from "../domain/format"
import {
  TRANSACTION_SOURCE_LABELS,
  TRANSACTION_TYPE_LABELS,
  transactionDisplayNote,
} from "../domain/types"

type TransactionListProps = {
  items: TransactionDto[]
  categories: CatalogOption[]
  custodians: CustodianOption[]
}

function amountKind(transaction: TransactionDto) {
  if (transaction.type === "income") return "in" as const
  if (transaction.type === "transfer") return "transfer" as const
  return "out" as const
}

function TransactionAmount({ transaction }: { transaction: TransactionDto }) {
  return (
    <MoneyText
      value={amountToNumber(transaction.amount)}
      kind={amountKind(transaction)}
      currency={transaction.currency}
    />
  )
}

function TransactionBadges({ transaction }: { transaction: TransactionDto }) {
  return (
    <>
      {transaction.type === "transfer" ? (
        <Badge variant="secondary">
          {TRANSACTION_TYPE_LABELS.transfer}
        </Badge>
      ) : null}
      {transaction.status === "pending" ? (
        <StatusBadge tone="warning">Pendiente</StatusBadge>
      ) : null}
    </>
  )
}

function TransferDetail({
  transaction,
  custodians,
}: {
  transaction: TransactionDto
  custodians: CustodianOption[]
}) {
  if (transaction.type !== "transfer") return null
  const from = custodians.find(
    (custodian) => custodian.id === transaction.custodian_id
  )
  const to = custodians.find(
    (custodian) => custodian.id === transaction.custodian_to_id
  )
  if (!from && !to) return null
  return (
    <span>
      {from?.name ?? "Origen"} → {to?.name ?? "Destino"}
    </span>
  )
}

function TransactionList({
  items,
  categories,
  custodians,
}: TransactionListProps) {
  const isMobile = useIsMobile()
  const router = useRouter()

  const categoryName = (id: string | null) =>
    categories.find((category) => category.id === id)?.name ?? null

  if (isMobile) {
    return (
      <div className="flex flex-col gap-3">
        {items.map((transaction) => (
          <Card key={transaction.id} className="p-0">
            <Link
              href={`/transactions/${transaction.id}`}
              className="block px-4"
            >
              <TransactionRow
                note={transactionDisplayNote(transaction)}
                detail={
                  <span className="flex flex-wrap items-center gap-2">
                    <span>{formatDate(transaction.date)}</span>
                    <TransferDetail
                      transaction={transaction}
                      custodians={custodians}
                    />
                  </span>
                }
                badges={
                  <TransactionBadges transaction={transaction} />
                }
                amount={<TransactionAmount transaction={transaction} />}
                className={
                  transaction.type === "transfer" ? "bg-muted/20" : undefined
                }
              />
            </Link>
          </Card>
        ))}
      </div>
    )
  }

  return (
    <Card className="overflow-hidden p-0">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-24">Fecha</TableHead>
            <TableHead>Nota</TableHead>
            <TableHead>Categoría</TableHead>
            <TableHead>Fuente</TableHead>
            <TableHead className="text-right">Monto</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {items.map((transaction) => (
            <TableRow
              key={transaction.id}
              tabIndex={0}
              className={cn(
                "cursor-pointer",
                transaction.type === "transfer" && "bg-muted/20"
              )}
              onClick={() => router.push(`/transactions/${transaction.id}`)}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault()
                  router.push(`/transactions/${transaction.id}`)
                }
              }}
            >
              <TableCell className="text-muted-foreground tabular-nums">
                {formatDate(transaction.date)}
              </TableCell>
              <TableCell className="whitespace-normal">
                <div className="flex flex-col gap-1">
                  <Link
                    href={`/transactions/${transaction.id}`}
                    className="font-medium hover:underline"
                    onClick={(event) => event.stopPropagation()}
                  >
                    {transactionDisplayNote(transaction)}
                  </Link>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <TransactionBadges transaction={transaction} />
                    <span className="text-xs text-muted-foreground">
                      <TransferDetail
                        transaction={transaction}
                        custodians={custodians}
                      />
                    </span>
                  </div>
                </div>
              </TableCell>
              <TableCell>
                <CategoryBadge category={categoryName(transaction.category_id)} />
              </TableCell>
              <TableCell>
                <SourceBadge>
                  {TRANSACTION_SOURCE_LABELS[transaction.source]}
                </SourceBadge>
              </TableCell>
              <TableCell className="text-right">
                <TransactionAmount transaction={transaction} />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

function TransactionListSkeleton() {
  return (
    <Card className="flex flex-col gap-3 p-4">
      {Array.from({ length: 8 }).map((_, index) => (
        <div key={index} className="flex items-center gap-4">
          <Skeleton className="h-4 w-16" />
          <Skeleton className="h-4 w-1/3" />
          <Skeleton className="h-4 w-24" />
          <Skeleton className="ml-auto h-4 w-20" />
        </div>
      ))}
    </Card>
  )
}

export { TransactionList, TransactionListSkeleton, TransactionAmount }
