"use client"

import * as React from "react"

import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"

import { describeCatalogError, inUseCount } from "../api/errors"
import type { CatalogRecord } from "../api/types"
import {
  catalogEntryName,
  type CatalogKind,
} from "../domain/catalog"
import { CATALOG_COPY } from "./catalog-copy"

type CatalogDeleteDialogProps = {
  kind: CatalogKind
  entry: CatalogRecord
  onOpenChange: (open: boolean) => void
  onDelete: () => Promise<void>
}

function CatalogDeleteDialog({
  kind,
  entry,
  onOpenChange,
  onDelete,
}: CatalogDeleteDialogProps) {
  const [pending, setPending] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)
  const [serverUsage, setServerUsage] = React.useState<number | null>(null)
  const copy = CATALOG_COPY[kind]
  const usage = Math.max(entry.usage_count ?? 0, serverUsage ?? 0)
  const blocked = usage > 0

  const handleDelete = async () => {
    if (pending || blocked) return
    setPending(true)
    setError(null)
    try {
      await onDelete()
      onOpenChange(false)
    } catch (deleteError) {
      const count = inUseCount(deleteError)
      if (count !== null) {
        setServerUsage(count)
      } else {
        setError(describeCatalogError(deleteError))
      }
    } finally {
      setPending(false)
    }
  }

  return (
    <AlertDialog
      open
      onOpenChange={(open) => {
        if (!open && !pending) onOpenChange(false)
      }}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            Eliminar {copy.singular}
          </AlertDialogTitle>
          <AlertDialogDescription>
            ¿Eliminar «{catalogEntryName(entry)}»? Esta acción no se puede
            deshacer.
          </AlertDialogDescription>
        </AlertDialogHeader>

        {blocked ? (
          <p
            role="alert"
            className="text-sm font-medium text-destructive-text"
          >
            Está en uso en {usage} registros.
          </p>
        ) : null}

        {error ? (
          <p role="alert" className="text-sm text-destructive-text">
            {error}
          </p>
        ) : null}

        <AlertDialogFooter>
          <AlertDialogCancel disabled={pending}>Cancelar</AlertDialogCancel>
          <Button
            type="button"
            variant="destructive"
            disabled={pending || blocked}
            aria-busy={pending}
            onClick={() => {
              void handleDelete()
            }}
          >
            {pending ? <Spinner /> : null}
            Eliminar
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}

export { CatalogDeleteDialog }
