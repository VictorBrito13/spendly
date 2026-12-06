"use client"

import * as React from "react"
import Link from "next/link"
import { Layers, Plus, SearchX } from "lucide-react"
import { toast } from "sonner"

import { EmptyState, ErrorState, FilterBar } from "@/components/molecules"
import { AdminTemplate } from "@/components/templates"
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { ManualPriceDialog } from "@/features/prices/ui/manual-price-dialog"
import { RefreshPricesButton } from "@/features/prices/ui/refresh-prices-button"
import { ApiError } from "@/lib/api-client"

import { create, remove, update } from "../api/client"
import { describeCatalogError } from "../api/errors"
import type {
  AssetRecord,
  CatalogCreateInput,
  CatalogRecord,
  CatalogUpdateInput,
} from "../api/types"
import {
  CATALOG_PAGE_SIZE,
  type CatalogKind,
} from "../domain/catalog"
import { CATALOG_COPY } from "./catalog-copy"
import { CatalogDeleteDialog } from "./catalog-delete-dialog"
import { CatalogForm } from "./catalog-form"
import { CatalogKindTabs } from "./catalog-kind-tabs"
import { CatalogTable, CatalogTableSkeleton } from "./catalog-table"
import { useCatalogs } from "./use-catalogs"

type CatalogPageProps = {
  kind: CatalogKind
  showBreadcrumb?: boolean
  title?: string
  description?: string
}

type FormState = {
  mode: "create" | "edit"
  entry: CatalogRecord | null
}

function CatalogBreadcrumb({ kind }: { kind: CatalogKind }) {
  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink asChild>
            <Link href="/admin/catalogs">Catálogos</Link>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>{CATALOG_COPY[kind].title}</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )
}

function CatalogPage({
  kind,
  showBreadcrumb = false,
  title,
  description,
}: CatalogPageProps) {
  const copy = CATALOG_COPY[kind]
  const [searchDraft, setSearchDraft] = React.useState("")
  const [query, setQuery] = React.useState("")
  const [offset, setOffset] = React.useState(0)
  const [formState, setFormState] = React.useState<FormState | null>(null)
  const [deleteTarget, setDeleteTarget] =
    React.useState<CatalogRecord | null>(null)
  const [manualPriceTarget, setManualPriceTarget] =
    React.useState<AssetRecord | null>(null)

  const { status, entries, total, error, reload } = useCatalogs(kind, {
    q: query,
    offset,
  })
  const forbidden = error instanceof ApiError && error.status === 403
  const canManagePrices = kind === "assets" && !forbidden
  const manualPriceAssets = React.useMemo(
    () =>
      kind === "assets"
        ? (entries as AssetRecord[]).map(({ id, symbol }) => ({ id, symbol }))
        : [],
    [entries, kind]
  )

  const openCreate = () => {
    setFormState({ mode: "create", entry: null })
  }

  const openEdit = (entry: CatalogRecord) => {
    setFormState({ mode: "edit", entry })
  }

  const openManualPrice = (entry: CatalogRecord) => {
    setManualPriceTarget(entry as AssetRecord)
  }

  const closeForm = () => {
    setFormState(null)
  }

  const handleSearch = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    setOffset(0)
    setQuery(searchDraft.trim())
    reload()
  }

  const clearSearch = () => {
    setSearchDraft("")
    setQuery("")
    setOffset(0)
    reload()
  }

  const handleSubmit = async (
    input: CatalogCreateInput | CatalogUpdateInput
  ) => {
    if (!formState) return

    if (formState.mode === "create") {
      await create(kind, input as CatalogCreateInput)
      toast.success(copy.created)
    } else if (formState.entry) {
      await update(kind, formState.entry.id, input as CatalogUpdateInput)
      toast.success(copy.updated)
    }

    setFormState(null)
    reload()
  }

  const handleDelete = async () => {
    if (!deleteTarget) return
    await remove(kind, deleteTarget.id)
    toast.success(copy.deleted)
    setDeleteTarget(null)
    if (entries.length === 1 && offset > 0) {
      setOffset(Math.max(0, offset - CATALOG_PAGE_SIZE))
    }
    reload()
  }

  const body = (() => {
    if (status === "loading") return <CatalogTableSkeleton />

    if (status === "error") {
      if (forbidden) {
        return (
          <ErrorState
            title="No tienes permiso para administrar los catálogos"
            description="Tu cuenta no tiene el rol de super administrador."
            onRetry={reload}
          />
        )
      }
      return (
        <ErrorState
          description={describeCatalogError(error)}
          onRetry={reload}
        />
      )
    }

    if (entries.length === 0) {
      if (query) {
        return (
          <EmptyState
            icon={<SearchX aria-hidden="true" />}
            title={copy.noResultsTitle}
            description={copy.noResultsDescription}
            action={
              <Button
                type="button"
                variant="outline"
                onClick={clearSearch}
              >
                Limpiar búsqueda
              </Button>
            }
          />
        )
      }
      return (
        <EmptyState
          icon={<Layers aria-hidden="true" />}
          title={copy.emptyTitle}
          description={copy.emptyDescription}
          action={
            <Button type="button" onClick={openCreate}>
              <Plus aria-hidden="true" />
              Agregar
            </Button>
          }
        />
      )
    }

    return (
      <CatalogTable
        kind={kind}
        entries={entries}
        onEdit={openEdit}
        onDelete={setDeleteTarget}
        onManualPrice={canManagePrices ? openManualPrice : undefined}
      />
    )
  })()

  return (
    <AdminTemplate
      title={title ?? copy.title}
      description={description ?? copy.description}
      actions={
        <div className="flex flex-wrap items-center gap-2">
          {canManagePrices ? <RefreshPricesButton /> : null}
          <Button type="button" onClick={openCreate} disabled={forbidden}>
            <Plus aria-hidden="true" />
            Agregar
          </Button>
        </div>
      }
    >
      {showBreadcrumb ? <CatalogBreadcrumb kind={kind} /> : null}

      <CatalogKindTabs activeKind={kind} />

      <FilterBar>
        <form
          role="search"
          className="flex flex-1 flex-wrap items-center gap-2"
          onSubmit={handleSearch}
        >
          <Input
            type="search"
            className="max-w-sm flex-1"
            aria-label={copy.searchLabel}
            placeholder={copy.searchPlaceholder}
            value={searchDraft}
            onChange={(event) => setSearchDraft(event.target.value)}
          />
          <Button type="submit" variant="outline">
            Buscar
          </Button>
          {query ? (
            <Button type="button" variant="ghost" onClick={clearSearch}>
              Limpiar
            </Button>
          ) : null}
        </form>
      </FilterBar>

      {body}

      {status === "success" && total > 0 ? (
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="text-sm text-muted-foreground">
            {offset + 1}–
            {Math.min(offset + entries.length, total)} de {total}
          </p>
          <div className="flex items-center gap-2">
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={offset === 0}
              onClick={() => {
                setOffset(Math.max(0, offset - CATALOG_PAGE_SIZE))
                reload()
              }}
            >
              Anterior
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={offset + CATALOG_PAGE_SIZE >= total}
              onClick={() => {
                setOffset(offset + CATALOG_PAGE_SIZE)
                reload()
              }}
            >
              Siguiente
            </Button>
          </div>
        </div>
      ) : null}

      <CatalogForm
        kind={kind}
        mode={formState?.mode ?? "create"}
        entry={formState?.entry ?? null}
        open={Boolean(formState)}
        onOpenChange={(open) => {
          if (!open) closeForm()
        }}
        onSubmit={handleSubmit}
      />

      {deleteTarget ? (
        <CatalogDeleteDialog
          key={deleteTarget.id}
          kind={kind}
          entry={deleteTarget}
          onOpenChange={(open) => {
            if (!open) setDeleteTarget(null)
          }}
          onDelete={handleDelete}
        />
      ) : null}

      {canManagePrices ? (
        <ManualPriceDialog
          open={manualPriceTarget !== null}
          onOpenChange={(open) => {
            if (!open) setManualPriceTarget(null)
          }}
          assets={manualPriceAssets}
          initialAssetId={manualPriceTarget?.id}
        />
      ) : null}
    </AdminTemplate>
  )
}

export { CatalogPage }
