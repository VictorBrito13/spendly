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
import { Card } from "@/components/ui/card"
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { Textarea } from "@/components/ui/textarea"

import { createConversion } from "../api/client"
import type {
  AssetOption,
  CreateConversionInput,
  CustodianOption,
} from "../api/types"
import { describeInvestmentError } from "../domain/errors"
import { todayIsoDate } from "../domain/format"
import {
  conversionFormSchema,
  optionalAmount,
  optionalCustodian,
  type ConversionFormValues,
} from "../domain/schemas"
import { AssetCombobox } from "./asset-combobox"
import { CustodianSelect } from "./custodian-select"

type ConversionFormProps = {
  assets: AssetOption[]
  custodians: CustodianOption[]
  onSaved: () => void
  onCancel?: () => void
}

function ConversionForm({
  assets,
  custodians,
  onSaved,
  onCancel,
}: ConversionFormProps) {
  const form = useForm<ConversionFormValues>({
    resolver: zodResolver(conversionFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: {
      date: todayIsoDate(),
      outAssetId: "",
      outQuantity: "",
      inAssetId: "",
      inQuantity: "",
      valueUsd: "",
      feeUsd: "",
      custodianId: "",
      note: "",
    },
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const outAssetId = useWatch({ control: form.control, name: "outAssetId" })
  const inAssetId = useWatch({ control: form.control, name: "inAssetId" })
  const pending = form.formState.isSubmitting
  const { errors } = form.formState
  const outAsset = assets.find((asset) => asset.id === outAssetId)
  const inAsset = assets.find((asset) => asset.id === inAssetId)

  const handleSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    const note = values.note.trim()
    const input: CreateConversionInput = {
      date: values.date,
      out_asset_id: values.outAssetId,
      out_quantity: values.outQuantity.trim(),
      in_asset_id: values.inAssetId,
      in_quantity: values.inQuantity.trim(),
      value_usd: optionalAmount(values.valueUsd),
      fee_usd: optionalAmount(values.feeUsd),
      custodian_id: optionalCustodian(values.custodianId),
      note: note === "" ? undefined : note,
    }

    try {
      await createConversion(input)
      toast.success("Conversión guardada.")
      onSaved()
    } catch (error) {
      setFormError(describeInvestmentError(error))
    }
  })

  return (
    <form
      className="flex flex-col gap-4"
      noValidate
      onSubmit={(event) => {
        void handleSubmit(event)
      }}
    >
      {formError ? (
        <Alert variant="destructive">
          <TriangleAlert aria-hidden="true" />
          <AlertTitle>No se pudo guardar</AlertTitle>
          <AlertDescription>{formError}</AlertDescription>
        </Alert>
      ) : null}

      <Card className="gap-5 p-4 lg:p-6">
        <Field data-invalid={Boolean(errors.date)}>
          <FieldLabel htmlFor="conversion-date">Fecha</FieldLabel>
          <Input
            id="conversion-date"
            type="date"
            aria-invalid={Boolean(errors.date)}
            disabled={pending}
            {...form.register("date")}
          />
          <FieldError errors={[errors.date]} />
        </Field>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field data-invalid={Boolean(errors.outAssetId)}>
            <FieldLabel htmlFor="conversion-out-asset">
              Activo que sale
            </FieldLabel>
            <Controller
              control={form.control}
              name="outAssetId"
              render={({ field }) => (
                <AssetCombobox
                  id="conversion-out-asset"
                  label="Activo que sale"
                  assets={assets}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                />
              )}
            />
            <FieldError errors={[errors.outAssetId]} />
          </Field>

          <Field data-invalid={Boolean(errors.outQuantity)}>
            <FieldLabel htmlFor="conversion-out-quantity">
              Cantidad que sale
            </FieldLabel>
            <Controller
              control={form.control}
              name="outQuantity"
              render={({ field }) => (
                <AmountInput
                  id="conversion-out-quantity"
                  suffix={outAsset?.symbol ?? "UNIDADES"}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.outQuantity)}
                />
              )}
            />
            <FieldError errors={[errors.outQuantity]} />
          </Field>
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field data-invalid={Boolean(errors.inAssetId)}>
            <FieldLabel htmlFor="conversion-in-asset">
              Activo que entra
            </FieldLabel>
            <Controller
              control={form.control}
              name="inAssetId"
              render={({ field }) => (
                <AssetCombobox
                  id="conversion-in-asset"
                  label="Activo que entra"
                  assets={assets}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                />
              )}
            />
            <FieldError errors={[errors.inAssetId]} />
          </Field>

          <Field data-invalid={Boolean(errors.inQuantity)}>
            <FieldLabel htmlFor="conversion-in-quantity">
              Cantidad que entra
            </FieldLabel>
            <Controller
              control={form.control}
              name="inQuantity"
              render={({ field }) => (
                <AmountInput
                  id="conversion-in-quantity"
                  suffix={inAsset?.symbol ?? "UNIDADES"}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.inQuantity)}
                />
              )}
            />
            <FieldError errors={[errors.inQuantity]} />
          </Field>
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field data-invalid={Boolean(errors.valueUsd)}>
            <FieldLabel htmlFor="conversion-value">
              Valor de la conversión (USD)
            </FieldLabel>
            <Controller
              control={form.control}
              name="valueUsd"
              render={({ field }) => (
                <AmountInput
                  id="conversion-value"
                  suffix="USD"
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.valueUsd)}
                />
              )}
            />
            <FieldDescription>
              Si lo dejas vacío, la conversión queda sin valorar.
            </FieldDescription>
            <FieldError errors={[errors.valueUsd]} />
          </Field>

          <Field data-invalid={Boolean(errors.feeUsd)}>
            <FieldLabel htmlFor="conversion-fee">
              Comisión (USD)
            </FieldLabel>
            <Controller
              control={form.control}
              name="feeUsd"
              render={({ field }) => (
                <AmountInput
                  id="conversion-fee"
                  suffix="USD"
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.feeUsd)}
                />
              )}
            />
            <FieldError errors={[errors.feeUsd]} />
          </Field>
        </div>

        <Field data-invalid={Boolean(errors.custodianId)}>
          <FieldLabel htmlFor="conversion-custodian">Custodio</FieldLabel>
          <Controller
            control={form.control}
            name="custodianId"
            render={({ field }) => (
              <CustodianSelect
                id="conversion-custodian"
                label="Custodio"
                value={field.value}
                onChange={field.onChange}
                custodians={custodians}
                allowUnassigned
              />
            )}
          />
          <FieldError errors={[errors.custodianId]} />
        </Field>

        <Field data-invalid={Boolean(errors.note)}>
          <FieldLabel htmlFor="conversion-note">Nota</FieldLabel>
          <Textarea
            id="conversion-note"
            aria-invalid={Boolean(errors.note)}
            disabled={pending}
            placeholder="Nota opcional."
            {...form.register("note")}
          />
          <FieldError errors={[errors.note]} />
        </Field>
      </Card>

      <FormActions>
        {onCancel ? (
          <Button
            type="button"
            variant="outline"
            disabled={pending}
            onClick={onCancel}
          >
            Cancelar
          </Button>
        ) : null}
        <Button type="submit" disabled={pending} aria-busy={pending}>
          {pending ? <Spinner /> : null}
          Guardar
        </Button>
      </FormActions>
    </form>
  )
}

export { ConversionForm }
