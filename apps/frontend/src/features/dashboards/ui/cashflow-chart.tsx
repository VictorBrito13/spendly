"use client"

import * as React from "react"
import {
  Bar,
  CartesianGrid,
  ComposedChart,
  Line,
  XAxis,
  YAxis,
} from "recharts"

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
import { formatMonthLabel, formatMonthRange } from "../domain/month"

const CHART_CONFIG: ChartConfig = {
  income: { label: "Ingresos", color: "var(--chart-1)" },
  spending: { label: "Gastos", color: "var(--chart-2)" },
  surplus: { label: "Ahorro", color: "var(--foreground)" },
}

type CashflowChartProps = {
  months: MonthlySummary[]
}

function CashflowChart({ months }: CashflowChartProps) {
  const [view, setView] = React.useState<"chart" | "table">("chart")
  const rows = months.map((month) => ({
    label: formatMonthLabel(month.month),
    income: parseDecimal(month.income) ?? 0,
    spending: parseDecimal(month.real_spending) ?? 0,
    surplus: parseDecimal(month.surplus) ?? 0,
  }))
  const subtitle =
    months.length > 0
      ? `${formatMonthRange(months[0].month, months[months.length - 1].month)} · ${months.length} meses`
      : "Sin periodo"

  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2 px-0">
        <div className="flex flex-col gap-1">
          <CardTitle>Ingresos vs gastos</CardTitle>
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
          aria-label="Vista de ingresos vs gastos"
        >
          <ToggleGroupItem value="chart">Gráfica</ToggleGroupItem>
          <ToggleGroupItem value="table">Tabla</ToggleGroupItem>
        </ToggleGroup>
      </CardHeader>

      {rows.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Sin movimientos en este periodo.
        </p>
      ) : view === "chart" ? (
        <ChartContainer
          config={CHART_CONFIG}
          className="aspect-auto h-64 w-full"
        >
          <ComposedChart data={rows} margin={{ left: 0, right: 8, top: 8 }}>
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
            <Bar
              dataKey="income"
              name="Ingresos"
              fill="var(--color-income)"
              radius={[4, 4, 0, 0]}
            />
            <Bar
              dataKey="spending"
              name="Gastos"
              fill="var(--color-spending)"
              radius={[4, 4, 0, 0]}
            />
            <Line
              dataKey="surplus"
              name="Ahorro"
              type="monotone"
              stroke="var(--color-surplus)"
              strokeWidth={2}
              dot={false}
            />
          </ComposedChart>
        </ChartContainer>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Mes</TableHead>
              <TableHead className="text-right">Ingresos</TableHead>
              <TableHead className="text-right">Gastos</TableHead>
              <TableHead className="text-right">Ahorro</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {months.map((month) => {
              const surplus = parseDecimal(month.surplus) ?? 0
              return (
                <TableRow key={month.month}>
                  <TableCell>{formatMonthLabel(month.month)}</TableCell>
                  <TableCell className="text-right tabular-nums">
                    {formatMoney(month.income)}
                  </TableCell>
                  <TableCell className="text-right tabular-nums">
                    {formatMoney(month.real_spending)}
                  </TableCell>
                  <TableCell
                    className={
                      surplus < 0
                        ? "text-right tabular-nums text-money-deficit"
                        : "text-right tabular-nums"
                    }
                  >
                    {formatMoney(month.surplus)}
                  </TableCell>
                </TableRow>
              )
            })}
          </TableBody>
        </Table>
      )}
    </Card>
  )
}

export { CashflowChart }
