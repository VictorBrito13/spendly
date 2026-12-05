"use client"

import * as React from "react"
import { FileSpreadsheet } from "lucide-react"

import { FileDropzone } from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Spinner } from "@/components/ui/spinner"

import { validateFileSelection } from "../domain/schemas"
import {
  DATASET_KINDS,
  DATASET_LABELS,
  IMPORT_SOURCE_KINDS,
  IMPORT_SOURCE_LABELS,
  type DatasetKind,
  type ImportSourceKind,
} from "../domain/types"
import { IMPORT_COPY } from "./import-copy"

type ImportUploaderProps = {
  uploading: boolean
  error: string | null
  onUpload: (
    file: File,
    datasetKind: DatasetKind,
    sourceKind: ImportSourceKind
  ) => void
}

function ImportUploader({
  uploading,
  error,
  onUpload,
}: ImportUploaderProps) {
  const [datasetKind, setDatasetKind] =
    React.useState<DatasetKind>("transactions")
  const [sourceKind, setSourceKind] =
    React.useState<ImportSourceKind>("source_csv")
  const [fileError, setFileError] = React.useState<string | null>(null)
  const [filename, setFilename] = React.useState<string | null>(null)

  const handleFiles = (files: FileList) => {
    const file = files[0]
    if (!file) return
    const validation = validateFileSelection(file)
    if (validation) {
      setFileError(validation)
      setFilename(null)
      return
    }
    setFileError(null)
    setFilename(file.name)
    onUpload(file, datasetKind, sourceKind)
  }

  const message = fileError ?? error

  return (
    <Card data-slot="import-uploader" className="gap-4">
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <FileSpreadsheet aria-hidden="true" className="size-4" />
          {IMPORT_COPY.uploaderTitle}
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <label
              htmlFor="import-dataset"
              className="text-sm font-medium text-foreground"
            >
              {IMPORT_COPY.datasetLabel}
            </label>
            <Select
              value={datasetKind}
              onValueChange={(value) => setDatasetKind(value as DatasetKind)}
              disabled={uploading}
            >
              <SelectTrigger id="import-dataset" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {DATASET_KINDS.map((kind) => (
                  <SelectItem key={kind} value={kind}>
                    {DATASET_LABELS[kind]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <div className="flex flex-col gap-1.5">
            <label
              htmlFor="import-source"
              className="text-sm font-medium text-foreground"
            >
              {IMPORT_COPY.sourceLabel}
            </label>
            <Select
              value={sourceKind}
              onValueChange={(value) =>
                setSourceKind(value as ImportSourceKind)
              }
              disabled={uploading}
            >
              <SelectTrigger id="import-source" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {IMPORT_SOURCE_KINDS.map((kind) => (
                  <SelectItem key={kind} value={kind}>
                    {IMPORT_SOURCE_LABELS[kind]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        </div>

        <FileDropzone
          accept=".csv,text/csv"
          onFiles={handleFiles}
          disabled={uploading}
          title={IMPORT_COPY.dropzoneTitle}
          description={IMPORT_COPY.dropzoneDescription}
        />

        <div className="flex flex-col gap-1 text-sm text-muted-foreground">
          <p>{IMPORT_COPY.uploaderGuidance}</p>
          <p>{IMPORT_COPY.uploaderFormat}</p>
          <p>{IMPORT_COPY.uploaderPrivacy}</p>
        </div>

        <div aria-live="polite" className="min-h-0">
          {uploading ? (
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <Spinner aria-label={IMPORT_COPY.parsing} />
              <span>
                {IMPORT_COPY.parsing}
                {filename ? ` ${filename}` : ""}
              </span>
            </div>
          ) : null}
        </div>

        {message ? (
          <Alert variant="destructive">
            <AlertTitle>{IMPORT_COPY.uploadErrorTitle}</AlertTitle>
            <AlertDescription>{message}</AlertDescription>
          </Alert>
        ) : null}
      </CardContent>
    </Card>
  )
}

export { ImportUploader }
