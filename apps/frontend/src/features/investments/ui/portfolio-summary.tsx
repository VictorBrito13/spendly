"use client"

import { Info, TrendingDown, TrendingUp } from "lucide-react"

import { AllocationBar } from "@/components/molecules"
import { StatCard } from "@/components/molecules"
import { Alert, AlertDescription } from "@/components/ui/alert"
import { Card } from "@/components/ui/card"

import type { AssetPosition, PortfolioResponse } from "../api/types"
import {
  decimalValue,
  describeInvestmentWarning,
  formatDate,
  formatMoney,
  formatPercent,
  formatSignedMoney,
} from "../domain/format"

type AllocationGroup = {
  label: string
  value: number
  color: string
}

function allocationGroups(assets: AssetPosition[]): AllocationGroup[] {
  const groups: AllocationGroup[] = [
    {
      label: "Pesos",
      value: 0,
      color: "var(--chart-1)",
    },
    {
      label: "Stablecoins",
      value: 0,
      color: "var(--chart-2)",
    },
    {
      label: "Cripto",
      value: 0,
      color: "var(--chart-3)",
    },
    {
      label: "Oro",
      value: 0,
      color: "var(--chart-4)",
    },
    {
      label: "Valores",
      value: 0,
      color: "var(--chart-5)",
    },
    {
      label: "Otros",
      value: 0,
      color: "var(--chart-6)",
    },
  ]

  for (const asset of assets) {
    const value = decimalValue(asset.value_mxn)
    if (asset.class === "fiat") {
      groups[0].value += value
    } else if (asset.kind === "stablecoin") {
      groups[1].value += value
    } else if (asset.class === "crypto") {
      groups[2].value += value
    } else if (asset.class === "commodity" || asset.kind === "metal") {
      groups[3].value += value
    } else if (asset.class === "security") {
      groups[4].value += value
    } else {
      groups[5].value += value
    }
  }

  return groups.filter((group) => group.value > 0)
}

function plural(count: number, singular: string, pluralWord: string) {
  return count === 1 ? singular : pluralWord
}

function PortfolioWarnings({ portfolio }: { portfolio: PortfolioResponse }) {
  const messages = [
    ...(portfolio.stale_prices.length > 0
      ? [
          `Hay precios desactualizados en ${portfolio.stale_prices.length} ${plural(
            portfolio.stale_prices.length,
            "activo",
            "activos"
          )}.`,
        ]
      : []),
    ...(portfolio.unpriced_assets.length > 0
      ? [
          `${portfolio.unpriced_assets.length} ${plural(
            portfolio.unpriced_assets.length,
            "activo no tiene precio",
            "activos no tienen precio"
          )}; se excluyen del valor total.`,
        ]
      : []),
    ...(portfolio.estimated_fx
      ? ["El tipo de cambio usado es estimado."]
      : []),
    ...portfolio.warnings.map(describeInvestmentWarning),
  ]

  if (messages.length === 0) return null

  return (
    <Alert>
      <Info aria-hidden="true" />
      <AlertDescription>
        <ul className="flex list-disc flex-col gap-1 pl-4">
          {messages.map((message, index) => (
            <li key={`${message}-${index}`}>{message}</li>
          ))}
        </ul>
      </AlertDescription>
    </Alert>
  )
}

function PortfolioSummary({ portfolio }: { portfolio: PortfolioResponse }) {
  const pnl = decimalValue(portfolio.pnl_mxn)
  const returnPct =
    portfolio.return_pct === null ? null : decimalValue(portfolio.return_pct)
  const returnPositive = (returnPct ?? 0) >= 0
  const ReturnIcon = returnPositive ? TrendingUp : TrendingDown
  const groups = allocationGroups(portfolio.by_asset)

  return (
    <div className="flex flex-col gap-4">
      <section
        aria-label="Resumen del portafolio"
        className="grid grid-cols-2 gap-3 lg:grid-cols-5 lg:gap-4"
      >
        <StatCard
          label="Valor total"
          value={
            <span className="flex flex-col gap-0.5">
              <span className="text-2xl font-semibold tabular-nums text-foreground">
                {formatMoney(portfolio.total_value_mxn, "MXN")}
              </span>
              <span className="text-sm font-normal tabular-nums text-muted-foreground">
                {formatMoney(portfolio.total_value_usd, "USD")}
              </span>
            </span>
          }
          className="col-span-2 lg:col-span-1"
        />

        <StatCard
          label="Ganancia o pérdida (MXN)"
          value={
            <span className="flex flex-col gap-1">
              <span
                className={
                  pnl >= 0
                    ? "text-2xl font-semibold tabular-nums text-money-in"
                    : "text-2xl font-semibold tabular-nums text-money-deficit"
                }
              >
                {formatSignedMoney(portfolio.pnl_mxn, "MXN")}
              </span>
              <span className="flex flex-col text-xs font-normal text-muted-foreground">
                <span>
                  Realizada: {formatSignedMoney(portfolio.realized_pnl_mxn, "MXN")}
                </span>
                <span>
                  No realizada:{" "}
                  {formatSignedMoney(portfolio.unrealized_pnl_mxn, "MXN")}
                </span>
              </span>
            </span>
          }
          className="col-span-2 lg:col-span-1"
        />

        <StatCard
          label="Rendimiento"
          value={
            <span
              className={
                returnPct === null
                  ? "text-2xl font-semibold tabular-nums text-foreground"
                  : returnPositive
                    ? "text-2xl font-semibold tabular-nums text-money-in"
                    : "text-2xl font-semibold tabular-nums text-money-deficit"
              }
            >
              {returnPct === null
                ? "—"
                : formatPercent(returnPct, { signed: true })}
            </span>
          }
          trend={
            returnPct === null ? null : (
              <ReturnIcon
                aria-hidden="true"
                className={
                  returnPositive
                    ? "size-4 text-money-in"
                    : "size-4 text-money-deficit"
                }
              />
            )
          }
        />

        <StatCard
          label="Líquido frente a volátil"
          value={
            <span className="flex flex-col gap-0.5">
              <span className="text-2xl font-semibold tabular-nums text-foreground">
                {formatPercent(portfolio.liquid_pct)} /{" "}
                {formatPercent(portfolio.volatile_pct)}
              </span>
              <span className="text-xs font-normal text-muted-foreground">
                {formatMoney(portfolio.liquid_value_mxn, "MXN")} líquido ·{" "}
                {formatMoney(portfolio.volatile_value_mxn, "MXN")} volátil
              </span>
            </span>
          }
        />

        <StatCard
          label="Comisiones"
          value={
            <span className="flex flex-col gap-0.5">
              <span className="text-2xl font-semibold tabular-nums text-foreground">
                {formatMoney(portfolio.fees_mxn_total, "MXN")}
              </span>
              <span className="text-sm font-normal tabular-nums text-muted-foreground">
                {formatMoney(portfolio.fees_usd_total, "USD")}
              </span>
            </span>
          }
        />
      </section>

      <PortfolioWarnings portfolio={portfolio} />

      <Card className="gap-4 p-4 lg:p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-base font-medium text-foreground">Asignación</h2>
          <p className="text-xs text-muted-foreground">
            Al {formatDate(portfolio.as_of)}
            {portfolio.priced_at
              ? ` · Precios al ${formatDate(portfolio.priced_at)}`
              : ""}
          </p>
        </div>
        {groups.length === 0 ? (
          <p className="text-sm text-muted-foreground">
            Aún no hay valor asignado a clases de activo.
          </p>
        ) : (
          <AllocationBar parts={groups} showLegend />
        )}
      </Card>
    </div>
  )
}

export { PortfolioSummary }
export { plural }
