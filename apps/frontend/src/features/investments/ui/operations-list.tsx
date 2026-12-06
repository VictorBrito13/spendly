"use client"

import Link from "next/link"
import { ArrowRight, ListOrdered } from "lucide-react"

import { AssetSymbol } from "@/components/atoms"
import { EmptyState, ErrorState } from "@/components/molecules"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"

import type {
  AssetOption,
  CustodianOption,
  InvestmentOperation,
} from "../api/types"
import { describeInvestmentError } from "../domain/errors"
import {
  formatDate,
  formatMoney,
  formatQuantity,
} from "../domain/format"
import {
  opTypeLabel,
  sourceLabel,
  type InvestmentOpType,
} from "../domain/investment"

type OperationsListProps = {
  operations: InvestmentOperation[]
  assets: AssetOption[]
  custodians: CustodianOption[]
  status: "loading" | "success" | "error"
  error: unknown
  onRetry: () => void
  newOperationHref: string
}

const TYPE_TONE: Partial<Record<InvestmentOpType, string>> = {
  buy: "bg-money-in/10 text-money-in",
  sell: "bg-money-deficit/10 text-money-deficit",
  transfer: "bg-muted text-muted-foreground",
  bonus: "bg-chart-2/15 text-foreground",
  yield: "bg-chart-3/15 text-foreground",
  adjustment: "bg-warning-subtle text-warning-text",
  conversion_in: "bg-chart-1/15 text-foreground",
  conversion_out: "bg-chart-5/15 text-foreground",
}

function typeTone(type: InvestmentOpType) {
  return TYPE_TONE[type] ?? "bg-secondary text-secondary-foreground"
}

function operationDetail(
  operation: InvestmentOperation,
  assets: AssetOption[],
  custodians: CustodianOption[]
) {
  const custodian = custodians.find(
    (item) => item.id === operation.custodian_id
  )
  const destination = custodians.find(
    (item) => item.id === operation.custodian_to_id
  )
  const parts: string[] = []

  if (operation.type === "transfer") {
    parts.push(
      `${custodian?.name ?? "Sin asignar"} → ${destination?.name ?? "Sin asignar"}`
    )
  } else if (custodian) {
    parts.push(custodian.name)
  } else {
    parts.push("Sin asignar")
  }

  if (operation.fiat_amount) {
    parts.push(formatMoney(operation.fiat_amount, "MXN"))
  }
  if (Number(operation.fee_usd) > 0) {
    parts.push(`Comisión ${formatMoney(operation.fee_usd, "USD")}`)
  }
  parts.push(formatDate(operation.date))

  return parts.join(" · ")
}

function OperationsList({
  operations,
  assets,
  custodians,
  status,
  error,
  onRetry,
  newOperationHref,
}: OperationsListProps) {
  if (status === "loading") {
    return (
      <Card className="flex flex-col gap-3 p-4">
        {[0, 1, 2, 3].map((row) => (
          <Skeleton key={row} className="h-12 w-full" />
        ))}
      </Card>
    )
  }

  if (status === "error") {
    return (
      <ErrorState
        title="No pudimos cargar las operaciones"
        description={describeInvestmentError(error)}
        onRetry={onRetry}
      />
    )
  }

  if (operations.length === 0) {
    return (
      <EmptyState
        icon={<ListOrdered aria-hidden="true" className="size-5" />}
        title="Aún no hay operaciones"
        description="Cuando registres compras, ventas o transferencias aparecerán aquí."
        action={
          <Button asChild>
            <Link href={newOperationHref}>Nueva operación</Link>
          </Button>
        }
      />
    )
  }

  return (
    <Card className="divide-y divide-border py-0">
      {operations.map((operation) => {
        const asset = assets.find((item) => item.id === operation.asset_id)
        const detail = operationDetail(operation, assets, custodians)

        return (
          <Link
            key={operation.id}
            href={`/investments/${operation.id}`}
            className="flex flex-wrap items-center justify-between gap-3 px-4 py-3 transition-colors hover:bg-muted/50 focus-visible:bg-muted/50 focus-visible:outline-none"
          >
            <div className="flex min-w-0 flex-col gap-1">
              <div className="flex flex-wrap items-center gap-2">
                <Badge
                  variant="secondary"
                  className={typeTone(operation.type)}
                >
                  {opTypeLabel(operation.type)}
                </Badge>
                <AssetSymbol>{asset?.symbol ?? "Activo"}</AssetSymbol>
                <span className="text-sm font-medium tabular-nums text-foreground">
                  {formatQuantity(operation.quantity)}
                </span>
                {operation.source !== "manual" ? (
                  <Badge variant="outline">
                    {sourceLabel(operation.source)}
                  </Badge>
                ) : null}
              </div>
              <span className="truncate text-xs text-muted-foreground">
                {detail}
              </span>
              {operation.note ? (
                <span className="truncate text-xs text-muted-foreground">
                  {operation.note}
                </span>
              ) : null}
            </div>
            <ArrowRight
              aria-hidden="true"
              className="size-4 shrink-0 text-muted-foreground"
            />
          </Link>
        )
      })}
    </Card>
  )
}

export { OperationsList }
