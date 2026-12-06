"use client"

import * as React from "react"

import { MoneyText, StatusBadge } from "@/components/atoms"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Checkbox } from "@/components/ui/checkbox"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useIsMobile } from "@/hooks/use-mobile"

import type { CatalogOption, ImportBatchDto, ImportRowDto } from "../api/types"
import { describeRowError } from "../domain/errors"
import { decimalValue, formatImportDate, formatQuantity } from "../domain/format"
import {
  IMPORT_ROW_STATUS_LABELS,
  IMPORT_PAGE_SIZE_OPTIONS,
  INVESTMENT_TYPE_LABELS,
  NO_CATEGORY,
  ROW_STATUS_TONES,
  TRANSACTION_TYPE_LABELS,
  canToggleRow,
} from "../domain/types"
import { IMPORT_COPY } from "./import-copy"

type ImportReviewTableProps = {
  batch: ImportBatchDto
  rows: ImportRowDto[]
  categories: CatalogOption[]
  readOnly: boolean
  busy: boolean
  selectedIds: string[]
  page: number
  pageCount: number
  pageSize: number
  loadingPage: boolean
  onSelectedChange: (ids: string[]) => void
  onIncludeChange: (row: ImportRowDto, include: boolean) => void
  onCategoryChange: (row: ImportRowDto, categoryId: string | null) => void
  onPageChange: (page: number) => void
  onPageSizeChange: (size: number) => void
}

function rowNote(row: ImportRowDto) {
  if (row.kind === "investment") {
    return row.asset_symbol ?? "Activo"
  }
  return (
    row.note?.trim() ||
    TRANSACTION_TYPE_LABELS[row.transaction_type ?? ""] ||
    "Sin nota"
  )
}

function rowDetail(row: ImportRowDto) {
  if (row.kind === "investment") {
    return (
      INVESTMENT_TYPE_LABELS[row.op_type ?? ""] ??
      row.op_type ??
      "Operación"
    )
  }
  return TRANSACTION_TYPE_LABELS[row.transaction_type ?? ""] ?? "Movimiento"
}

function RowAmount({ row }: { row: ImportRowDto }) {
  if (row.kind === "investment") {
    return (
      <span className="font-medium tabular-nums text-foreground">
        {formatQuantity(row.quantity)} {row.asset_symbol ?? ""}
      </span>
    )
  }

  const kind =
    row.transaction_type === "income"
      ? "in"
      : row.transaction_type === "transfer"
        ? "transfer"
        : "out"

  return (
    <MoneyText
      value={decimalValue(row.amount)}
      kind={kind}
      currency={row.currency ?? "MXN"}
    />
  )
}

function RowError({ row }: { row: ImportRowDto }) {
  const message = describeRowError(row.error_code)
  if (!message) return null
  return <span className="text-xs text-destructive-text">{message}</span>
}

function CategorySelect({
  row,
  categories,
  disabled,
  onChange,
}: {
  row: ImportRowDto
  categories: CatalogOption[]
  disabled: boolean
  onChange: (categoryId: string | null) => void
}) {
  return (
    <Select
      value={row.category_id ?? NO_CATEGORY}
      onValueChange={(value) =>
        onChange(value === NO_CATEGORY ? null : value)
      }
      disabled={disabled}
    >
      <SelectTrigger
        size="sm"
        aria-label={`Categoría de la fila ${row.row_number}`}
        className="max-w-40"
      >
        <SelectValue />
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
  )
}

function ImportTablePagination({
  page,
  pageCount,
  pageSize,
  loading,
  onPageChange,
  onPageSizeChange,
}: {
  page: number
  pageCount: number
  pageSize: number
  loading: boolean
  onPageChange: (page: number) => void
  onPageSizeChange: (size: number) => void
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <span>{IMPORT_COPY.rowsPerPage}</span>
        <Select
          value={String(pageSize)}
          onValueChange={(value) => onPageSizeChange(Number(value))}
          disabled={loading}
        >
          <SelectTrigger
            size="sm"
            aria-label={IMPORT_COPY.rowsPerPage}
            className="w-20"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {IMPORT_PAGE_SIZE_OPTIONS.map((option) => (
              <SelectItem key={option} value={String(option)}>
                {option}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="flex items-center gap-2">
        <span className="text-sm text-muted-foreground" aria-live="polite">
          {IMPORT_COPY.page} {page} {IMPORT_COPY.of} {pageCount}
        </span>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={loading || page <= 1}
          onClick={() => onPageChange(page - 1)}
        >
          {IMPORT_COPY.previousPage}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={loading || page >= pageCount}
          onClick={() => onPageChange(page + 1)}
        >
          {IMPORT_COPY.nextPage}
        </Button>
      </div>
    </div>
  )
}

function ImportReviewTable({
  batch,
  rows,
  categories,
  readOnly,
  busy,
  selectedIds,
  page,
  pageCount,
  pageSize,
  loadingPage,
  onSelectedChange,
  onIncludeChange,
  onCategoryChange,
  onPageChange,
  onPageSizeChange,
}: ImportReviewTableProps) {
  const isMobile = useIsMobile()
  const isTransactions = batch.dataset_kind === "transactions"
  const selectableRows = rows.filter(canToggleRow)
  const allSelected =
    selectableRows.length > 0 &&
    selectableRows.every((row) => selectedIds.includes(row.id))
  const someSelected = selectableRows.some((row) =>
    selectedIds.includes(row.id)
  )

  const toggleAll = () => {
    onSelectedChange(allSelected ? [] : selectableRows.map((row) => row.id))
  }

  const toggleRow = (row: ImportRowDto) => {
    if (!canToggleRow(row)) return
    onSelectedChange(
      selectedIds.includes(row.id)
        ? selectedIds.filter((id) => id !== row.id)
        : [...selectedIds, row.id]
    )
  }

  if (rows.length === 0) {
    return (
      <Card className="p-6 text-sm text-muted-foreground">
        {IMPORT_COPY.noRowsDescription}
      </Card>
    )
  }

  if (isMobile) {
    return (
      <div className="flex flex-col gap-3">
        {rows.map((row) => {
          const disabled = readOnly || !canToggleRow(row) || busy
          return (
            <Card key={row.id} className="gap-2 p-4">
              <div className="flex items-start gap-3">
                <Checkbox
                  checked={selectedIds.includes(row.id)}
                  disabled={disabled}
                  aria-label={`Seleccionar fila ${row.row_number}`}
                  onCheckedChange={() => toggleRow(row)}
                />
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                  <div className="flex items-start justify-between gap-2">
                    <span className="font-medium text-foreground">
                      {rowNote(row)}
                    </span>
                    <StatusBadge tone={ROW_STATUS_TONES[row.status]}>
                      {IMPORT_ROW_STATUS_LABELS[row.status]}
                    </StatusBadge>
                  </div>
                  <span className="text-xs text-muted-foreground">
                    {formatImportDate(row.date)} · {rowDetail(row)}
                  </span>
                  <RowAmount row={row} />
                  {isTransactions ? (
                    <CategorySelect
                      row={row}
                      categories={categories}
                      disabled={readOnly || busy}
                      onChange={(categoryId) =>
                        onCategoryChange(row, categoryId)
                      }
                    />
                  ) : null}
                  <RowError row={row} />
                </div>
                <Checkbox
                  checked={row.include}
                  disabled={readOnly || busy || !canToggleRow(row)}
                  aria-label={`Incluir fila ${row.row_number}`}
                  onCheckedChange={(checked) =>
                    onIncludeChange(row, checked === true)
                  }
                />
              </div>
            </Card>
          )
        })}
        <ImportTablePagination
          page={page}
          pageCount={pageCount}
          pageSize={pageSize}
          loading={busy || loadingPage}
          onPageChange={onPageChange}
          onPageSizeChange={onPageSizeChange}
        />
      </div>
    )
  }

  return (
    <div className="flex flex-col gap-3">
      <Card className="overflow-hidden p-0">
        <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-10">
              <Checkbox
                checked={
                  allSelected ? true : someSelected ? "indeterminate" : false
                }
                disabled={readOnly || busy || selectableRows.length === 0}
                aria-label="Seleccionar todas las filas de esta página"
                onCheckedChange={toggleAll}
              />
            </TableHead>
            <TableHead>Estado</TableHead>
            <TableHead>Fecha</TableHead>
            <TableHead>{isTransactions ? "Nota" : "Activo"}</TableHead>
            <TableHead>Detalle</TableHead>
            <TableHead className="text-right">
              {isTransactions ? "Monto" : "Cantidad"}
            </TableHead>
            {isTransactions ? <TableHead>Categoría</TableHead> : null}
            <TableHead className="w-10">
              <span className="sr-only">Incluir</span>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map((row) => (
            <TableRow key={row.id}>
              <TableCell>
                <Checkbox
                  checked={selectedIds.includes(row.id)}
                  disabled={readOnly || busy || !canToggleRow(row)}
                  aria-label={`Seleccionar fila ${row.row_number}`}
                  onCheckedChange={() => toggleRow(row)}
                />
              </TableCell>
              <TableCell>
                <StatusBadge tone={ROW_STATUS_TONES[row.status]}>
                  {IMPORT_ROW_STATUS_LABELS[row.status]}
                </StatusBadge>
              </TableCell>
              <TableCell className="whitespace-nowrap text-muted-foreground">
                {formatImportDate(row.date)}
              </TableCell>
              <TableCell className="max-w-64 whitespace-normal">
                <div className="flex flex-col gap-1">
                  <span className="font-medium text-foreground">
                    {rowNote(row)}
                  </span>
                  <RowError row={row} />
                </div>
              </TableCell>
              <TableCell className="whitespace-nowrap text-muted-foreground">
                {rowDetail(row)}
              </TableCell>
              <TableCell className="text-right">
                <RowAmount row={row} />
              </TableCell>
              {isTransactions ? (
                <TableCell>
                  <CategorySelect
                    row={row}
                    categories={categories}
                    disabled={readOnly || busy}
                    onChange={(categoryId) =>
                      onCategoryChange(row, categoryId)
                    }
                  />
                </TableCell>
              ) : null}
              <TableCell>
                <Checkbox
                  checked={row.include}
                  disabled={readOnly || busy || !canToggleRow(row)}
                  aria-label={`Incluir fila ${row.row_number}`}
                  onCheckedChange={(checked) =>
                    onIncludeChange(row, checked === true)
                  }
                />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
        </Table>
      </Card>
      <ImportTablePagination
        page={page}
        pageCount={pageCount}
        pageSize={pageSize}
        loading={busy || loadingPage}
        onPageChange={onPageChange}
        onPageSizeChange={onPageSizeChange}
      />
    </div>
  )
}

export { ImportReviewTable }
