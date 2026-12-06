"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { ArrowDown, ArrowUp, ChartColumn, Plus, Receipt, Wallet } from "lucide-react"

import {
  EmptyState,
  ErrorState,
  MonthSelector,
  PageHeader,
  StatCard,
} from "@/components/molecules"
import { Button } from "@/components/ui/button"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"

import type { MonthlySummary } from "../api/types"
import {
  formatMoney,
  formatPercent,
  parseDecimal,
} from "../domain/format"
import { describeDashboardError } from "../domain/errors"
import {
  addMonths,
  capitalize,
  formatMonthLabel,
  monthFromDate,
  monthToDate,
} from "../domain/month"
import { CashflowChart } from "./cashflow-chart"
import { NetWorthChart } from "./net-worth-chart"
import { PortfolioBriefCard } from "./portfolio-brief"
import { useDashboard, useSavings } from "./use-dashboards"

function KpiSkeleton() {
  return (
    <section
      aria-label="Indicadores del mes"
      className="grid grid-cols-2 gap-3 lg:grid-cols-6 lg:gap-4"
    >
      {[0, 1, 2, 3, 4, 5].map((card) => (
        <Skeleton
          key={card}
          className={
            card === 0
              ? "col-span-2 h-24 w-full rounded-xl"
              : "h-24 w-full rounded-xl"
          }
        />
      ))}
    </section>
  )
}

function ChartSkeleton() {
  return <Skeleton className="h-80 w-full rounded-xl" />
}

function sumKpi(
  label: React.ReactNode,
  value: React.ReactNode,
  options: { hero?: boolean; negative?: boolean } = {}
) {
  return (
    <StatCard
      hero={options.hero}
      label={label}
      value={
        <span
          className={
            options.negative
              ? "text-2xl font-semibold tabular-nums text-money-deficit"
              : options.hero
                ? "text-kpi font-semibold tabular-nums text-foreground"
                : "text-2xl font-semibold tabular-nums text-foreground"
          }
        >
          {value}
        </span>
      }
    />
  )
}

function PanelKpis({ summary }: { summary: MonthlySummary }) {
  const hasData = summary.has_data
  const surplus = parseDecimal(summary.surplus) ?? 0
  const value = (raw: string | null) => (hasData ? formatMoney(raw) : "—")
  const SavingsIcon = surplus < 0 ? ArrowDown : ArrowUp

  return (
    <section
      aria-label="Indicadores del mes"
      className="grid grid-cols-2 gap-3 lg:grid-cols-6 lg:gap-4"
    >
      <StatCard
        hero
        label="Ahorro del mes"
        value={
          <span className="flex items-center gap-2">
            <span
              className={
                surplus < 0
                  ? "text-kpi font-semibold tabular-nums text-money-deficit"
                  : "text-kpi font-semibold tabular-nums text-foreground"
              }
            >
              {hasData ? formatMoney(summary.surplus, { signed: true }) : "—"}
            </span>
            {hasData ? (
              <SavingsIcon
                aria-hidden="true"
                className={
                  surplus < 0
                    ? "size-4 text-money-deficit"
                    : "size-4 text-money-in"
                }
              />
            ) : null}
          </span>
        }
      />
      {sumKpi("Ingresos", value(summary.income))}
      {sumKpi("Gastos", value(summary.real_spending))}
      {sumKpi(
        "Tasa de ahorro",
        hasData ? formatPercent(summary.savings_rate_pct) : "—"
      )}
      {sumKpi(
        "Saldo líquido",
        summary.liquid_balance ? formatMoney(summary.liquid_balance) : "—"
      )}
      {sumKpi(
        "Patrimonio",
        hasData ? formatMoney(summary.cumulative_net_worth) : "—"
      )}
    </section>
  )
}

function PanelPage({ initialMonth }: { initialMonth: string }) {
  const router = useRouter()
  const [month, setMonth] = React.useState(initialMonth)
  const dashboard = useDashboard(month)
  const savings = useSavings({
    from: addMonths(month, -5),
    to: month,
  })

  const changeMonth = (date: Date) => {
    const next = monthFromDate(date)
    setMonth(next)
    router.replace(`/?month=${next}`)
  }

  const reload = () => {
    dashboard.reload()
    savings.reload()
  }

  return (
    <div
      data-slot="dashboard-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <PageHeader
        title="Panel"
        description={capitalize(formatMonthLabel(month, "long"))}
        actions={
          <MonthSelector
            value={monthToDate(month)}
            onChange={changeMonth}
          />
        }
      />

      {dashboard.status === "loading" && !dashboard.data ? (
        <KpiSkeleton />
      ) : null}

      {dashboard.status === "error" ? (
        <ErrorState
          title="No pudimos cargar el panel"
          description={describeDashboardError(dashboard.error)}
          onRetry={reload}
        />
      ) : null}

      {dashboard.data ? <PanelKpis summary={dashboard.data} /> : null}

      {dashboard.data && !dashboard.data.has_data ? (
        <EmptyState
          icon={<Wallet aria-hidden="true" className="size-5" />}
          title="Sin movimientos en este mes"
          description="Registra tu primer movimiento para empezar a ver tus números."
          action={
            <Button asChild size="sm">
              <Link href="/transactions/new">
                <Plus aria-hidden="true" />
                Registrar movimiento
              </Link>
            </Button>
          }
        />
      ) : null}

      <section className="grid gap-4 lg:grid-cols-12 lg:gap-6">
        <div className="flex flex-col gap-4 lg:col-span-8">
          {savings.status === "loading" && !savings.data ? (
            <ChartSkeleton />
          ) : null}
          {savings.status === "error" ? (
            <ErrorState
              title="No pudimos cargar el flujo de efectivo"
              description={describeDashboardError(savings.error)}
              onRetry={savings.reload}
            />
          ) : null}
          {savings.data ? (
            <CashflowChart months={savings.data.months} />
          ) : null}
        </div>

        <div className="flex flex-col gap-4 lg:col-span-4">
          {dashboard.data ? (
            <PortfolioBriefCard portfolio={dashboard.data.portfolio} />
          ) : (
            <Skeleton className="h-64 w-full rounded-xl" />
          )}
          <Card className="gap-3 p-4 lg:p-5">
            <CardHeader className="px-0">
              <CardTitle>Registrar</CardTitle>
            </CardHeader>
            <div className="flex flex-wrap gap-2">
              <Button asChild variant="outline" size="sm">
                <Link href="/transactions/new?type=expense">
                  <Receipt aria-hidden="true" />
                  Gasto
                </Link>
              </Button>
              <Button asChild variant="outline" size="sm">
                <Link href="/transactions/new?type=income">
                  <Wallet aria-hidden="true" />
                  Ingreso
                </Link>
              </Button>
              <Button asChild variant="outline" size="sm">
                <Link href="/investments/new">
                  <ChartColumn aria-hidden="true" />
                  Inversión
                </Link>
              </Button>
            </div>
          </Card>
        </div>

        <div className="lg:col-span-6">
          {savings.data ? (
            <NetWorthChart months={savings.data.months} />
          ) : (
            <Skeleton className="h-80 w-full rounded-xl" />
          )}
        </div>

        <Card className="gap-3 p-4 lg:col-span-6 lg:p-5">
          <CardHeader className="flex flex-row items-center justify-between gap-2 px-0">
            <CardTitle>Últimos movimientos</CardTitle>
            <Button asChild variant="outline" size="sm">
              <Link href="/transactions">Ver todos</Link>
            </Button>
          </CardHeader>
          <p className="text-sm text-muted-foreground">
            Los movimientos recientes aparecerán aquí. Por ahora consulta el
            historial completo en Movimientos.
          </p>
        </Card>
      </section>
    </div>
  )
}

export { PanelPage }
