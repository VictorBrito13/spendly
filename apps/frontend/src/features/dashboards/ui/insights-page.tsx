"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { ChartColumn, Info, Wallet } from "lucide-react"

import { EmptyState, ErrorState, PageHeader } from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"

import type { ForecastParamsRequest, ForecastResponse } from "../api/types"
import { describeDashboardError } from "../domain/errors"
import {
  FORECAST_SCENARIOS,
  scenarioDefinition,
  scenarioLabel,
  scenarioMeta,
  type ForecastScenarioId,
} from "../domain/forecast"
import { formatMoney } from "../domain/format"
import { addMonths } from "../domain/month"
import { CashflowChart } from "./cashflow-chart"
import { ForecastChart } from "./forecast-chart"
import { ForecastParamsForm } from "./forecast-params-form"
import { FormulaHelp, KpiGrid } from "./kpi-grid"
import { NetWorthChart } from "./net-worth-chart"
import { SavingsTable } from "./savings-table"
import { ScenarioTable } from "./scenario-table"
import {
  useForecast,
  useForecastParams,
  useKpis,
  useSavings,
} from "./use-dashboards"
import { WindowSummaryCards } from "./window-summary"

type InsightsTab = "savings" | "kpis" | "forecast"
type InsightsRange = 6 | 12

function RangeToggle({
  range,
  onChange,
}: {
  range: InsightsRange
  onChange: (range: InsightsRange) => void
}) {
  return (
    <ToggleGroup
      type="single"
      value={String(range)}
      onValueChange={(value) => {
        if (value === "6" || value === "12") onChange(Number(value) as InsightsRange)
      }}
      variant="outline"
      size="sm"
      aria-label="Rango de meses"
    >
      <ToggleGroupItem value="6">6 meses</ToggleGroupItem>
      <ToggleGroupItem value="12">12 meses</ToggleGroupItem>
    </ToggleGroup>
  )
}

function GridSkeleton({ cards = 6 }: { cards?: number }) {
  return (
    <div className="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-4">
      {Array.from({ length: cards }, (_, index) => (
        <Skeleton key={index} className="h-24 w-full rounded-xl" />
      ))}
    </div>
  )
}

function SavingsTab({
  range,
  asOf,
}: {
  range: InsightsRange
  asOf: string
}) {
  const savings = useSavings({
    from: addMonths(asOf, -(range - 1)),
    to: asOf,
  })

  if (savings.status === "loading" && !savings.data) {
    return (
      <div className="flex flex-col gap-4">
        <GridSkeleton cards={2} />
        <Skeleton className="h-80 w-full rounded-xl" />
      </div>
    )
  }

  if (savings.status === "error") {
    return (
      <ErrorState
        title="No pudimos cargar el ahorro"
        description={describeDashboardError(savings.error)}
        onRetry={savings.reload}
      />
    )
  }

  if (!savings.data) return null

  if (savings.data.summary.last_12_months.months_used === 0) {
    return (
      <EmptyState
        icon={<Wallet aria-hidden="true" className="size-5" />}
        title="Aún no hay datos de ahorro"
        description="Registra tus ingresos y gastos para ver el resumen mensual y las comparaciones de 6 y 12 meses."
        action={
          <Button asChild size="sm">
            <Link href="/transactions/new">Registrar movimiento</Link>
          </Button>
        }
      />
    )
  }

  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <WindowSummaryCards
        last6={savings.data.summary.last_6_months}
        last12={savings.data.summary.last_12_months}
      />
      <SavingsTable months={savings.data.months} />
      <CashflowChart months={savings.data.months} />
      <NetWorthChart months={savings.data.months} />
    </div>
  )
}

function KpisTab({
  range,
  asOf,
}: {
  range: InsightsRange
  asOf: string
}) {
  const kpis = useKpis({
    from: addMonths(asOf, -(range - 1)),
    to: asOf,
  })

  if (kpis.status === "loading" && !kpis.data) {
    return <GridSkeleton />
  }

  if (kpis.status === "error") {
    return (
      <ErrorState
        title="No pudimos cargar los indicadores"
        description={describeDashboardError(kpis.error)}
        onRetry={kpis.reload}
      />
    )
  }

  if (!kpis.data || kpis.data.length === 0) {
    return (
      <EmptyState
        icon={<ChartColumn aria-hidden="true" className="size-5" />}
        title="Sin indicadores disponibles"
        description="Cuando tengas movimientos registrados verás aquí los indicadores del libro."
      />
    )
  }

  return (
    <div className="flex flex-col gap-3">
      <p className="text-sm text-muted-foreground">
        Cada indicador incluye su definición y el periodo que usa.
      </p>
      <Alert>
        <Info aria-hidden="true" />
        <AlertTitle>Tipo de cambio de comisiones</AlertTitle>
        <AlertDescription>
          Las comisiones en USD se convierten con el tipo de cambio USD/MXN
          más reciente disponible. Si el periodo no tiene una cotización
          exacta, se usa la última conocida, así que ese indicador puede ser
          una estimación.
        </AlertDescription>
      </Alert>
      <KpiGrid kpis={kpis.data} />
    </div>
  )
}

function ScenarioDetail({
  forecast,
  scenario,
}: {
  forecast: ForecastResponse
  scenario: ForecastScenarioId
}) {
  const projection = forecast.scenarios.find(
    (item) => item.scenario === scenario
  )
  if (!projection) return null

  return (
    <Card className="gap-3 p-4">
      <CardHeader className="px-0">
        <CardTitle className="flex items-center gap-1">
          {scenarioLabel(scenario)}
          <FormulaHelp
            label={scenarioLabel(scenario)}
            formulaKey={scenarioMeta(scenario).formulaKey}
            definition={scenarioDefinition(scenario)}
          />
        </CardTitle>
        <p className="text-xs text-muted-foreground">
          {projection.months_used > 0
            ? `${projection.months_used} meses usados para el cálculo`
            : "Escenario definido por ti"}
        </p>
      </CardHeader>
      {!projection.available ? (
        <p className="text-sm text-muted-foreground">
          Necesitas al menos 3 meses de datos para este indicador.
        </p>
      ) : (
        <dl className="grid grid-cols-2 gap-3 text-sm lg:grid-cols-4">
          <div className="flex flex-col">
            <dt className="text-xs text-muted-foreground">Ahorro mensual</dt>
            <dd className="font-medium tabular-nums text-foreground">
              {formatMoney(projection.monthly_savings)}
            </dd>
          </div>
          <div className="flex flex-col">
            <dt className="text-xs text-muted-foreground">Ahorro a 6 meses</dt>
            <dd className="font-medium tabular-nums text-foreground">
              {formatMoney(projection.summary_6m.cumulative_savings)}
            </dd>
          </div>
          <div className="flex flex-col">
            <dt className="text-xs text-muted-foreground">
              Patrimonio a 6 meses
            </dt>
            <dd className="font-medium tabular-nums text-foreground">
              {formatMoney(projection.summary_6m.net_worth)}
            </dd>
          </div>
          <div className="flex flex-col">
            <dt className="text-xs text-muted-foreground">
              Patrimonio a 12 meses
            </dt>
            <dd className="font-medium tabular-nums text-foreground">
              {formatMoney(projection.summary_12m.net_worth)}
            </dd>
          </div>
        </dl>
      )}
    </Card>
  )
}

function ForecastTab({
  range,
  asOf,
}: {
  range: InsightsRange
  asOf: string
}) {
  const forecast = useForecast({ months: range, asOf })
  const params = useForecastParams()
  const forecastData = forecast.data
  const [scenario, setScenario] =
    React.useState<ForecastScenarioId>("plan")

  const save = async (input: ForecastParamsRequest) => {
    await params.save(input)
    forecast.reload()
  }

  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <div className="grid gap-4 lg:grid-cols-12 lg:gap-6">
        <Card className="gap-4 p-4 lg:col-span-4 lg:p-5">
          <CardHeader className="px-0">
            <CardTitle>Parámetros</CardTitle>
            <p className="text-xs text-muted-foreground">
              Ajusta los supuestos del pronóstico. Los cambios se guardan con el
              botón.
            </p>
          </CardHeader>
          {params.status === "loading" && !params.data ? (
            <div className="flex flex-col gap-3">
              {[0, 1, 2, 3].map((field) => (
                <Skeleton key={field} className="h-16 w-full rounded-lg" />
              ))}
            </div>
          ) : null}
          {params.status === "error" ? (
            <ErrorState
              title="No pudimos cargar los parámetros"
              description={describeDashboardError(params.error)}
              onRetry={params.reload}
            />
          ) : null}
          {params.data ? (
            <ForecastParamsForm
              key={`${params.data.updated_at ?? "default"}-${params.data.is_default}`}
              params={params.data}
              onSave={save}
            />
          ) : null}
        </Card>

        <div className="flex flex-col gap-4 lg:col-span-8">
          {forecastData?.insufficient_history ? (
            <Alert>
              <AlertDescription>
                Necesitas al menos 3 meses de datos para este indicador. Los
                escenarios Histórico y Conservador estarán disponibles cuando
                tengas más historial.
              </AlertDescription>
            </Alert>
          ) : null}

          {forecast.status === "loading" && !forecastData ? (
            <Skeleton className="h-96 w-full rounded-xl" />
          ) : null}
          {forecast.status === "error" ? (
            <ErrorState
              title="No pudimos cargar el pronóstico"
              description={describeDashboardError(forecast.error)}
              onRetry={forecast.reload}
            />
          ) : null}

          {forecastData ? (
            <>
              <Tabs
                value={scenario}
                onValueChange={(value) => {
                  if (
                    value === "plan" ||
                    value === "historical" ||
                    value === "conservative"
                  ) {
                    setScenario(value)
                  }
                }}
              >
                <TabsList aria-label="Escenario del pronóstico">
                  {FORECAST_SCENARIOS.map((item) => (
                    <TabsTrigger key={item.id} value={item.id}>
                      {item.label}
                    </TabsTrigger>
                  ))}
                </TabsList>
                {FORECAST_SCENARIOS.map((item) => (
                  <TabsContent key={item.id} value={item.id} className="mt-3">
                    <ScenarioDetail forecast={forecastData} scenario={item.id} />
                  </TabsContent>
                ))}
              </Tabs>

              <ForecastChart forecast={forecastData} title="Proyección de ahorro" />
            </>
          ) : null}
        </div>
      </div>

      {forecastData ? <ScenarioTable forecast={forecastData} /> : null}

      {forecastData ? (
        <div className="grid gap-4 md:grid-cols-2">
          <Card className="p-4">
            <p className="text-xs text-muted-foreground">Base del pronóstico</p>
            <p className="text-lg font-semibold tabular-nums text-foreground">
              {formatMoney(forecastData.cumulative_net_worth_base)}
            </p>
          </Card>
          <Card className="p-4">
            <p className="text-xs text-muted-foreground">
              Valor volátil del portafolio
            </p>
            <p className="text-lg font-semibold tabular-nums text-foreground">
              {formatMoney(forecastData.volatile_value)}
            </p>
          </Card>
        </div>
      ) : null}
    </div>
  )
}

function InsightsPage({
  initialTab = "savings",
  initialRange = 12,
  asOf,
}: {
  initialTab?: InsightsTab
  initialRange?: InsightsRange
  asOf: string
}) {
  const router = useRouter()
  const [tab, setTab] = React.useState<InsightsTab>(initialTab)
  const [range, setRange] = React.useState<InsightsRange>(initialRange)

  const updateUrl = (nextTab: InsightsTab, nextRange: InsightsRange) => {
    router.replace(`/insights?tab=${nextTab}&range=${nextRange}`)
  }

  const changeTab = (value: string) => {
    if (value !== "savings" && value !== "kpis" && value !== "forecast") {
      return
    }
    setTab(value)
    updateUrl(value, range)
  }

  const changeRange = (nextRange: InsightsRange) => {
    setRange(nextRange)
    updateUrl(tab, nextRange)
  }

  return (
    <div
      data-slot="dashboard-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <PageHeader
        title="Análisis"
        description="Ahorro, indicadores y pronóstico con cada número explicado."
        actions={<RangeToggle range={range} onChange={changeRange} />}
      />

      <Tabs value={tab} onValueChange={changeTab}>
        <TabsList aria-label="Secciones de análisis">
          <TabsTrigger value="savings">Ahorro</TabsTrigger>
          <TabsTrigger value="kpis">Indicadores</TabsTrigger>
          <TabsTrigger value="forecast">Pronóstico</TabsTrigger>
        </TabsList>

        <TabsContent value="savings" className="mt-3">
          {tab === "savings" ? (
            <SavingsTab range={range} asOf={asOf} />
          ) : null}
        </TabsContent>
        <TabsContent value="kpis" className="mt-3">
          {tab === "kpis" ? <KpisTab range={range} asOf={asOf} /> : null}
        </TabsContent>
        <TabsContent value="forecast" className="mt-3">
          {tab === "forecast" ? (
            <ForecastTab range={range} asOf={asOf} />
          ) : null}
        </TabsContent>
      </Tabs>
    </div>
  )
}

export { InsightsPage }
export type { InsightsRange, InsightsTab }
