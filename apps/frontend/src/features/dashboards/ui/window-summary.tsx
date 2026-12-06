"use client"

import { Card, CardHeader, CardTitle } from "@/components/ui/card"

import type { WindowSummary } from "../api/types"
import { formatMoney, formatPercent, parseDecimal } from "../domain/format"
import { FORMULAS, type FormulaKey } from "../domain/formulas"
import { formatMonthLabel } from "../domain/month"
import { FormulaHelp } from "./kpi-grid"

function Metric({
  label,
  value,
  formulaKey,
  valueClassName,
}: {
  label: string
  value: string
  formulaKey?: FormulaKey
  valueClassName?: string
}) {
  return (
    <div className="flex items-center justify-between gap-3 border-b border-border/60 py-1.5 last:border-0">
      <dt className="flex items-center gap-0.5 text-xs text-muted-foreground">
        {label}
        {formulaKey ? (
          <FormulaHelp
            label={label}
            formulaKey={formulaKey}
            definition={FORMULAS[formulaKey]}
          />
        ) : null}
      </dt>
      <dd
        className={
          valueClassName
            ? `text-sm font-medium tabular-nums ${valueClassName}`
            : "text-sm font-medium tabular-nums text-foreground"
        }
      >
        {value}
      </dd>
    </div>
  )
}

function WindowSummaryCard({
  summary,
  title,
}: {
  summary: WindowSummary
  title: string
}) {
  return (
    <Card className="gap-3 p-4 lg:p-5">
      <CardHeader className="px-0">
        <CardTitle>{title}</CardTitle>
        <p className="text-xs text-muted-foreground">
          {summary.months_used} de {summary.window} meses con datos
        </p>
      </CardHeader>
      <dl className="flex flex-col">
        <Metric label="Ingresos" value={formatMoney(summary.income)} />
        <Metric label="Gastos reales" value={formatMoney(summary.real_spending)} />
        <Metric
          label="Ahorro"
          value={formatMoney(summary.surplus)}
          valueClassName={
            (parseDecimal(summary.surplus) ?? 0) < 0
              ? "text-money-deficit"
              : "text-money-in"
          }
        />
        <Metric
          label="Tasa de ahorro"
          value={formatPercent(summary.savings_rate_pct)}
          formulaKey="F10"
        />
        <Metric
          label="Ahorro promedio"
          value={formatMoney(summary.average_surplus)}
          formulaKey="F8"
        />
        <Metric
          label="Meses positivos"
          value={`${summary.positive_months} (${formatPercent(summary.positive_months_pct)})`}
          formulaKey="F12"
        />
        <Metric
          label="Mejor mes"
          value={
            summary.best_month
              ? `${formatMonthLabel(summary.best_month.month)} · ${formatMoney(summary.best_month.surplus)}`
              : "—"
          }
          formulaKey="F13"
        />
        <Metric
          label="Peor mes"
          value={
            summary.worst_month
              ? `${formatMonthLabel(summary.worst_month.month)} · ${formatMoney(summary.worst_month.surplus)}`
              : "—"
          }
          formulaKey="F13"
          valueClassName="text-money-deficit"
        />
      </dl>
    </Card>
  )
}

type WindowSummaryCardsProps = {
  last6: WindowSummary
  last12: WindowSummary
}

function WindowSummaryCards({ last6, last12 }: WindowSummaryCardsProps) {
  return (
    <section
      aria-label="Resúmenes de ahorro"
      className="grid gap-4 md:grid-cols-2"
    >
      <WindowSummaryCard summary={last6} title="Últimos 6 meses" />
      <WindowSummaryCard summary={last12} title="Últimos 12 meses" />
    </section>
  )
}

export { WindowSummaryCard, WindowSummaryCards }
