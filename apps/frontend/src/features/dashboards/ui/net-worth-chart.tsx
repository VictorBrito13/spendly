"use client"

import * as React from "react"
import { CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts"

import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"

import type { MonthlySummary } from "../api/types"
import { formatMoney, parseDecimal } from "../domain/format"
import { FORMULAS } from "../domain/formulas"
import { formatMonthLabel, formatMonthRange } from "../domain/month"
import { FormulaHelp } from "./kpi-grid"

const CHART_CONFIG: ChartConfig = {
  netWorth: { label: "Patrimonio", color: "var(--chart-3)" },
}

type NetWorthChartProps = {
  months: MonthlySummary[]
}

function NetWorthChart({ months }: NetWorthChartProps) {
  const [view, setView] = React.useState<"chart" | "table">("chart")
  const rows = months.map((month) => ({
    label: formatMonthLabel(month.month),
    netWorth: parseDecimal(month.cumulative_net_worth) ?? 0,
  }))
  const subtitle =
    months.length > 0
      ? `${formatMonthRange(months[0].month, months[months.length - 1].month)} · sin ajustes de conciliación`
      : "Sin periodo"

  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2 px-0">
        <div className="flex flex-col gap-1">
          <CardTitle className="flex items-center gap-0.5">
            Patrimonio acumulado
            <FormulaHelp
              label="Patrimonio acumulado"
              formulaKey="F6"
              definition={FORMULAS.F6}
            />
          </CardTitle>
          <p className="text-xs text-muted-foreground">{subtitle}</p>
        </div>
        <ToggleGroup
          type="single"
          value={view}
          onValueChange={(value) => {
            if (value === "chart" || value === "table") setView(value)
          }}
          variant="outline"
          size="sm"
          aria-label="Vista del patrimonio"
        >
          <ToggleGroupItem value="chart">Gráfica</ToggleGroupItem>
          <ToggleGroupItem value="table">Tabla</ToggleGroupItem>
        </ToggleGroup>
      </CardHeader>

      {rows.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Sin datos de patrimonio en este periodo.
        </p>
      ) : view === "chart" ? (
        <ChartContainer
          config={CHART_CONFIG}
          className="aspect-auto h-64 w-full"
        >
          <LineChart data={rows} margin={{ left: 0, right: 8, top: 8 }}>
            <CartesianGrid vertical={false} stroke="var(--chart-grid)" />
            <XAxis
              dataKey="label"
              tickLine={false}
              axisLine={false}
              tickMargin={8}
            />
            <YAxis
              tickLine={false}
              axisLine={false}
              width={56}
              tickFormatter={(value: number) =>
                new Intl.NumberFormat("es-MX", {
                  notation: "compact",
                  maximumFractionDigits: 1,
                }).format(value)
              }
            />
            <ChartTooltip content={<ChartTooltipContent />} />
            <Line
              dataKey="netWorth"
              name="Patrimonio"
              type="monotone"
              stroke="var(--color-netWorth)"
              strokeWidth={2}
              dot={false}
            />
          </LineChart>
        </ChartContainer>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Mes</TableHead>
              <TableHead className="text-right">Patrimonio</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {months.map((month) => (
              <TableRow key={month.month}>
                <TableCell>{formatMonthLabel(month.month)}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(month.cumulative_net_worth)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </Card>
  )
}

export { NetWorthChart }
