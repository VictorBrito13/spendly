"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { toast } from "sonner"

import { ErrorState, PageHeader } from "@/components/molecules"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"

import { cancelImport, uploadImport } from "../api/client"
import {
  clearImportHeaderColumns,
  headerColumnsAt,
  readImportHeaderRows,
  saveImportHeaderColumns,
} from "../domain/csv"
import { describeImportError } from "../domain/errors"
import type { DatasetKind, ImportSourceKind } from "../domain/types"
import { IMPORT_COPY } from "./import-copy"
import { ImportHistoryList } from "./import-history-list"
import { ImportUploader } from "./import-uploader"
import { useImportHistory } from "./use-imports"

function HistorySkeleton() {
  return (
    <Card className="flex flex-col gap-3 p-4">
      {Array.from({ length: 4 }).map((_, index) => (
        <div key={index} className="flex items-center gap-4">
          <Skeleton className="h-4 w-1/3" />
          <Skeleton className="h-4 w-20" />
          <Skeleton className="ml-auto h-4 w-24" />
        </div>
      ))}
    </Card>
  )
}

function ImportsPage() {
  const router = useRouter()
  const history = useImportHistory()
  const [uploading, setUploading] = React.useState(false)
  const [uploadError, setUploadError] = React.useState<string | null>(null)

  const handleUpload = async (
    file: File,
    datasetKind: DatasetKind,
    sourceKind: ImportSourceKind
  ) => {
    setUploading(true)
    setUploadError(null)
    const headerRows = readImportHeaderRows(file).catch(() => [] as string[][])
    try {
      const batch = await uploadImport(file, datasetKind, sourceKind)
      const rows = await headerRows
      saveImportHeaderColumns(
        batch.id,
        headerColumnsAt(rows, batch.header_row)
      )
      toast.success(IMPORT_COPY.uploaded)
      router.push(`/imports/${batch.id}`)
    } catch (error) {
      setUploadError(describeImportError(error))
    } finally {
      setUploading(false)
    }
  }

  const handleCancel = async (id: string) => {
    await cancelImport(id)
    clearImportHeaderColumns(id)
    history.reload()
  }

  return (
    <div
      data-slot="list-page-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <PageHeader
        title={IMPORT_COPY.listTitle}
        description={IMPORT_COPY.listDescription}
      />

      <ImportUploader
        uploading={uploading}
        error={uploadError}
        onUpload={(file, datasetKind, sourceKind) => {
          void handleUpload(file, datasetKind, sourceKind)
        }}
      />

      <section className="flex flex-col gap-3">
        <h2 className="text-base font-semibold text-foreground">
          {IMPORT_COPY.historyTitle}
        </h2>

        {history.status === "loading" ? <HistorySkeleton /> : null}

        {history.status === "error" ? (
          <ErrorState
            title={IMPORT_COPY.historyErrorTitle}
            description={describeImportError(history.error)}
            onRetry={history.reload}
          />
        ) : null}

        {history.status === "success" ? (
          <ImportHistoryList items={history.items} onCancel={handleCancel} />
        ) : null}
      </section>
    </div>
  )
}

export { ImportsPage }
