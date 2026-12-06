"use client"

import * as React from "react"
import { RefreshCw } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { cn } from "cn"

import { refreshPrices } from "../api/client"
import type { RefreshReport } from "../api/types"
import { describePriceError } from "../domain/errors"

type RefreshPricesButtonProps = {
  className?: string
}

type RefreshStatus = {
  kind: "success" | "error"
  message: string
}

function plural(count: number, singular: string, pluralForm: string) {
  return count === 1 ? singular : pluralForm
}

function summarizeRefreshReport(report: RefreshReport): string {
  const parts = [
    `Se ${report.updated === 1 ? "actualizó" : "actualizaron"} ${
      report.updated
    } ${plural(report.updated, "precio", "precios")}.`,
  ]
  if (report.skipped > 0) {
    parts.push(
      `${report.skipped} ${plural(
        report.skipped,
        "ya estaba al día",
        "ya estaban al día"
      )}.`
    )
  }
  if (report.failures.length > 0) {
    parts.push(
      `${report.failures.length} ${plural(
        report.failures.length,
        "falló",
        "fallaron"
      )}.`
    )
  }
  return parts.join(" ")
}

function RefreshPricesButton({ className }: RefreshPricesButtonProps) {
  const [pending, setPending] = React.useState(false)
  const [status, setStatus] = React.useState<RefreshStatus | null>(null)

  const handleRefresh = async () => {
    if (pending) return
    setPending(true)
    setStatus(null)
    try {
      const report = await refreshPrices({ force: true })
      const message = summarizeRefreshReport(report)
      setStatus({ kind: "success", message })
      toast.success("Actualización de precios completada.", {
        description: message,
      })
    } catch (error) {
      const message = describePriceError(error)
      setStatus({ kind: "error", message })
      toast.error("No se pudieron actualizar los precios.", {
        description: message,
      })
    } finally {
      setPending(false)
    }
  }

  return (
    <div className={cn("flex flex-col items-end gap-1", className)}>
      <Button
        type="button"
        variant="outline"
        disabled={pending}
        aria-busy={pending}
        onClick={() => {
          void handleRefresh()
        }}
      >
        {pending ? (
          <Spinner />
        ) : (
          <RefreshCw aria-hidden="true" />
        )}
        Actualizar precios
      </Button>
      {status ? (
        <p
          role={status.kind === "error" ? "alert" : "status"}
          className={cn(
            "max-w-64 text-right text-xs",
            status.kind === "error"
              ? "text-destructive-text"
              : "text-muted-foreground"
          )}
        >
          {status.message}
        </p>
      ) : null}
    </div>
  )
}

export { RefreshPricesButton, summarizeRefreshReport }
export type { RefreshPricesButtonProps }
