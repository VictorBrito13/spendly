"use client"

import Link from "next/link"
import { Coins } from "lucide-react"

import { AssetSymbol } from "@/components/atoms"
import { EmptyState, ErrorState } from "@/components/molecules"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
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

import type {
  CustodianPortfolioResponse,
  PortfolioResponse,
} from "../api/types"
import { describeInvestmentError } from "../domain/errors"
import {
  decimalValue,
  formatMoney,
  formatPercent,
  formatQuantity,
} from "../domain/format"
import {
  assetClassLabel,
  assetKindLabel,
  type PortfolioCurrency,
} from "../domain/investment"

type HoldingsView = "asset" | "custodian"

type HoldingsTableProps = {
  view: HoldingsView
  portfolio: PortfolioResponse
  custodianPortfolio: CustodianPortfolioResponse | null
  custodianStatus: "loading" | "success" | "error"
  custodianError: unknown
  onRetryCustodians: () => void
  newOperationHref: string
}

function PnlCell({ value }: { value: string }) {
  const amount = decimalValue(value)
  return (
    <span
      className={
        amount >= 0
          ? "font-medium tabular-nums text-money-in"
          : "font-medium tabular-nums text-money-deficit"
      }
    >
      {formatMoney(value, "MXN")}
    </span>
  )
}

function EmptyHoldings({ href }: { href: string }) {
  return (
    <EmptyState
      icon={<Coins aria-hidden="true" className="size-5" />}
      title="Aún no registras inversiones"
      description="Registra tu primera operación para empezar a ver posiciones y rendimiento."
      action={
        <Button asChild>
          <Link href={href}>Nueva operación</Link>
        </Button>
      }
    />
  )
}

function AssetTable({ portfolio }: { portfolio: PortfolioResponse }) {
  if (portfolio.by_asset.length === 0) return null

  return (
    <Card className="overflow-hidden py-0">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Activo</TableHead>
            <TableHead className="text-right">Cantidad</TableHead>
            <TableHead className="text-right">Valor MXN</TableHead>
            <TableHead className="text-right">Valor USD</TableHead>
            <TableHead className="text-right">PNL MXN</TableHead>
            <TableHead className="text-right">%</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {portfolio.by_asset.map((asset) => (
            <TableRow key={asset.asset_id}>
              <TableCell>
                <div className="flex flex-wrap items-center gap-2">
                  <AssetSymbol>{asset.symbol}</AssetSymbol>
                  <span className="text-xs text-muted-foreground">
                    {asset.kind
                      ? assetKindLabel(asset.kind)
                      : assetClassLabel(asset.class)}
                  </span>
                  {asset.unpriced ? (
                    <Badge variant="secondary">Sin precio</Badge>
                  ) : null}
                  {asset.liquid ? (
                    <Badge variant="outline">Líquido</Badge>
                  ) : null}
                </div>
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {formatQuantity(asset.quantity)}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {asset.unpriced ? "—" : formatMoney(asset.value_mxn, "MXN")}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {asset.unpriced
                  ? "—"
                  : formatMoney(asset.value_usd, "USD")}
              </TableCell>
              <TableCell className="text-right">
                {asset.unpriced ? (
                  "—"
                ) : (
                  <PnlCell value={asset.pnl_mxn} />
                )}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {formatPercent(asset.share_pct)}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

function CustodianTable({
  custodianPortfolio,
}: {
  custodianPortfolio: CustodianPortfolioResponse
}) {
  return (
    <Card className="overflow-hidden py-0">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Custodio</TableHead>
            <TableHead className="text-right">Valor MXN</TableHead>
            <TableHead className="text-right">Valor USD</TableHead>
            <TableHead className="text-right">%</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {custodianPortfolio.custodians.map((custodian, index) => {
            const unassigned = custodian.custodian_id === null
            return (
              <TableRow key={custodian.custodian_id ?? `unassigned-${index}`}>
                <TableCell>
                  {unassigned ? (
                    <Badge
                      variant="secondary"
                      className="bg-warning-subtle text-warning-text"
                    >
                      Sin asignar
                    </Badge>
                  ) : (
                    <span className="font-medium text-foreground">
                      {custodian.custodian_name ?? "Custodio"}
                    </span>
                  )}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(custodian.value_mxn, "MXN")}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(custodian.value_usd, "USD")}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatPercent(custodian.share_pct)}
                </TableCell>
              </TableRow>
            )
          })}
        </TableBody>
      </Table>
    </Card>
  )
}

function HoldingsTable({
  view,
  portfolio,
  custodianPortfolio,
  custodianStatus,
  custodianError,
  onRetryCustodians,
  newOperationHref,
}: HoldingsTableProps) {
  if (view === "asset") {
    if (portfolio.by_asset.length === 0) {
      return <EmptyHoldings href={newOperationHref} />
    }
    return <AssetTable portfolio={portfolio} />
  }

  if (custodianStatus === "loading") {
    return (
      <Card className="flex flex-col gap-3 p-4">
        {[0, 1, 2].map((row) => (
          <Skeleton key={row} className="h-10 w-full" />
        ))}
      </Card>
    )
  }

  if (custodianStatus === "error") {
    return (
      <ErrorState
        title="No pudimos cargar los custodios"
        description={describeInvestmentError(custodianError)}
        onRetry={onRetryCustodians}
      />
    )
  }

  if (!custodianPortfolio || custodianPortfolio.custodians.length === 0) {
    return <EmptyHoldings href={newOperationHref} />
  }

  return <CustodianTable custodianPortfolio={custodianPortfolio} />
}

export { HoldingsTable }
export type { HoldingsView, PortfolioCurrency }
