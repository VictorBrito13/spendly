"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { CheckCircle2, SearchX, TriangleAlert } from "lucide-react"
import { toast } from "sonner"

import {
  EmptyState,
  ErrorState,
  PageHeader,
} from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"

import {
  cancelImport,
  confirmImport,
  patchImportMapping,
  patchImportRows,
} from "../api/client"
import type {
  ImportBatchDto,
  ImportRowDto,
  PatchMappingInput,
} from "../api/types"
import {
  describeImportError,
  describeRowError,
  isImportNotFound,
} from "../domain/errors"
import {
  clearImportHeaderColumns,
  loadImportHeaderColumns,
} from "../domain/csv"
import {
  missingMappingSummary,
  missingRequiredMappingFields,
  type MappingColumn,
} from "../domain/mapping"
import {
  DATASET_LABELS,
  DATASET_NOUNS,
  NO_CATEGORY,
  canToggleRow,
  isReadOnlyStatus,
} from "../domain/types"
import { ImportConfirmBar } from "./import-confirm-bar"
import { IMPORT_COPY } from "./import-copy"
import { ImportMappingEditor } from "./import-mapping-editor"
import { ImportReviewTable } from "./import-review-table"
import { ImportSummary } from "./import-summary"
import { useCategoryOptions, useImportBatch } from "./use-imports"

type ImportDetailPageProps = {
  id: string
}

function ReviewBreadcrumb() {
  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink asChild>
            <Link href="/imports">Importaciones</Link>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>Revisar</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )
}

function DetailSkeleton() {
  return (
    <div className="flex flex-col gap-4">
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        {Array.from({ length: 4 }).map((_, index) => (
          <Skeleton key={index} className="h-24 rounded-xl" />
        ))}
      </div>
      <Skeleton className="h-48 w-full rounded-xl" />
      <Skeleton className="h-72 w-full rounded-xl" />
    </div>
  )
}

function RejectedRows({ rows }: { rows: ImportRowDto[] }) {
  if (rows.length === 0) return null
  return (
    <Card
      data-slot="import-rejected-rows"
      className="gap-2 border-destructive/20 p-4"
    >
      <h2 className="text-base font-medium text-foreground">
        {IMPORT_COPY.rejectedTitle} ({rows.length})
      </h2>
      <ul className="flex flex-col gap-1 text-sm text-muted-foreground">
        {rows.map((row) => (
          <li key={row.id}>
            Fila {row.row_number} ·{" "}
            {describeRowError(row.error_code) ?? "Requiere revisión."}
          </li>
        ))}
      </ul>
    </Card>
  )
}

function BulkToolbar({
  batch,
  selectedIds,
  categories,
  value,
  onValueChange,
  onApply,
  disabled,
}: {
  batch: ImportBatchDto
  selectedIds: string[]
  categories: ReturnType<typeof useCategoryOptions>["categories"]
  value: string
  onValueChange: (value: string) => void
  onApply: () => void
  disabled: boolean
}) {
  return (
    <Card className="flex flex-wrap items-end gap-3 p-4">
      <div className="flex min-w-48 flex-1 flex-col gap-1.5">
        <label
          htmlFor="bulk-category"
          className="text-sm font-medium text-foreground"
        >
          {IMPORT_COPY.bulkCategoryLabel}
        </label>
        <Select
          value={value}
          onValueChange={onValueChange}
          disabled={disabled}
        >
          <SelectTrigger id="bulk-category" className="w-full max-w-64">
            <SelectValue placeholder={IMPORT_COPY.bulkSelectPlaceholder} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={NO_CATEGORY}>{IMPORT_COPY.bulkNone}</SelectItem>
            {categories.map((category) => (
              <SelectItem key={category.id} value={category.id}>
                {category.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-sm text-muted-foreground">
          {selectedIds.length} {IMPORT_COPY.selectedCount}
        </span>
        <Button
          type="button"
          variant="outline"
          onClick={onApply}
          disabled={
            disabled || selectedIds.length === 0 || value === ""
          }
        >
          {IMPORT_COPY.bulkApply}
        </Button>
      </div>
      <span className="sr-only">
        {DATASET_LABELS[batch.dataset_kind]}
      </span>
    </Card>
  )
}

function ImportDetailPage({ id }: ImportDetailPageProps) {
  const router = useRouter()
  const detail = useImportBatch(id)
  const catalogs = useCategoryOptions()
  const [selectedIds, setSelectedIds] = React.useState<string[]>([])
  const [bulkCategory, setBulkCategory] = React.useState("")
  const [busy, setBusy] = React.useState(false)
  const [savingMapping, setSavingMapping] = React.useState(false)
  const [confirming, setConfirming] = React.useState(false)
  const [actionError, setActionError] = React.useState<string | null>(null)

  const availableColumns = React.useMemo<MappingColumn[]>(() => {
    if (detail.headers.length > 0) {
      return detail.headers.map((header, index) => ({ header, index }))
    }
    return loadImportHeaderColumns(id) ?? []
  }, [detail.headers, id])
  const batch = detail.batch
  const rows = detail.rows
  const readOnly = batch ? isReadOnlyStatus(batch.status) : false
  const isTransactions = batch?.dataset_kind === "transactions"
  const noun = batch ? DATASET_NOUNS[batch.dataset_kind] : "movimientos"

  const missingMapping = batch
    ? missingRequiredMappingFields(batch.dataset_kind, batch.mapping)
    : []
  const mappingComplete = missingMapping.length === 0
  const { stats } = detail
  // Older backends do not send `stats`; fall back to the loaded page so the
  // page still works while the API is mid-deploy.
  const pendingCount =
    stats?.included_rows ??
    rows.filter((row) => canToggleRow(row) && row.include).length
  const newCount =
    stats?.new_rows ?? rows.filter((row) => row.status === "new").length
  const invalidCount =
    batch && batch.status === "confirmed"
      ? batch.rejected_rows
      : stats?.invalid_rows ??
        rows.filter((row) => row.status === "invalid").length
  const rejectedRows = detail.rejectedRows
  const skippedCount =
    stats?.skipped_rows ?? rows.filter((row) => row.status === "skipped").length
  const missingImport = detail.status === "error" && isImportNotFound(detail.error)

  const runRowPatch = async (
    rowIds: string[],
    patch: { category_id?: string | null; include?: boolean }
  ) => {
    if (!batch) return
    setBusy(true)
    setActionError(null)
    try {
      await patchImportRows(batch.id, { row_ids: rowIds, ...patch })
      detail.reload()
    } catch (error) {
      setActionError(describeImportError(error))
    } finally {
      setBusy(false)
    }
  }

  const handleIncludeChange = (row: ImportRowDto, include: boolean) => {
    void runRowPatch([row.id], { include })
  }

  const handleCategoryChange = (
    row: ImportRowDto,
    categoryId: string | null
  ) => {
    void runRowPatch([row.id], { category_id: categoryId })
  }

  const handleBulkApply = () => {
    if (!batch || selectedIds.length === 0 || bulkCategory === "") return
    const categoryId = bulkCategory === NO_CATEGORY ? null : bulkCategory
    setBusy(true)
    setActionError(null)
    patchImportRows(batch.id, {
      row_ids: selectedIds,
      category_id: categoryId,
    })
      .then(() => {
        toast.success(
          `Categoría aplicada a ${selectedIds.length} ${
            selectedIds.length === 1 ? "fila" : "filas"
          }.`
        )
        setSelectedIds([])
        setBulkCategory("")
        detail.reload()
      })
      .catch((error: unknown) => {
        setActionError(describeImportError(error))
      })
      .finally(() => setBusy(false))
  }

  const handleSaveMapping = async (input: PatchMappingInput) => {
    if (!batch) return
    setSavingMapping(true)
    setActionError(null)
    try {
      await patchImportMapping(batch.id, input)
      toast.success(IMPORT_COPY.mappingSaved)
      detail.reload()
    } catch (error) {
      setActionError(describeImportError(error))
      if (
        error instanceof Error &&
        "code" in error &&
        error.code === "invalid_mapping"
      ) {
        detail.reload()
      }
    } finally {
      setSavingMapping(false)
    }
  }

  const handleConfirm = async () => {
    if (!batch) return
    setConfirming(true)
    setActionError(null)
    try {
      await confirmImport(batch.id)
      clearImportHeaderColumns(batch.id)
      toast.success("Importación confirmada.")
      setSelectedIds([])
      setBulkCategory("")
      detail.reload()
    } catch (error) {
      setActionError(describeImportError(error))
    } finally {
      setConfirming(false)
    }
  }

  const handleDiscard = async () => {
    if (!batch) return
    setBusy(true)
    setActionError(null)
    try {
      await cancelImport(batch.id)
      clearImportHeaderColumns(batch.id)
      toast.success(IMPORT_COPY.cancelled)
      router.push("/imports")
    } catch (error) {
      setActionError(describeImportError(error))
      setBusy(false)
    }
  }

  return (
    <div
      data-slot="detail-page-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <ReviewBreadcrumb />

      <PageHeader
        title={IMPORT_COPY.reviewTitle}
        description={
          batch
            ? `${batch.filename} · ${DATASET_LABELS[batch.dataset_kind]}`
            : IMPORT_COPY.reviewDescription
        }
        actions={
          readOnly ? (
            <Button asChild>
              <Link href="/imports">{IMPORT_COPY.newImport}</Link>
            </Button>
          ) : undefined
        }
      />

      {missingImport ? (
        <EmptyState
          icon={<SearchX aria-hidden="true" className="size-5" />}
          title={IMPORT_COPY.notFoundTitle}
          description={IMPORT_COPY.notFoundDescription}
          action={
            <Button asChild>
              <Link href="/imports">{IMPORT_COPY.backToImports}</Link>
            </Button>
          }
        />
      ) : null}

      {detail.status === "error" && !missingImport ? (
        <ErrorState
          title="No pudimos cargar la importación"
          description={describeImportError(detail.error)}
          onRetry={detail.reload}
        />
      ) : null}

      {detail.status === "loading" && !batch ? <DetailSkeleton /> : null}

      {actionError ? (
        <Alert variant="destructive">
          <TriangleAlert aria-hidden="true" />
          <AlertTitle>No se pudo completar la acción</AlertTitle>
          <AlertDescription>{actionError}</AlertDescription>
        </Alert>
      ) : null}

      {batch && !missingImport ? (
        <>
          {batch.status === "confirmed" ? (
            <Alert>
              <CheckCircle2 aria-hidden="true" />
              <AlertTitle>{IMPORT_COPY.confirmedTitle}</AlertTitle>
              <AlertDescription>
                {IMPORT_COPY.confirmedDescription} Se importaron{" "}
                {batch.imported_rows} {noun}
                {skippedCount > 0
                  ? `. ${skippedCount} ${IMPORT_COPY.skippedDuplicates}.`
                  : "."}
                <span className="mt-2 block">
                  <Button asChild size="sm" variant="outline">
                    <Link
                      href={
                        isTransactions ? "/transactions" : "/investments"
                      }
                    >
                      {isTransactions ? "Ver movimientos" : "Ver inversiones"}
                    </Link>
                  </Button>
                </span>
              </AlertDescription>
            </Alert>
          ) : null}

          {batch.status === "cancelled" ? (
            <Alert>
              <AlertTitle>{IMPORT_COPY.cancelledTitle}</AlertTitle>
              <AlertDescription>
                {IMPORT_COPY.cancelledDescription}
                <span className="mt-2 block">
                  <Button asChild size="sm" variant="outline">
                    <Link href="/imports">{IMPORT_COPY.backToImports}</Link>
                  </Button>
                </span>
              </AlertDescription>
            </Alert>
          ) : null}

          <ImportSummary
            newCount={readOnly ? 0 : newCount}
            duplicateCount={batch.duplicate_rows}
            invalidCount={invalidCount}
            importedCount={batch.imported_rows}
          />

          {!mappingComplete ? (
            <Alert variant="destructive">
              <TriangleAlert aria-hidden="true" />
              <AlertTitle>{IMPORT_COPY.missingMappingTitle}</AlertTitle>
              <AlertDescription>
                {missingMappingSummary(batch.dataset_kind, missingMapping)}{" "}
                Corrige el mapeo para poder confirmar la importación.
              </AlertDescription>
            </Alert>
          ) : null}

          {!readOnly ? (
            <ImportMappingEditor
              key={`${batch.header_row}-${JSON.stringify(batch.mapping)}`}
              batch={batch}
              availableColumns={availableColumns}
              saving={savingMapping}
              disabled={busy || confirming}
              onSave={(input) => {
                void handleSaveMapping(input)
              }}
            />
          ) : null}

          {!readOnly && isTransactions && rows.length > 0 ? (
            <BulkToolbar
              batch={batch}
              selectedIds={selectedIds}
              categories={catalogs.categories}
              value={bulkCategory}
              onValueChange={setBulkCategory}
              onApply={handleBulkApply}
              disabled={busy || confirming}
            />
          ) : null}

          {!readOnly ? (
            <ImportReviewTable
              batch={batch}
              rows={rows}
              categories={catalogs.categories}
              readOnly={readOnly}
              busy={busy || confirming}
              selectedIds={selectedIds}
              page={detail.page}
              pageCount={detail.pageCount}
              pageSize={detail.pageSize}
              loadingPage={detail.loadingPage}
              onSelectedChange={setSelectedIds}
              onIncludeChange={handleIncludeChange}
              onCategoryChange={handleCategoryChange}
              onPageChange={(page) => {
                void detail.goToPage(page)
              }}
              onPageSizeChange={detail.setPageSize}
            />
          ) : null}

          {readOnly ? <RejectedRows rows={rejectedRows} /> : null}

          {!readOnly ? (
            <ImportConfirmBar
              pendingCount={pendingCount}
              noun={noun}
              disabled={!mappingComplete || pendingCount === 0}
              confirming={confirming}
              onConfirm={() => {
                void handleConfirm()
              }}
              onDiscard={() => {
                void handleDiscard()
              }}
            />
          ) : null}
        </>
      ) : null}
    </div>
  )
}

export { ImportDetailPage }
