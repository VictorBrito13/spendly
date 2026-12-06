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

import type { MonthlySummary } from "../api/types"
import { formatMoney, formatPercent, parseDecimal } from "../domain/format"
import { FORMULAS } from "../domain/formulas"
import { formatMonthLabel } from "../domain/month"
import { FormulaHelp } from "./kpi-grid"

type SavingsTableProps = {
  months: MonthlySummary[]
}

function HeaderLabel({
  label,
  formulaKey,
}: {
  label: string
  formulaKey: keyof typeof FORMULAS
}) {
  return (
    <span className="flex items-center gap-0.5">
      {label}
      <FormulaHelp
        label={label}
        formulaKey={formulaKey}
        definition={FORMULAS[formulaKey]}
      />
    </span>
  )
}

function SavingsTable({ months }: SavingsTableProps) {
  const rows = [...months].reverse()

  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="px-0">
        <CardTitle>Ahorro por mes</CardTitle>
      </CardHeader>
      {rows.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Sin movimientos en este periodo.
        </p>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Mes</TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Ingresos" formulaKey="F0" />
              </TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Gastos reales" formulaKey="F1" />
              </TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Ahorro" formulaKey="F2" />
              </TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Tasa" formulaKey="F3" />
              </TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Aportado" formulaKey="F7" />
              </TableHead>
              <TableHead className="text-right">
                <HeaderLabel label="Patrimonio" formulaKey="F6" />
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {rows.map((month) => {
              const surplus = parseDecimal(month.surplus) ?? 0
              return (
                <TableRow key={month.month}>
                  <TableCell className="whitespace-nowrap">
                    {formatMonthLabel(month.month)}
                  </TableCell>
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
                  <TableCell className="text-right tabular-nums">
                    {formatPercent(month.savings_rate_pct)}
                  </TableCell>
                  <TableCell className="text-right tabular-nums">
                    {formatMoney(month.contributed_to_savings)}
                  </TableCell>
                  <TableCell className="text-right tabular-nums">
                    {formatMoney(month.cumulative_net_worth)}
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

export { SavingsTable }
