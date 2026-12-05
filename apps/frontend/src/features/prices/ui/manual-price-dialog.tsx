"use client"

import * as React from "react"
import { zodResolver } from "@hookform/resolvers/zod"
import { TriangleAlert } from "lucide-react"
import { Controller, useForm, useWatch } from "react-hook-form"
import { toast } from "sonner"

import { AmountInput } from "@/components/atoms"
import { FormActions } from "@/components/molecules"
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import {
  Drawer,
  DrawerContent,
  DrawerDescription,
  DrawerHeader,
  DrawerTitle,
} from "@/components/ui/drawer"
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Spinner } from "@/components/ui/spinner"
import { useIsMobile } from "@/hooks/use-mobile"

import { createManualSnapshot, upsertManualSnapshot } from "../api/client"
import type { ManualPriceInput, PriceSnapshot } from "../api/types"
import { describePriceError, isSnapshotExists } from "../domain/errors"
import {
  parsePositiveDecimal,
  todayIsoDate,
} from "../domain/format"
import {
  manualPriceFormDefaults,
  manualPriceFormSchema,
  type ManualPriceAssetLike,
  type ManualPriceFormValues,
} from "../domain/schemas"

type ManualPriceDialogProps = {
  open: boolean
  onOpenChange: (open: boolean) => void
  assets: readonly ManualPriceAssetLike[]
  initialAssetId?: string | null
  onSaved?: (snapshot: PriceSnapshot) => void
}

type ManualPriceFormProps = {
  assets: readonly ManualPriceAssetLike[]
  initialAssetId?: string | null
  onCancel: () => void
  onSaved: (snapshot: PriceSnapshot) => void
}

function buildManualPriceInput(
  values: ManualPriceFormValues
): ManualPriceInput {
  const priceUsd =
    parsePositiveDecimal(values.priceUsd) ?? values.priceUsd.trim()
  const priceMxn =
    values.priceMxn.trim() === ""
      ? undefined
      : parsePositiveDecimal(values.priceMxn) ?? values.priceMxn.trim()

  return {
    date: values.date.trim(),
    asset_id: values.assetId,
    price_usd: priceUsd,
    ...(priceMxn === undefined ? {} : { price_mxn: priceMxn }),
  }
}

function FormError({ message }: { message: string }) {
  return (
    <Alert variant="destructive">
      <TriangleAlert aria-hidden="true" />
      <AlertTitle>No se pudo guardar</AlertTitle>
      <AlertDescription>{message}</AlertDescription>
    </Alert>
  )
}

function ManualPriceForm({
  assets,
  initialAssetId,
  onCancel,
  onSaved,
}: ManualPriceFormProps) {
  const schema = React.useMemo(() => manualPriceFormSchema(assets), [assets])
  const form = useForm<ManualPriceFormValues>({
    resolver: zodResolver(schema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: manualPriceFormDefaults(
      initialAssetId ?? assets[0]?.id ?? ""
    ),
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const [conflict, setConflict] = React.useState(false)
  const pending = form.formState.isSubmitting
  const { errors } = form.formState
  const assetId = useWatch({ control: form.control, name: "assetId" })
  const selectedAsset = assets.find((asset) => asset.id === assetId)
  const isUsd = selectedAsset?.symbol.toUpperCase() === "USD"
  const maxDate = todayIsoDate()

  React.useEffect(() => {
    if (isUsd) {
      form.setValue("priceUsd", "1", {
        shouldValidate: form.formState.isSubmitted,
      })
    }
  }, [form, isUsd])

  const save = async (
    values: ManualPriceFormValues,
    mode: "create" | "upsert"
  ) => {
    setFormError(null)
    try {
      const input = buildManualPriceInput(values)
      const snapshot =
        mode === "upsert"
          ? await upsertManualSnapshot(input)
          : await createManualSnapshot(input)
      setConflict(false)
      toast.success(
        mode === "upsert"
          ? "Precio manual reemplazado."
          : "Precio manual guardado."
      )
      onSaved(snapshot)
    } catch (error) {
      if (mode === "create" && isSnapshotExists(error)) {
        setConflict(true)
        return
      }
      setFormError(describePriceError(error))
    }
  }

  const handleSubmit = form.handleSubmit((values) => save(values, "create"))
  const handleReplace = form.handleSubmit((values) => save(values, "upsert"))

  return (
    <form
      className="flex flex-col gap-4"
      noValidate
      onSubmit={(event) => {
        void handleSubmit(event)
      }}
    >
      {formError ? <FormError message={formError} /> : null}

      {conflict ? (
        <Alert variant="destructive">
          <TriangleAlert aria-hidden="true" />
          <AlertTitle>Ya existe un precio manual</AlertTitle>
          <AlertDescription>
            <p>
              Hay un precio manual para ese activo y fecha. ¿Quieres
              reemplazarlo?
            </p>
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="mt-2"
              disabled={pending}
              onClick={() => {
                void handleReplace()
              }}
            >
              Reemplazar precio
            </Button>
          </AlertDescription>
        </Alert>
      ) : null}

      <Field data-invalid={Boolean(errors.assetId)}>
        <FieldLabel htmlFor="manual-price-asset">Activo</FieldLabel>
        <Controller
          control={form.control}
          name="assetId"
          render={({ field }) => (
            <Select
              value={field.value}
              onValueChange={field.onChange}
              disabled={pending}
            >
              <SelectTrigger
                id="manual-price-asset"
                className="w-full"
                aria-label="Activo"
                aria-invalid={Boolean(errors.assetId)}
              >
                <SelectValue placeholder="Selecciona un activo" />
              </SelectTrigger>
              <SelectContent>
                {assets.map((asset) => (
                  <SelectItem key={asset.id} value={asset.id}>
                    {asset.symbol}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError errors={[errors.assetId]} />
      </Field>

      <Field data-invalid={Boolean(errors.date)}>
        <FieldLabel htmlFor="manual-price-date">Fecha</FieldLabel>
        <Input
          id="manual-price-date"
          type="date"
          max={maxDate}
          aria-invalid={Boolean(errors.date)}
          disabled={pending}
          {...form.register("date")}
        />
        <FieldDescription>
          No puede ser futura. Se permiten fechas anteriores para días sin
          conexión.
        </FieldDescription>
        <FieldError errors={[errors.date]} />
      </Field>

      <Field data-invalid={Boolean(errors.priceUsd)}>
        <FieldLabel htmlFor="manual-price-usd">Precio en USD</FieldLabel>
        <Controller
          control={form.control}
          name="priceUsd"
          render={({ field }) => (
            <AmountInput
              id="manual-price-usd"
              suffix="USD"
              aria-label="Precio en USD"
              aria-invalid={Boolean(errors.priceUsd)}
              disabled={pending || isUsd}
              value={field.value}
              onChange={field.onChange}
              onBlur={field.onBlur}
              name={field.name}
            />
          )}
        />
        {isUsd ? (
          <FieldDescription>
            Para el activo USD el precio en dólares es 1; captura el tipo de
            cambio en pesos.
          </FieldDescription>
        ) : null}
        <FieldError errors={[errors.priceUsd]} />
      </Field>

      <Field data-invalid={Boolean(errors.priceMxn)}>
        <FieldLabel htmlFor="manual-price-mxn">
          Precio en MXN (opcional)
        </FieldLabel>
        <Controller
          control={form.control}
          name="priceMxn"
          render={({ field }) => (
            <AmountInput
              id="manual-price-mxn"
              suffix="MXN"
              aria-label="Precio en MXN (opcional)"
              aria-invalid={Boolean(errors.priceMxn)}
              disabled={pending}
              value={field.value}
              onChange={field.onChange}
              onBlur={field.onBlur}
              name={field.name}
            />
          )}
        />
        <FieldDescription>
          {isUsd
            ? "Requerido para USD: es el tipo de cambio usado por la app."
            : "Si lo dejas vacío, se usará el tipo de cambio vigente."}
        </FieldDescription>
        <FieldError errors={[errors.priceMxn]} />
      </Field>

      <FormActions sticky={false} className="border-0 bg-transparent p-0">
        <Button
          type="button"
          variant="outline"
          disabled={pending}
          onClick={onCancel}
        >
          Cancelar
        </Button>
        <Button type="submit" disabled={pending} aria-busy={pending}>
          {pending ? <Spinner /> : null}
          Guardar
        </Button>
      </FormActions>
    </form>
  )
}

function ManualPriceDialog({
  open,
  onOpenChange,
  assets,
  initialAssetId,
  onSaved,
}: ManualPriceDialogProps) {
  const isMobile = useIsMobile()

  if (!open) return null

  const title = "Precio manual"
  const description =
    "Registra el precio de un activo para una fecha. Si ya existe uno, podrás reemplazarlo."

  const form = (
    <ManualPriceForm
      assets={assets}
      initialAssetId={initialAssetId}
      onCancel={() => onOpenChange(false)}
      onSaved={(snapshot) => {
        onOpenChange(false)
        onSaved?.(snapshot)
      }}
    />
  )

  if (isMobile) {
    return (
      <Drawer open={open} onOpenChange={onOpenChange}>
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>{title}</DrawerTitle>
            <DrawerDescription>{description}</DrawerDescription>
          </DrawerHeader>
          <div className="max-h-[70vh] overflow-y-auto px-4 pb-4">{form}</div>
        </DrawerContent>
      </Drawer>
    )
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        {form}
      </DialogContent>
    </Dialog>
  )
}

export { ManualPriceDialog }
export type { ManualPriceDialogProps }
