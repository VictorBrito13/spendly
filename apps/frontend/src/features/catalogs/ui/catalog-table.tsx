"use client"

import * as React from "react"
import { MoreHorizontal } from "lucide-react"

import { AssetSymbol } from "@/components/atoms"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { Skeleton } from "@/components/ui/skeleton"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useIsMobile } from "@/hooks/use-mobile"

import type {
  AssetRecord,
  CatalogRecord,
  CategoryRecord,
  CustodianRecord,
} from "../api/types"
import {
  ASSET_CLASS_LABELS,
  ASSET_KIND_LABELS,
  CUSTODIAN_TYPE_LABELS,
  catalogEntryName,
  type CatalogKind,
} from "../domain/catalog"

type CatalogTableProps = {
  kind: CatalogKind
  entries: CatalogRecord[]
  onEdit: (entry: CatalogRecord) => void
  onDelete: (entry: CatalogRecord) => void
  onManualPrice?: (entry: CatalogRecord) => void
}

type RowActionsProps = {
  entry: CatalogRecord
  onEdit: (entry: CatalogRecord) => void
  onDelete: (entry: CatalogRecord) => void
  onManualPrice?: (entry: CatalogRecord) => void
}

function RowActions({
  entry,
  onEdit,
  onDelete,
  onManualPrice,
}: RowActionsProps) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          aria-label={`Acciones para ${catalogEntryName(entry)}`}
        >
          <MoreHorizontal aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {onManualPrice ? (
          <DropdownMenuItem onSelect={() => onManualPrice(entry)}>
            Precio manual
          </DropdownMenuItem>
        ) : null}
        <DropdownMenuItem onSelect={() => onEdit(entry)}>
          Editar
        </DropdownMenuItem>
        <DropdownMenuItem
          variant="destructive"
          onSelect={() => onDelete(entry)}
        >
          Eliminar
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

function UsageCount({ value }: { value?: number }) {
  return <span className="tabular-nums">{value ?? "—"}</span>
}

function StatusBadge({ active }: { active: boolean }) {
  return (
    <Badge variant={active ? "default" : "secondary"}>
      {active ? "Activo" : "Inactivo"}
    </Badge>
  )
}

function categoryCells(entry: CategoryRecord) {
  return (
    <>
      <TableCell className="font-medium">{entry.name}</TableCell>
      <TableCell>{entry.counts_as_real_spending ? "Sí" : "No"}</TableCell>
      <TableCell className="text-right">
        <UsageCount value={entry.usage_count} />
      </TableCell>
    </>
  )
}

function custodianCells(entry: CustodianRecord) {
  return (
    <>
      <TableCell className="font-medium">{entry.name}</TableCell>
      <TableCell>{CUSTODIAN_TYPE_LABELS[entry.type]}</TableCell>
      <TableCell>
        <StatusBadge active={entry.active} />
      </TableCell>
      <TableCell className="text-right">
        <UsageCount value={entry.usage_count} />
      </TableCell>
    </>
  )
}

function assetCells(entry: AssetRecord) {
  return (
    <>
      <TableCell>
        <AssetSymbol>{entry.symbol}</AssetSymbol>
      </TableCell>
      <TableCell>{ASSET_CLASS_LABELS[entry.class]}</TableCell>
      <TableCell>
        {entry.kind ? ASSET_KIND_LABELS[entry.kind] : "—"}
      </TableCell>
      <TableCell className="text-right tabular-nums">
        {entry.decimals}
      </TableCell>
      <TableCell className="text-right">
        <UsageCount value={entry.usage_count} />
      </TableCell>
    </>
  )
}

function tableHead(kind: CatalogKind) {
  if (kind === "categories") {
    return (
      <TableRow>
        <TableHead>Nombre</TableHead>
        <TableHead>Cuenta como gasto real</TableHead>
        <TableHead className="text-right">Uso</TableHead>
        <TableHead className="w-12 text-right">
          <span className="sr-only">Acciones</span>
        </TableHead>
      </TableRow>
    )
  }
  if (kind === "custodians") {
    return (
      <TableRow>
        <TableHead>Nombre</TableHead>
        <TableHead>Tipo</TableHead>
        <TableHead>Activo</TableHead>
        <TableHead className="text-right">Uso</TableHead>
        <TableHead className="w-12 text-right">
          <span className="sr-only">Acciones</span>
        </TableHead>
      </TableRow>
    )
  }
  return (
    <TableRow>
      <TableHead>Símbolo</TableHead>
      <TableHead>Clase</TableHead>
      <TableHead>Tipo</TableHead>
      <TableHead className="text-right">Decimales</TableHead>
      <TableHead className="text-right">Uso</TableHead>
      <TableHead className="w-12 text-right">
        <span className="sr-only">Acciones</span>
      </TableHead>
    </TableRow>
  )
}

function tableCells(kind: CatalogKind, entry: CatalogRecord) {
  if (kind === "categories") return categoryCells(entry as CategoryRecord)
  if (kind === "custodians") return custodianCells(entry as CustodianRecord)
  return assetCells(entry as AssetRecord)
}

function mobileDetails(kind: CatalogKind, entry: CatalogRecord) {
  if (kind === "categories") {
    const category = entry as CategoryRecord
    return [
      {
        label: "Cuenta como gasto real",
        value: category.counts_as_real_spending ? "Sí" : "No",
      },
      { label: "Uso", value: category.usage_count ?? "—" },
    ]
  }
  if (kind === "custodians") {
    const custodian = entry as CustodianRecord
    return [
      { label: "Tipo", value: CUSTODIAN_TYPE_LABELS[custodian.type] },
      {
        label: "Estado",
        value: <StatusBadge active={custodian.active} />,
      },
      { label: "Uso", value: custodian.usage_count ?? "—" },
    ]
  }
  const asset = entry as AssetRecord
  return [
    { label: "Clase", value: ASSET_CLASS_LABELS[asset.class] },
    {
      label: "Tipo",
      value: asset.kind ? ASSET_KIND_LABELS[asset.kind] : "—",
    },
    { label: "Decimales", value: asset.decimals },
    { label: "Uso", value: asset.usage_count ?? "—" },
  ]
}

function CatalogTable({
  kind,
  entries,
  onEdit,
  onDelete,
  onManualPrice,
}: CatalogTableProps) {
  const isMobile = useIsMobile()

  if (isMobile) {
    return (
      <div className="flex flex-col gap-3">
        {entries.map((entry) => (
          <Card key={entry.id} className="gap-3 p-4">
            <div className="flex items-start justify-between gap-3">
              <div className="flex min-w-0 flex-col gap-1">
                {kind === "assets" ? (
                  <AssetSymbol>{catalogEntryName(entry)}</AssetSymbol>
                ) : (
                  <span className="font-medium break-words">
                    {catalogEntryName(entry)}
                  </span>
                )}
              </div>
              <RowActions
                entry={entry}
                onEdit={onEdit}
                onDelete={onDelete}
                onManualPrice={onManualPrice}
              />
            </div>
            <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
              {mobileDetails(kind, entry).map((detail) => (
                <div key={detail.label} className="flex flex-col gap-0.5">
                  <dt className="text-xs text-muted-foreground">
                    {detail.label}
                  </dt>
                  <dd>{detail.value}</dd>
                </div>
              ))}
            </dl>
          </Card>
        ))}
      </div>
    )
  }

  return (
    <Card className="overflow-hidden p-0">
      <Table>
        <TableHeader>{tableHead(kind)}</TableHeader>
        <TableBody>
          {entries.map((entry) => (
            <TableRow key={entry.id}>
              {tableCells(kind, entry)}
              <TableCell className="text-right">
                <RowActions
                  entry={entry}
                  onEdit={onEdit}
                  onDelete={onDelete}
                  onManualPrice={onManualPrice}
                />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

function CatalogTableSkeleton() {
  return (
    <Card className="flex flex-col gap-3 p-4">
      {Array.from({ length: 5 }).map((_, index) => (
        <div key={index} className="flex items-center gap-4">
          <Skeleton className="h-4 w-1/3" />
          <Skeleton className="h-4 w-24" />
          <Skeleton className="h-4 w-16" />
          <Skeleton className="ml-auto h-7 w-7" />
        </div>
      ))}
    </Card>
  )
}

export { CatalogTable, CatalogTableSkeleton }
