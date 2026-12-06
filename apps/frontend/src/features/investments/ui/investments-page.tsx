"use client"

import * as React from "react"
import Link from "next/link"
import { Plus } from "lucide-react"

import { ErrorState, PageHeader } from "@/components/molecules"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"

import { describeInvestmentError } from "../domain/errors"
import { formatDate } from "../domain/format"
import { HoldingsTable, type HoldingsView } from "./holdings-table"
import { OperationsList } from "./operations-list"
import { PortfolioSummary } from "./portfolio-summary"
import {
  useCustodianPortfolio,
  useInvestmentCatalogs,
  useOperations,
  usePortfolio,
} from "./use-investments"

const NEW_OPERATION_HREF = "/investments/new"

function InvestmentsDashboard({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <div
      data-slot="dashboard-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      {children}
    </div>
  )
}

function SummarySkeleton() {
  return (
    <div className="flex flex-col gap-4">
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-5 lg:gap-4">
        {[0, 1, 2, 3, 4].map((card) => (
          <Skeleton key={card} className="h-24 w-full rounded-xl" />
        ))}
      </div>
      <Skeleton className="h-28 w-full rounded-xl" />
      <Skeleton className="h-20 w-full rounded-xl" />
    </div>
  )
}

function InvestmentsPage() {
  const portfolio = usePortfolio("MXN")
  const custodianPortfolio = useCustodianPortfolio()
  const operations = useOperations()
  const catalogs = useInvestmentCatalogs()
  const [tab, setTab] = React.useState("positions")
  const [view, setView] = React.useState<HoldingsView>("asset")

  const reloadAll = React.useCallback(() => {
    portfolio.reload()
    custodianPortfolio.reload()
    operations.reload()
    catalogs.reload()
  }, [portfolio, custodianPortfolio, operations, catalogs])

  const assets = catalogs.data?.assets ?? []
  const custodians = catalogs.data?.custodians ?? []

  return (
    <InvestmentsDashboard>
      <PageHeader
        title="Inversiones"
        description={
          portfolio.data
            ? `Al ${formatDate(portfolio.data.as_of)}`
            : "Tu portafolio, posiciones y operaciones."
        }
        actions={
          <Button asChild>
            <Link href={NEW_OPERATION_HREF}>
              <Plus aria-hidden="true" />
              Nueva operación
            </Link>
          </Button>
        }
      />

      {portfolio.status === "loading" && !portfolio.data ? (
        <SummarySkeleton />
      ) : null}

      {portfolio.status === "error" ? (
        <ErrorState
          title="No pudimos cargar tu portafolio"
          description={describeInvestmentError(portfolio.error)}
          onRetry={reloadAll}
        />
      ) : null}

      {portfolio.data ? <PortfolioSummary portfolio={portfolio.data} /> : null}

      <Tabs value={tab} onValueChange={setTab}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <TabsList aria-label="Vista de inversiones">
            <TabsTrigger value="positions">Posiciones</TabsTrigger>
            <TabsTrigger value="operations">Operaciones</TabsTrigger>
          </TabsList>

          {tab === "positions" ? (
            <ToggleGroup
              type="single"
              value={view}
              onValueChange={(value) => {
                if (value === "asset" || value === "custodian") setView(value)
              }}
              variant="outline"
              size="sm"
              aria-label="Agrupar posiciones"
            >
              <ToggleGroupItem value="asset" aria-label="Por activo">
                Por activo
              </ToggleGroupItem>
              <ToggleGroupItem value="custodian" aria-label="Por custodio">
                Por custodio
              </ToggleGroupItem>
            </ToggleGroup>
          ) : null}
        </div>

        <TabsContent value="positions" className="mt-3">
          {portfolio.data ? (
            <HoldingsTable
              view={view}
              portfolio={portfolio.data}
              custodianPortfolio={custodianPortfolio.data}
              custodianStatus={custodianPortfolio.status}
              custodianError={custodianPortfolio.error}
              onRetryCustodians={custodianPortfolio.reload}
              newOperationHref={NEW_OPERATION_HREF}
            />
          ) : (
            <Card className="p-4">
              <Skeleton className="h-28 w-full" />
            </Card>
          )}
        </TabsContent>

        <TabsContent value="operations" className="mt-3">
          <OperationsList
            operations={operations.data ?? []}
            assets={assets}
            custodians={custodians}
            status={operations.status}
            error={operations.error}
            onRetry={operations.reload}
            newOperationHref={NEW_OPERATION_HREF}
          />
        </TabsContent>
      </Tabs>
    </InvestmentsDashboard>
  )
}

export { InvestmentsPage }
