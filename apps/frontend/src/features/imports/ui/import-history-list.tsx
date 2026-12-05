"use client"

import * as React from "react"
import Link from "next/link"
import { FileSpreadsheet } from "lucide-react"
import { toast } from "sonner"

import { StatusBadge } from "@/components/atoms"
import { ConfirmDialog, EmptyState } from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useIsMobile } from "@/hooks/use-mobile"

import type { ImportBatchDto } from "../api/types"
import { describeImportError } from "../domain/errors"
import { formatImportDateTime } from "../domain/format"
import {
  DATASET_LABELS,
  IMPORT_STATUS_LABELS,
  IMPORT_STATUS_TONES,
} from "../domain/types"
import { IMPORT_COPY } from "./import-copy"

type ImportHistoryListProps = {
  items: ImportBatchDto[]
  onCancel: (id: string) => Promise<void>
}

function BatchStatus({ batch }: { batch: ImportBatchDto }) {
  return (
    <StatusBadge tone={IMPORT_STATUS_TONES[batch.status]}>
      {IMPORT_STATUS_LABELS[batch.status]}
    </StatusBadge>
  )
}

function BatchCounts({ batch }: { batch: ImportBatchDto }) {
  return (
    <span className="text-sm text-muted-foreground">
      {batch.total_rows} filas · {batch.imported_rows} importadas ·{" "}
      {batch.duplicate_rows} duplicadas
      {batch.rejected_rows > 0 ? ` · ${batch.rejected_rows} rechazadas` : ""}
    </span>
  )
}

function ImportHistoryList({ items, onCancel }: ImportHistoryListProps) {
  const isMobile = useIsMobile()
  const [cancelTarget, setCancelTarget] =
    React.useState<ImportBatchDto | null>(null)
  const [cancelling, setCancelling] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)

  if (items.length === 0) {
    return (
      <EmptyState
        icon={<FileSpreadsheet aria-hidden="true" className="size-5" />}
        title={IMPORT_COPY.emptyTitle}
        description={IMPORT_COPY.emptyDescription}
      />
    )
  }

  const handleCancel = async () => {
    if (!cancelTarget) return
    setCancelling(true)
    setError(null)
    try {
      await onCancel(cancelTarget.id)
      toast.success(IMPORT_COPY.cancelled)
      setCancelTarget(null)
    } catch (cancelError) {
      setError(describeImportError(cancelError))
      setCancelTarget(null)
    } finally {
      setCancelling(false)
    }
  }

  return (
    <div className="flex flex-col gap-3">
      {error ? (
        <Alert variant="destructive">
          <AlertTitle>No se pudo descartar la importación</AlertTitle>
          <AlertDescription>{error}</AlertDescription>
        </Alert>
      ) : null}

      {isMobile ? (
        <div className="flex flex-col gap-3">
          {items.map((batch) => (
            <Card key={batch.id} className="gap-2 p-4">
              <div className="flex items-start justify-between gap-2">
                <div className="flex min-w-0 flex-col gap-1">
                  <Link
                    href={`/imports/${batch.id}`}
                    className="truncate font-medium text-foreground hover:underline"
                  >
                    {batch.filename}
                  </Link>
                  <span className="text-xs text-muted-foreground">
                    {DATASET_LABELS[batch.dataset_kind]} ·{" "}
                    {formatImportDateTime(batch.created_at)}
                  </span>
                </div>
                <BatchStatus batch={batch} />
              </div>
              <BatchCounts batch={batch} />
              <div className="flex items-center gap-2 pt-1">
                <Button asChild size="sm" variant="outline">
                  <Link href={`/imports/${batch.id}`}>
                    {IMPORT_COPY.open}
                  </Link>
                </Button>
                {batch.status === "pending_review" ? (
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    onClick={() => setCancelTarget(batch)}
                  >
                    {IMPORT_COPY.discard}
                  </Button>
                ) : null}
              </div>
            </Card>
          ))}
        </div>
      ) : (
        <Card className="overflow-hidden p-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Archivo</TableHead>
                <TableHead>Tipo</TableHead>
                <TableHead>Fecha</TableHead>
                <TableHead>Estado</TableHead>
                <TableHead>Totales</TableHead>
                <TableHead className="text-right">Acciones</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {items.map((batch) => (
                <TableRow key={batch.id}>
                  <TableCell className="max-w-64">
                    <Link
                      href={`/imports/${batch.id}`}
                      className="block truncate font-medium text-foreground hover:underline"
                    >
                      {batch.filename}
                    </Link>
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {DATASET_LABELS[batch.dataset_kind]}
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-muted-foreground">
                    {formatImportDateTime(batch.created_at)}
                  </TableCell>
                  <TableCell>
                    <BatchStatus batch={batch} />
                  </TableCell>
                  <TableCell>
                    <BatchCounts batch={batch} />
                  </TableCell>
                  <TableCell>
                    <div className="flex justify-end gap-2">
                      <Button asChild size="sm" variant="outline">
                        <Link href={`/imports/${batch.id}`}>
                          {IMPORT_COPY.open}
                        </Link>
                      </Button>
                      {batch.status === "pending_review" ? (
                        <Button
                          type="button"
                          size="sm"
                          variant="ghost"
                          onClick={() => setCancelTarget(batch)}
                        >
                          {IMPORT_COPY.discard}
                        </Button>
                      ) : null}
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}

      <ConfirmDialog
        open={cancelTarget !== null}
        onOpenChange={(open) => {
          if (!open) setCancelTarget(null)
        }}
        title={IMPORT_COPY.discardTitle}
        description={IMPORT_COPY.discardDescription}
        confirmLabel={IMPORT_COPY.discardConfirm}
        destructive
        onConfirm={() => {
          if (!cancelling) void handleCancel()
        }}
      />
    </div>
  )
}

export { ImportHistoryList }
