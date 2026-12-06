"use client"

import * as React from "react"
import { CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts"

import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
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

import type { ForecastResponse } from "../api/types"
import {
  scenarioDefinition,
  scenarioLabel,
  scenarioMeta,
  type ForecastScenarioId,
} from "../domain/forecast"
import { formatMoney } from "../domain/format"
import { formatMonthLabel } from "../domain/month"
import { FormulaHelp } from "./kpi-grid"

function scenarioHelp(id: ForecastScenarioId) {
  return (
    <FormulaHelp
      label={scenarioLabel(id)}
      formulaKey={scenarioMeta(id).formulaKey}
      definition={scenarioDefinition(id)}
    />
  )
}

const CHART_CONFIG: ChartConfig = {
  plan: { label: "Plan", color: "var(--chart-1)" },
  historical: { label: "Histórico", color: "var(--chart-2)" },
  conservative: { label: "Conservador", color: "var(--chart-3)" },
}

type ForecastChartProps = {
  forecast: ForecastResponse
  title?: string
}

function ForecastChart({ forecast, title }: ForecastChartProps) {
  const [view, setView] = React.useState<"chart" | "table">("chart")
  const available = forecast.scenarios.filter((scenario) => scenario.available)
  const first = forecast.scenarios[0]
  const rows = (first?.points ?? []).map((point) => {
    const row: Record<string, string | number> = {
      label: formatMonthLabel(point.month),
    }
    for (const scenario of forecast.scenarios) {
      const match = scenario.points.find(
        (candidate) => candidate.index === point.index
      )
      if (match) row[scenario.scenario] = Number(match.cumulative_savings)
    }
    return row
  })
  const tableRows = (first?.points ?? []).map((point) => ({
    index: point.index,
    month: point.month,
    plan: forecast.scenarios.find((item) => item.scenario === "plan")?.points.find(
      (candidate) => candidate.index === point.index
    )?.cumulative_savings,
    historical: forecast.scenarios
      .find((item) => item.scenario === "historical")
      ?.points.find((candidate) => candidate.index === point.index)
      ?.cumulative_savings,
    conservative: forecast.scenarios
      .find((item) => item.scenario === "conservative")
      ?.points.find((candidate) => candidate.index === point.index)
      ?.cumulative_savings,
  }))

  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2 px-0">
        <div className="flex flex-col gap-1">
          <CardTitle>{title ?? "Proyección de ahorro"}</CardTitle>
          <p className="text-xs text-muted-foreground">
            Desde {formatMonthLabel(forecast.start_month)} · {forecast.months} meses
          </p>
        </div>
        <ToggleGroup
          type="single"
          value={view}
          onValueChange={(value) => {
            if (value === "chart" || value === "table") setView(value)
          }}
          variant="outline"
          size="sm"
          aria-label="Vista del pronóstico"
        >
          <ToggleGroupItem value="chart">Gráfica</ToggleGroupItem>
          <ToggleGroupItem value="table">Tabla</ToggleGroupItem>
        </ToggleGroup>
      </CardHeader>

      {view === "chart" ? (
        <div className="flex flex-col gap-3">
          <ChartContainer
            config={CHART_CONFIG}
            className="aspect-auto h-72 w-full"
          >
            <LineChart data={rows} margin={{ left: 0, right: 12, top: 8 }}>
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
              <ChartLegend content={<ChartLegendContent />} />
              {available.map((scenario) => (
                <Line
                  key={scenario.scenario}
                  dataKey={scenario.scenario}
                  name={scenarioLabel(scenario.scenario)}
                  type="monotone"
                  stroke={`var(--color-${scenario.scenario})`}
                  strokeWidth={2}
                  strokeDasharray={
                    scenario.scenario === "historical"
                      ? "6 3"
                      : scenario.scenario === "conservative"
                        ? "2 3"
                        : undefined
                  }
                  dot={false}
                />
              ))}
            </LineChart>
          </ChartContainer>

          <ul className="grid gap-1 text-xs text-muted-foreground sm:grid-cols-3">
            {forecast.scenarios.map((scenario) => (
              <li key={scenario.scenario} className="flex flex-col">
                <span className="flex items-center gap-0.5 font-medium text-foreground">
                  {scenarioLabel(scenario.scenario)}
                  {scenarioHelp(scenario.scenario)}
                </span>
                <span>
                  {formatMoney(scenario.monthly_savings)} / mes · 12 m{" "}
                  {formatMoney(scenario.summary_12m.cumulative_savings)}
                </span>
              </li>
            ))}
          </ul>
        </div>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Mes</TableHead>
              <TableHead className="text-right">
                <span className="flex items-center justify-end gap-0.5">
                  Plan
                  {scenarioHelp("plan")}
                </span>
              </TableHead>
              <TableHead className="text-right">
                <span className="flex items-center justify-end gap-0.5">
                  Histórico
                  {scenarioHelp("historical")}
                </span>
              </TableHead>
              <TableHead className="text-right">
                <span className="flex items-center justify-end gap-0.5">
                  Conservador
                  {scenarioHelp("conservative")}
                </span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {tableRows.map((row) => (
              <TableRow key={row.index}>
                <TableCell>{formatMonthLabel(row.month)}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(row.plan)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(row.historical)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatMoney(row.conservative)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </Card>
  )
}

export { ForecastChart }
