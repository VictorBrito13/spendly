"use client"

import * as React from "react"
import { TriangleAlert } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Spinner } from "@/components/ui/spinner"

import type { ImportBatchDto } from "../api/types"
import type { PatchMappingInput } from "../api/types"
import { describeMappingWarning } from "../domain/errors"
import {
  MAPPING_FIELD_HINTS,
  MAPPING_FIELD_LABELS,
  duplicateMappingHeaders,
  formatConfidence,
  mappingColumnByHeader,
  mappingFieldsFor,
  missingMappingSummary,
  missingRequiredMappingFields,
  type HeaderMapping,
  type MappingColumn,
} from "../domain/mapping"
import { UNASSIGNED_COLUMN } from "../domain/types"
import { IMPORT_COPY } from "./import-copy"

type ImportMappingEditorProps = {
  batch: ImportBatchDto
  availableColumns?: MappingColumn[]
  saving: boolean
  disabled?: boolean
  onSave: (input: PatchMappingInput) => void
}

function mappingFromSelection(
  fieldHeaders: Record<string, string>,
  columns: ReturnType<typeof mappingColumnByHeader>
): HeaderMapping {
  const mapping: HeaderMapping = {}
  for (const [field, header] of Object.entries(fieldHeaders)) {
    if (!header || header === UNASSIGNED_COLUMN) continue
    const column = columns.get(header)
    if (!column) continue
    mapping[field] = column
  }
  return mapping
}

function ImportMappingEditor({
  batch,
  availableColumns = [],
  saving,
  disabled = false,
  onSave,
}: ImportMappingEditorProps) {
  const fields = mappingFieldsFor(batch.dataset_kind)
  const columns = React.useMemo(() => {
    const merged = mappingColumnByHeader(batch.mapping)
    for (const column of availableColumns) {
      if (column.header) merged.set(column.header, column)
    }
    return merged
  }, [availableColumns, batch.mapping])
  const availableHeaders = React.useMemo(
    () =>
      Array.from(columns.values())
        .filter((column) => column.header.trim() !== "")
        .sort((left, right) => left.index - right.index)
        .map((column) => column.header)
        .filter((header, index, list) => list.indexOf(header) === index),
    [columns]
  )

  const [fieldHeaders, setFieldHeaders] = React.useState<
    Record<string, string>
  >(() => {
    const initial: Record<string, string> = {}
    for (const field of fields) {
      initial[field] = batch.mapping[field]?.header ?? UNASSIGNED_COLUMN
    }
    return initial
  })
  const [headerRow, setHeaderRow] = React.useState(String(batch.header_row))
  const [formError, setFormError] = React.useState<string | null>(null)

  const mapping = React.useMemo(
    () => mappingFromSelection(fieldHeaders, columns),
    [fieldHeaders, columns]
  )
  const missing = missingRequiredMappingFields(batch.dataset_kind, mapping)
  const duplicates = duplicateMappingHeaders(mapping)
  const parsedHeaderRow = Number.parseInt(headerRow, 10)
  const headerRowValid =
    Number.isInteger(parsedHeaderRow) && parsedHeaderRow >= 1
  const canSave =
    !disabled &&
    !saving &&
    missing.length === 0 &&
    duplicates.length === 0 &&
    headerRowValid

  const handleSave = () => {
    if (!canSave) {
      setFormError(
        missing.length > 0
          ? missingMappingSummary(batch.dataset_kind, missing)
          : duplicates.length > 0
            ? "Cada columna solo puede usarse una vez."
            : "Revisa la fila de encabezados."
      )
      return
    }
    setFormError(null)
    const payload: PatchMappingInput = {
      header_row: parsedHeaderRow,
      mapping: {},
    }
    for (const [field, column] of Object.entries(mapping)) {
      payload.mapping[field] = {
        header: column.header,
        index: column.index,
        confidence: column.confidence ?? null,
      }
    }
    onSave(payload)
  }

  return (
    <Card data-slot="import-mapping-editor" className="gap-4">
      <CardHeader>
        <CardTitle>{IMPORT_COPY.mappingTitle}</CardTitle>
        <CardDescription>{IMPORT_COPY.mappingDescription}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <div className="flex flex-col gap-1.5 sm:max-w-40">
          <label
            htmlFor="import-header-row"
            className="text-sm font-medium text-foreground"
          >
            {IMPORT_COPY.headerRowLabel}
          </label>
          <Input
            id="import-header-row"
            type="number"
            min={1}
            inputMode="numeric"
            value={headerRow}
            disabled={disabled || saving}
            onChange={(event) => setHeaderRow(event.target.value)}
          />
        </div>

        <div className="grid gap-3 md:grid-cols-2">
          {fields.map((field) => {
            const selected = fieldHeaders[field] ?? UNASSIGNED_COLUMN
            const column = columns.get(selected)
            const confidence = formatConfidence(column?.confidence)
            return (
              <Field key={field} data-field={field}>
                <FieldLabel htmlFor={`mapping-${field}`}>
                  {MAPPING_FIELD_LABELS[field] ?? field}
                  {confidence ? (
                    <Badge variant="secondary">Confianza {confidence}</Badge>
                  ) : null}
                </FieldLabel>
                <Select
                  value={selected}
                  onValueChange={(value) =>
                    setFieldHeaders((current) => ({
                      ...current,
                      [field]: value,
                    }))
                  }
                  disabled={disabled || saving}
                >
                  <SelectTrigger
                    id={`mapping-${field}`}
                    aria-label={MAPPING_FIELD_LABELS[field] ?? field}
                    className="w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value={UNASSIGNED_COLUMN}>
                      Sin asignar
                    </SelectItem>
                    {availableHeaders.map((header) => (
                      <SelectItem key={header} value={header}>
                        {header}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <FieldDescription>
                  {MAPPING_FIELD_HINTS[field] ?? ""}
                </FieldDescription>
              </Field>
            )
          })}
        </div>

        {batch.mapping_warnings.length > 0 ? (
          <div
            role="alert"
            className="flex items-start gap-2 rounded-lg border border-warning/30 bg-warning-subtle p-3 text-sm text-warning-text"
          >
            <TriangleAlert aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
            <ul className="flex list-disc flex-col gap-1 pl-4">
              {batch.mapping_warnings.map((warning) => (
                <li key={`${warning.code}-${warning.detail}`}>
                  {describeMappingWarning(warning.code)}
                </li>
              ))}
            </ul>
          </div>
        ) : null}

        {missing.length > 0 ? (
          <div
            role="alert"
            className="rounded-lg border border-destructive/20 bg-destructive-subtle p-3 text-sm text-destructive-text"
          >
            <p className="font-medium">{IMPORT_COPY.missingMappingTitle}</p>
            <p>{missingMappingSummary(batch.dataset_kind, missing)}</p>
          </div>
        ) : null}

        {duplicates.length > 0 ? (
          <div
            role="alert"
            className="rounded-lg border border-destructive/20 bg-destructive-subtle p-3 text-sm text-destructive-text"
          >
            Cada columna solo puede usarse una vez: {duplicates.join(", ")}.
          </div>
        ) : null}

        {formError ? (
          <div role="alert" className="text-sm text-destructive">
            {formError}
          </div>
        ) : null}

        <div>
          <Button
            type="button"
            variant="outline"
            onClick={handleSave}
            disabled={!canSave}
          >
            {saving ? <Spinner aria-hidden="true" /> : null}
            {saving ? IMPORT_COPY.savingMapping : IMPORT_COPY.saveMapping}
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

export { ImportMappingEditor }
