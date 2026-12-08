"use client"

import * as React from "react"
import Link from "next/link"
import { Camera, ImagePlus, Loader2, Plus, Trash2 } from "lucide-react"
import { toast } from "sonner"

import { ErrorState, PageHeader } from "@/components/molecules"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { ApiError } from "@/lib/api-client"

import { commitCapture, extractCapture, listCategories } from "../api/client"
import { downscaleImage } from "../domain/downscale"
import {
  isLowConfidence,
  type CaptureDraft,
  type CategoryOption,
  type DraftKind,
  type FieldConfidence,
} from "../domain/types"

const MAX_DRAFTS_PER_COMMIT = 20

type ReviewDraft = {
  key: string
  captureId: string
  kind: DraftKind
  amount: string
  date: string
  merchant: string
  note: string
  categoryId: string
  categoryName: string | null
  confidence: FieldConfidence
  needsReview: boolean
  issues: string[]
  selected: boolean
}

type ExtractionProgress = { done: number; total: number }

function todayIso() {
  return new Date().toISOString().slice(0, 10)
}

function errorMessage(error: unknown) {
  if (error instanceof ApiError) {
    switch (error.code) {
      case "capture_unavailable":
        return "La captura no está configurada en este servidor."
      case "capture_unsupported_media":
        return "Usa una imagen PNG, JPG o WebP."
      case "capture_image_too_large":
        return "La imagen es demasiado grande."
      case "rate_limited":
        return "Hiciste muchos intentos. Espera un momento y vuelve a intentar."
      default:
        return error.detail ?? "No pudimos procesar la imagen."
    }
  }
  return "No pudimos procesar la imagen."
}

function toReviewDraft(captureId: string, draft: CaptureDraft, index: number): ReviewDraft {
  return {
    key: `${captureId}-${index}`,
    captureId,
    kind: draft.type,
    amount: draft.amount ?? "",
    date: draft.date ?? todayIso(),
    merchant: draft.merchant ?? "",
    note: draft.note ?? "",
    categoryId: draft.category_id ?? "",
    categoryName: draft.category_name,
    confidence: draft.confidence,
    needsReview: draft.needs_review,
    issues: draft.issues,
    selected: true,
  }
}

function chunk<T>(items: T[], size: number): T[][] {
  const groups: T[][] = []
  for (let index = 0; index < items.length; index += size) {
    groups.push(items.slice(index, index + size))
  }
  return groups
}

export function CapturePage() {
  const cameraInput = React.useRef<HTMLInputElement>(null)
  const galleryInput = React.useRef<HTMLInputElement>(null)

  const [drafts, setDrafts] = React.useState<ReviewDraft[]>([])
  const [categories, setCategories] = React.useState<CategoryOption[]>([])
  const [extracting, setExtracting] = React.useState<ExtractionProgress | null>(
    null
  )
  const [saving, setSaving] = React.useState(false)
  const [error, setError] = React.useState<unknown>(null)
  const [dragging, setDragging] = React.useState(false)

  React.useEffect(() => {
    const controller = new AbortController()
    listCategories(controller.signal)
      .then((result) => setCategories(result.items))
      .catch(() => setCategories([]))
    return () => controller.abort()
  }, [])

  const handleFiles = async (files: FileList | File[] | null | undefined) => {
    const list = Array.from(files ?? []).filter((file) =>
      file.type.startsWith("image/")
    )
    if (list.length === 0) return

    setError(null)
    setExtracting({ done: 0, total: list.length })

    for (const [index, file] of list.entries()) {
      try {
        const prepared = await downscaleImage(file)
        const result = await extractCapture(prepared)
        setDrafts((current) => [
          ...current,
          ...result.drafts.map((draft, draftIndex) =>
            toReviewDraft(result.capture_id, draft, draftIndex)
          ),
        ])
      } catch (extractionError) {
        setError(extractionError)
      } finally {
        setExtracting({ done: index + 1, total: list.length })
      }
    }

    setExtracting(null)
  }

  const updateDraft = (key: string, patch: Partial<ReviewDraft>) => {
    setDrafts((current) =>
      current.map((draft) => (draft.key === key ? { ...draft, ...patch } : draft))
    )
  }

  const selected = drafts.filter(
    (draft) => draft.selected && draft.amount && draft.date
  )

  const handleSave = async () => {
    if (selected.length === 0) return
    setSaving(true)
    setError(null)

    const groups = new Map<string, ReviewDraft[]>()
    for (const draft of selected) {
      const group = groups.get(draft.captureId) ?? []
      group.push(draft)
      groups.set(draft.captureId, group)
    }

    let created = 0
    let rejected = 0
    const committedKeys = new Set<string>()

    try {
      for (const [captureId, group] of groups) {
        for (const batch of chunk(group, MAX_DRAFTS_PER_COMMIT)) {
          const result = await commitCapture(
            captureId,
            batch.map((draft) => ({
              type: draft.kind,
              amount: draft.amount,
              date: draft.date,
              merchant: draft.merchant || null,
              note: draft.note || null,
              category_id: draft.categoryId || null,
            }))
          )
          created += result.created.length
          rejected += result.rejected.length
          for (const item of result.created) {
            const key = batch[item.index]?.key
            if (key) committedKeys.add(key)
          }
        }
      }
    } catch (saveError) {
      setError(saveError)
    }

    const remaining = drafts.filter((draft) => !committedKeys.has(draft.key))

    if (created > 0) {
      toast.success(
        created === 1
          ? "Movimiento guardado"
          : `${created} movimientos guardados`
      )
    }
    if (rejected > 0) {
      toast.error(
        rejected === 1
          ? "Un movimiento no se pudo guardar"
          : `${rejected} movimientos no se pudieron guardar`
      )
    }

    if (remaining.length === 0 && rejected === 0) {
      reset()
    } else {
      setDrafts(remaining)
    }
    setSaving(false)
  }

  const reset = () => {
    setDrafts([])
    setError(null)
    setExtracting(null)
    if (cameraInput.current) cameraInput.current.value = ""
    if (galleryInput.current) galleryInput.current.value = ""
  }

  const busy = extracting !== null

  return (
    <div data-slot="form-page-template" className="flex flex-col gap-4 lg:gap-6">
      <PageHeader
        title="Captura"
        description="Sube una o varias capturas, o toma fotos, y revisa lo que detectamos."
      />

      <input
        ref={cameraInput}
        type="file"
        accept="image/*"
        capture="environment"
        className="hidden"
        aria-label="Tomar foto"
        onChange={(event) => {
          void handleFiles(event.target.files)
          event.target.value = ""
        }}
      />
      <input
        ref={galleryInput}
        type="file"
        accept="image/*"
        multiple
        className="hidden"
        aria-label="Elegir imágenes"
        onChange={(event) => {
          void handleFiles(event.target.files)
          event.target.value = ""
        }}
      />

      <Card
        className={`flex flex-col items-center gap-3 border-dashed p-6 text-center ${
          dragging ? "border-primary bg-primary/5" : ""
        }`}
        onDragOver={(event) => {
          event.preventDefault()
          setDragging(true)
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={(event) => {
          event.preventDefault()
          setDragging(false)
          void handleFiles(event.dataTransfer.files)
        }}
      >
        <div className="flex size-12 items-center justify-center rounded-full bg-muted text-muted-foreground">
          <ImagePlus aria-hidden="true" className="size-6" />
        </div>
        <p className="text-sm font-medium">
          Arrastra una o varias capturas aquí, o elige una opción
        </p>
        <p className="text-xs text-muted-foreground">
          PNG, JPG o WebP de Mercado Pago, Revolut o tu banco. Las imágenes no se
          guardan.
        </p>
        <div className="flex flex-wrap justify-center gap-2">
          <Button
            type="button"
            onClick={() => cameraInput.current?.click()}
            disabled={busy}
          >
            <Camera aria-hidden="true" />
            Tomar foto
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={() => galleryInput.current?.click()}
            disabled={busy}
          >
            <ImagePlus aria-hidden="true" />
            Elegir imágenes
          </Button>
          <Button type="button" variant="ghost" asChild>
            <Link href="/transactions/new">Capturar manualmente</Link>
          </Button>
        </div>
      </Card>

      {extracting ? (
        <div className="flex items-center justify-center gap-2 py-8 text-sm text-muted-foreground">
          <Loader2 aria-hidden="true" className="size-4 animate-spin" />
          Extrayendo movimientos… ({Math.min(extracting.done + 1, extracting.total)}{" "}
          de {extracting.total})
        </div>
      ) : null}

      {error ? (
        <ErrorState
          title="No pudimos leer una imagen"
          description={errorMessage(error)}
          onRetry={reset}
          retryLabel="Descartar y volver a intentar"
        />
      ) : null}

      {drafts.length > 0 ? (
        <div className="flex flex-col gap-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="text-base font-semibold">Revisa antes de guardar</h2>
            <div className="flex items-center gap-3">
              <span className="text-sm text-muted-foreground">
                {selected.length} de {drafts.length} seleccionados
              </span>
              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={() => galleryInput.current?.click()}
                disabled={busy || saving}
              >
                <Plus aria-hidden="true" />
                Agregar más
              </Button>
            </div>
          </div>

          {drafts.map((draft) => (
            <Card key={draft.key} className="flex flex-col gap-3 p-4">
              <div className="flex items-start justify-between gap-2">
                <label className="flex items-center gap-2 text-sm font-medium">
                  <input
                    type="checkbox"
                    checked={draft.selected}
                    onChange={(event) =>
                      updateDraft(draft.key, { selected: event.target.checked })
                    }
                  />
                  Movimiento
                </label>
                <div className="flex items-center gap-2">
                  {draft.needsReview ? (
                    <Badge variant="outline">Revisa este dato</Badge>
                  ) : (
                    <Badge variant="secondary">Confianza alta</Badge>
                  )}
                  <Button
                    type="button"
                    size="icon-sm"
                    variant="ghost"
                    aria-label="Descartar movimiento"
                    onClick={() =>
                      setDrafts((current) =>
                        current.filter((item) => item.key !== draft.key)
                      )
                    }
                  >
                    <Trash2 aria-hidden="true" />
                  </Button>
                </div>
              </div>

              <div className="grid gap-3 sm:grid-cols-2">
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Tipo
                  <select
                    className="h-8 rounded-lg border border-input bg-transparent px-2 text-sm text-foreground"
                    value={draft.kind}
                    onChange={(event) =>
                      updateDraft(draft.key, {
                        kind: event.target.value as DraftKind,
                      })
                    }
                  >
                    <option value="expense">Gasto</option>
                    <option value="income">Ingreso</option>
                  </select>
                </label>
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Monto (MXN)
                  <Input
                    inputMode="decimal"
                    value={draft.amount}
                    aria-invalid={
                      isLowConfidence(draft.confidence.amount) || undefined
                    }
                    onChange={(event) =>
                      updateDraft(draft.key, { amount: event.target.value })
                    }
                  />
                </label>
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Fecha
                  <Input
                    type="date"
                    value={draft.date}
                    aria-invalid={
                      isLowConfidence(draft.confidence.date) || undefined
                    }
                    onChange={(event) =>
                      updateDraft(draft.key, { date: event.target.value })
                    }
                  />
                </label>
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Comercio
                  <Input
                    value={draft.merchant}
                    onChange={(event) =>
                      updateDraft(draft.key, { merchant: event.target.value })
                    }
                  />
                </label>
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Categoría
                  <select
                    className="h-8 rounded-lg border border-input bg-transparent px-2 text-sm text-foreground"
                    value={draft.categoryId}
                    onChange={(event) =>
                      updateDraft(draft.key, { categoryId: event.target.value })
                    }
                  >
                    <option value="">Sin categoría</option>
                    {categories.map((category) => (
                      <option key={category.id} value={category.id}>
                        {category.name}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="flex flex-col gap-1 text-xs text-muted-foreground">
                  Nota
                  <Input
                    value={draft.note}
                    onChange={(event) =>
                      updateDraft(draft.key, { note: event.target.value })
                    }
                  />
                </label>
              </div>
              {draft.issues.length > 0 ? (
                <p className="text-xs text-warning-text">
                  Revisa este dato: no estamos seguros.
                </p>
              ) : null}
            </Card>
          ))}

          <div className="flex flex-wrap items-center gap-2">
            <Button
              type="button"
              onClick={handleSave}
              disabled={saving || selected.length === 0}
            >
              {saving
                ? "Guardando…"
                : `Guardar ${selected.length} ${
                    selected.length === 1 ? "movimiento" : "movimientos"
                  }`}
            </Button>
            <Button type="button" variant="outline" onClick={reset}>
              Descartar
            </Button>
          </div>
        </div>
      ) : null}
    </div>
  )
}
