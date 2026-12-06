"use client"

import { Info } from "lucide-react"
import { cn } from "cn"

import { Button } from "@/components/ui/button"
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@/components/ui/popover"
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet"
import { StatCard } from "@/components/molecules"
import { useIsMobile } from "@/hooks/use-mobile"

import type { Kpi } from "../api/types"
import { parseDecimal, formatKpiValue } from "../domain/format"
import {
  describeKpiUnavailable,
  kpiDefinition,
  kpiLabel,
  kpiMeta,
  kpiPeriodLabel,
} from "../domain/kpis"

type FormulaHelpProps = {
  label: string
  formulaKey: string
  definition: string
}

function FormulaHelp({ label, formulaKey, definition }: FormulaHelpProps) {
  const isMobile = useIsMobile()

  if (isMobile) {
    return (
      <Sheet>
        <SheetTrigger asChild>
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            className="text-muted-foreground"
            aria-label={`Ver definición de ${label}`}
          >
            <Info aria-hidden="true" />
          </Button>
        </SheetTrigger>
        <SheetContent side="bottom">
          <SheetHeader>
            <SheetTitle>{label}</SheetTitle>
            <SheetDescription>{definition}</SheetDescription>
          </SheetHeader>
          <p className="px-4 pb-4 text-xs text-muted-foreground">
            Fórmula {formulaKey}
          </p>
        </SheetContent>
      </Sheet>
    )
  }

  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          type="button"
          variant="ghost"
          size="icon-xs"
          className="text-muted-foreground"
          aria-label={`Ver definición de ${label}`}
        >
          <Info aria-hidden="true" />
        </Button>
      </PopoverTrigger>
      <PopoverContent align="start" className="w-80">
        <PopoverHeader>
          <PopoverTitle>{label}</PopoverTitle>
        </PopoverHeader>
        <PopoverDescription>{definition}</PopoverDescription>
        <p className="text-xs text-muted-foreground">Fórmula {formulaKey}</p>
      </PopoverContent>
    </Popover>
  )
}

function KpiCard({ kpi }: { kpi: Kpi }) {
  const label = kpiLabel(kpi)
  const meta = kpiMeta(kpi)
  const value = kpi.available ? formatKpiValue(kpi.value, kpi.unit) : "—"
  const numeric = parseDecimal(kpi.value)
  const negative = numeric !== null && numeric < 0
  const period = kpiPeriodLabel(kpi)

  return (
    <StatCard
      label={
        <span className="flex items-center gap-0.5">
          {label}
          <FormulaHelp
            label={label}
            formulaKey={kpi.formula_key || meta.formulaKey}
            definition={kpiDefinition(kpi)}
          />
        </span>
      }
      value={
        <span className="flex flex-col gap-1">
          <span
            className={cn(
              "text-2xl font-semibold tabular-nums",
              negative ? "text-money-deficit" : "text-foreground",
              !kpi.available && "text-muted-foreground"
            )}
          >
            {value}
          </span>
          {!kpi.available ? (
            <span className="text-xs font-normal text-muted-foreground">
              {describeKpiUnavailable(kpi.reason)}
            </span>
          ) : period ? (
            <span className="text-xs font-normal text-muted-foreground">
              {period}
            </span>
          ) : null}
        </span>
      }
    />
  )
}

type KpiGridProps = {
  kpis: Kpi[]
  className?: string
}

function KpiGrid({ kpis, className }: KpiGridProps) {
  return (
    <section
      aria-label="Indicadores"
      className={cn(
        "grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-4",
        className
      )}
    >
      {kpis.map((kpi, index) => (
        <KpiCard
          key={`${kpi.id}-${kpi.period?.from ?? "all"}-${index}`}
          kpi={kpi}
        />
      ))}
    </section>
  )
}

export { FormulaHelp, KpiCard, KpiGrid }
export type { FormulaHelpProps }
