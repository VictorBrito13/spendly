"use client"

import Link from "next/link"

import { Button } from "@/components/ui/button"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"

import type { PortfolioBrief } from "../api/types"
import { formatMoney, formatPercent, parseDecimal } from "../domain/format"

type PortfolioBriefCardProps = {
  portfolio: PortfolioBrief | null
}

function PortfolioBriefCard({ portfolio }: PortfolioBriefCardProps) {
  const total = parseDecimal(portfolio?.total_value_mxn) ?? 0
  const pnl = parseDecimal(portfolio?.pnl_mxn) ?? 0

  return (
    <Card className="gap-4 p-4 lg:p-5">
      <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2 px-0">
        <CardTitle>Portafolio</CardTitle>
        <Button asChild variant="outline" size="sm">
          <Link href="/investments">Ver inversiones</Link>
        </Button>
      </CardHeader>

      {!portfolio || total === 0 ? (
        <p className="text-sm text-muted-foreground">
          Aún no tienes inversiones registradas.
        </p>
      ) : (
        <div className="flex flex-col gap-3">
          <div>
            <p className="text-xs text-muted-foreground">Valor total</p>
            <p className="text-2xl font-semibold tabular-nums text-foreground">
              {formatMoney(portfolio.total_value_mxn)}
            </p>
          </div>

          <dl className="grid grid-cols-2 gap-x-3 gap-y-2 text-sm">
            <div className="flex flex-col">
              <dt className="text-xs text-muted-foreground">Ganancia o pérdida</dt>
              <dd
                className={
                  pnl < 0
                    ? "font-medium tabular-nums text-money-deficit"
                    : "font-medium tabular-nums text-money-in"
                }
              >
                {formatMoney(portfolio.pnl_mxn, { signed: true })}
              </dd>
            </div>
            <div className="flex flex-col">
              <dt className="text-xs text-muted-foreground">Rendimiento</dt>
              <dd
                className={
                  (parseDecimal(portfolio.return_pct) ?? 0) < 0
                    ? "font-medium tabular-nums text-money-deficit"
                    : "font-medium tabular-nums text-money-in"
                }
              >
                {formatPercent(portfolio.return_pct, { signed: true })}
              </dd>
            </div>
            <div className="flex flex-col">
              <dt className="text-xs text-muted-foreground">
                Líquido del portafolio
              </dt>
              <dd className="font-medium tabular-nums text-foreground">
                {formatPercent(portfolio.liquid_pct)}
              </dd>
            </div>
            <div className="flex flex-col">
              <dt className="text-xs text-muted-foreground">
                Volátil del portafolio
              </dt>
              <dd className="font-medium tabular-nums text-foreground">
                {formatPercent(portfolio.volatile_pct)}
              </dd>
            </div>
            <div className="col-span-2 flex flex-col border-t border-border pt-2">
              <dt className="text-xs text-muted-foreground">
                Comisiones acumuladas
              </dt>
              <dd className="font-medium tabular-nums text-foreground">
                {formatMoney(portfolio.fees_mxn_total)}{" "}
                <span className="text-xs font-normal text-muted-foreground">
                  ({formatMoney(portfolio.fees_usd_total, { currency: "USD" })})
                </span>
              </dd>
            </div>
          </dl>
        </div>
      )}
    </Card>
  )
}

export { PortfolioBriefCard }
