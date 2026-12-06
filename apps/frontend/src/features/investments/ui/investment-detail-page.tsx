"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { SearchX, Trash2 } from "lucide-react"
import { toast } from "sonner"

import { AssetSymbol, SourceBadge } from "@/components/atoms"
import {
  ConfirmDialog,
  EmptyState,
  ErrorState,
  PageHeader,
} from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { ApiError } from "@/lib/api-client"

import { deleteOperation } from "../api/client"
import type {
  AssetOption,
  CustodianOption,
  InvestmentOperation,
} from "../api/types"
import { describeInvestmentError } from "../domain/errors"
import {
  formatDate,
  formatMoney,
  formatQuantity,
} from "../domain/format"
import {
  isConversionType,
  isManualSource,
  opTypeLabel,
  sourceLabel,
} from "../domain/investment"
import { InvestmentOpForm } from "./investment-op-form"
import {
  useInvestmentCatalogs,
  useOperation,
} from "./use-investments"

type InvestmentDetailPageProps = {
  id: string
}

function isMissingOperation(error: unknown) {
  return (
    error instanceof ApiError &&
    (error.status === 404 || error.code === "investment_op_not_found")
  )
}

function DetailRow({
  label,
  children,
}: {
  label: string
  children: React.ReactNode
}) {
  return (
    <div className="flex flex-wrap items-baseline justify-between gap-2 border-b border-border py-2 last:border-b-0">
      <dt className="text-sm text-muted-foreground">{label}</dt>
      <dd className="text-sm font-medium text-foreground">{children}</dd>
    </div>
  )
}

function assetLabel(asset: AssetOption | undefined) {
  return asset?.symbol ?? "—"
}

function custodianLabel(
  custodians: CustodianOption[],
  id: string | null
) {
  if (!id) return "Sin asignar"
  return custodians.find((item) => item.id === id)?.name ?? "Custodio"
}

function ReadOnlyOperation({
  operation,
  assets,
  custodians,
  reason,
}: {
  operation: InvestmentOperation
  assets: AssetOption[]
  custodians: CustodianOption[]
  reason: "imported" | "conversion"
}) {
  const asset = assets.find((item) => item.id === operation.asset_id)

  return (
    <>
      <Alert>
        <AlertTitle>
          {reason === "imported"
            ? "Las operaciones importadas son de solo lectura"
            : "Las conversiones se editan como par"}
        </AlertTitle>
        <AlertDescription>
          {reason === "imported"
            ? "Provienen de una importación o sincronización y no se pueden modificar ni eliminar aquí."
            : "Esta operación es parte de una conversión. Para cambiarla, elimina ambas partes desde la lista o registra una conversión nueva."}
        </AlertDescription>
      </Alert>

      <Card className="p-4 lg:p-6">
        <div className="flex flex-wrap items-center gap-2 pb-3">
          <AssetSymbol>{assetLabel(asset)}</AssetSymbol>
          <SourceBadge>{sourceLabel(operation.source)}</SourceBadge>
        </div>
        <dl>
          <DetailRow label="Tipo">{opTypeLabel(operation.type)}</DetailRow>
          <DetailRow label="Fecha">{formatDate(operation.date)}</DetailRow>
          <DetailRow label="Cantidad">
            {formatQuantity(operation.quantity)}
          </DetailRow>
          <DetailRow label="Monto en pesos">
            {operation.fiat_amount
              ? formatMoney(operation.fiat_amount, "MXN")
              : "—"}
          </DetailRow>
          <DetailRow label="Precio del activo">
            {operation.price_usd
              ? formatMoney(operation.price_usd, "USD")
              : "—"}
          </DetailRow>
          <DetailRow label="Comisión">
            {formatMoney(operation.fee_usd, "USD")}
          </DetailRow>
          <DetailRow label="Custodio">
            {custodianLabel(custodians, operation.custodian_id)}
          </DetailRow>
          {operation.type === "transfer" ? (
            <DetailRow label="Destino">
              {custodianLabel(custodians, operation.custodian_to_id)}
            </DetailRow>
          ) : null}
          <DetailRow label="Nota">{operation.note ?? "—"}</DetailRow>
        </dl>
      </Card>
    </>
  )
}

function DetailSkeleton() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-4">
      <Skeleton className="h-96 w-full rounded-xl" />
      <Skeleton className="h-24 w-full rounded-xl" />
    </div>
  )
}

function InvestmentDetailPage({ id }: InvestmentDetailPageProps) {
  const router = useRouter()
  const operation = useOperation(id)
  const catalogs = useInvestmentCatalogs()
  const [deleteOpen, setDeleteOpen] = React.useState(false)
  const [deleting, setDeleting] = React.useState(false)
  const [deleteError, setDeleteError] = React.useState<string | null>(null)

  const missing = operation.status === "error" && isMissingOperation(operation.error)
  const loading =
    (operation.status === "loading" && !operation.data) ||
    (catalogs.status === "loading" && !catalogs.data)

  const handleDelete = async () => {
    setDeleting(true)
    setDeleteError(null)
    try {
      await deleteOperation(id)
      toast.success("Operación eliminada.")
      router.push("/investments")
    } catch (error) {
      setDeleteError(describeInvestmentError(error))
      setDeleting(false)
      setDeleteOpen(false)
    }
  }

  return (
    <div
      data-slot="detail-page-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <PageHeader
        title="Detalle de operación"
        description="Consulta, edita o elimina una operación de inversión."
        actions={
          <Button asChild variant="outline">
            <Link href="/investments">Volver a inversiones</Link>
          </Button>
        }
      />

      {missing ? (
        <EmptyState
          icon={<SearchX aria-hidden="true" className="size-5" />}
          title="No encontramos esta operación"
          description="Puede que se haya eliminado o que no tengas acceso a ella."
          action={
            <Button asChild>
              <Link href="/investments">Volver a inversiones</Link>
            </Button>
          }
        />
      ) : null}

      {operation.status === "error" && !missing ? (
        <ErrorState
          title="No pudimos cargar la operación"
          description={describeInvestmentError(operation.error)}
          onRetry={operation.reload}
        />
      ) : null}

      {catalogs.status === "error" ? (
        <ErrorState
          title="No pudimos cargar los catálogos"
          description={describeInvestmentError(catalogs.error)}
          onRetry={catalogs.reload}
        />
      ) : null}

      {loading && !missing ? <DetailSkeleton /> : null}

      {operation.data && catalogs.data && !missing ? (
        <div className="flex w-full max-w-2xl flex-col gap-4">
          {isManualSource(operation.data.source) &&
          !isConversionType(operation.data.type) ? (
            <InvestmentOpForm
              mode="edit"
              operation={operation.data}
              assets={catalogs.data.assets}
              custodians={catalogs.data.custodians}
              onSaved={() => router.push("/investments")}
              onCancel={() => router.push("/investments")}
            />
          ) : (
            <ReadOnlyOperation
              operation={operation.data}
              assets={catalogs.data.assets}
              custodians={catalogs.data.custodians}
              reason={
                isManualSource(operation.data.source)
                  ? "conversion"
                  : "imported"
              }
            />
          )}

          {isManualSource(operation.data.source) ? (
            <Card className="flex flex-col gap-3 border-destructive/20 p-4 lg:p-6">
              <div className="flex flex-col gap-1">
                <h2 className="text-base font-medium text-foreground">
                  Eliminar operación
                </h2>
                <p className="text-sm text-muted-foreground">
                  Se recalcularán tus posiciones y tu ganancia o pérdida.
                  {isConversionType(operation.data.type)
                    ? " La otra parte de la conversión quedará sin par."
                    : ""}
                </p>
              </div>
              {deleteError ? (
                <Alert variant="destructive">
                  <AlertTitle>No se pudo eliminar</AlertTitle>
                  <AlertDescription>{deleteError}</AlertDescription>
                </Alert>
              ) : null}
              <div>
                <Button
                  type="button"
                  variant="destructive"
                  onClick={() => setDeleteOpen(true)}
                  disabled={deleting}
                >
                  <Trash2 aria-hidden="true" />
                  Eliminar
                </Button>
              </div>
            </Card>
          ) : null}
        </div>
      ) : null}

      <ConfirmDialog
        open={deleteOpen}
        onOpenChange={setDeleteOpen}
        title="¿Eliminar esta operación?"
        description="Se recalcularán tus posiciones y tu ganancia o pérdida."
        confirmLabel="Eliminar"
        destructive
        onConfirm={() => {
          void handleDelete()
        }}
      />
    </div>
  )
}

export { InvestmentDetailPage }
