"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { ArrowLeft } from "lucide-react"

import { ErrorState, PageHeader } from "@/components/molecules"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import {
  Field,
  FieldLabel,
} from "@/components/ui/field"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"

import { describeInvestmentError } from "../domain/errors"
import {
  CREATE_MODES,
  CREATE_MODE_LABELS,
  isCreateMode,
  type CreateMode,
} from "../domain/investment"
import { ConversionForm } from "./conversion-form"
import { InvestmentOpForm } from "./investment-op-form"
import { useInvestmentCatalogs } from "./use-investments"

function NewInvestmentPage() {
  const router = useRouter()
  const catalogs = useInvestmentCatalogs()
  const [mode, setMode] = React.useState<CreateMode>("buy")

  const goToList = () => {
    router.push("/investments")
  }

  return (
    <div
      data-slot="form-page-template"
      className="mx-auto flex w-full max-w-2xl flex-col gap-4 lg:gap-6"
    >
      <PageHeader
        title="Nueva operación"
        description="Registra una compra, venta, transferencia, ajuste o conversión."
        actions={
          <Button asChild variant="outline">
            <Link href="/investments">
              <ArrowLeft aria-hidden="true" />
              Atrás
            </Link>
          </Button>
        }
      />

      {catalogs.status === "loading" && !catalogs.data ? (
        <div className="flex flex-col gap-4">
          <Skeleton className="h-20 w-full rounded-xl" />
          <Skeleton className="h-96 w-full rounded-xl" />
        </div>
      ) : null}

      {catalogs.status === "error" ? (
        <ErrorState
          title="No pudimos cargar los catálogos"
          description={describeInvestmentError(catalogs.error)}
          onRetry={catalogs.reload}
        />
      ) : null}

      {catalogs.data ? (
        <div className="flex w-full flex-col gap-4">
          <Card className="p-4">
            <Field>
              <FieldLabel htmlFor="investment-mode">
                Tipo de operación
              </FieldLabel>
              <Select
                value={mode}
                onValueChange={(value) => {
                  if (isCreateMode(value)) setMode(value)
                }}
              >
                <SelectTrigger
                  id="investment-mode"
                  aria-label="Tipo de operación"
                  className="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {CREATE_MODES.map((option) => (
                    <SelectItem key={option} value={option}>
                      {CREATE_MODE_LABELS[option]}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </Field>
          </Card>

          {mode === "conversion" ? (
            <ConversionForm
              assets={catalogs.data.assets}
              custodians={catalogs.data.custodians}
              onSaved={goToList}
              onCancel={goToList}
            />
          ) : (
            <InvestmentOpForm
              key={mode}
              mode="create"
              initialType={mode}
              assets={catalogs.data.assets}
              custodians={catalogs.data.custodians}
              showTypeSelector={false}
              onSaved={goToList}
              onCancel={goToList}
            />
          )}
        </div>
      ) : null}
    </div>
  )
}

export { NewInvestmentPage }
