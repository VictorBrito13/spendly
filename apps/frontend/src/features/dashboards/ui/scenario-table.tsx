"use client"

import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"

import type { ForecastResponse } from "../api/types"
import {
  scenarioDefinition,
  scenarioLabel,
  type ForecastScenarioId,
} from "../domain/forecast"
import { formatMoney } from "../domain/format"
import { FORMULAS } from "../domain/formulas"
import { FormulaHelp } from "./kpi-grid"

type ScenarioTableProps = {
  forecast: ForecastResponse
}

function ScenarioName({ id }: { id: ForecastScenarioId }) {
  const label = scenarioLabel(id)
  return (
    <span className="flex items-center gap-0.5">
      {label}
      <FormulaHelp
        label={label}
        formulaKey={id === "plan" ? "F21" : id === "historical" ? "F22" : "F23"}
        definition={scenarioDefinition(id)}
      />
    </span>
  )
}

function ScenarioTable({ forecast }: ScenarioTableProps) {
  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="px-0">
        <CardTitle>Resumen por escenario</CardTitle>
      </CardHeader>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Escenario</TableHead>
            <TableHead className="text-right">Ahorro mensual</TableHead>
            <TableHead className="text-right">
              <span className="flex items-center justify-end gap-0.5">
                Ahorro 6 m
                <FormulaHelp
                  label="Ahorro 6 m"
                  formulaKey="F24"
                  definition={FORMULAS.F24}
                />
              </span>
            </TableHead>
            <TableHead className="text-right">
              <span className="flex items-center justify-end gap-0.5">
                Patrimonio 6 m
                <FormulaHelp
                  label="Patrimonio 6 m"
                  formulaKey="F25"
                  definition={FORMULAS.F25}
                />
              </span>
            </TableHead>
            <TableHead className="text-right">
              <span className="flex items-center justify-end gap-0.5">
                Ahorro 12 m
                <FormulaHelp
                  label="Ahorro 12 m"
                  formulaKey="F24"
                  definition={FORMULAS.F24}
                />
              </span>
            </TableHead>
            <TableHead className="text-right">
              <span className="flex items-center justify-end gap-0.5">
                Patrimonio 12 m
                <FormulaHelp
                  label="Patrimonio 12 m"
                  formulaKey="F25"
                  definition={FORMULAS.F25}
                />
              </span>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {forecast.scenarios.map((scenario) => (
            <TableRow key={scenario.scenario}>
              <TableCell className="whitespace-nowrap">
                <ScenarioName id={scenario.scenario} />
                {!scenario.available ? (
                  <span className="block text-xs text-muted-foreground">
                    Necesitas al menos 3 meses de datos para este indicador.
                  </span>
                ) : null}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {formatMoney(scenario.monthly_savings)}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {scenario.available
                  ? formatMoney(scenario.summary_6m.cumulative_savings)
                  : "—"}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {scenario.available
                  ? formatMoney(scenario.summary_6m.net_worth)
                  : "—"}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {scenario.available
                  ? formatMoney(scenario.summary_12m.cumulative_savings)
                  : "—"}
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {scenario.available
                  ? formatMoney(scenario.summary_12m.net_worth)
                  : "—"}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

export { ScenarioTable }
