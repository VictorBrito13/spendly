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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Spinner } from "@/components/ui/spinner"
import { Textarea } from "@/components/ui/textarea"

import { createOperation, updateOperation } from "../api/client"
import type {
  AssetOption,
  CreateOperationInput,
  CustodianOption,
  InvestmentOperation,
  UpdateOperationInput,
} from "../api/types"
import { describeInvestmentError } from "../domain/errors"
import { todayIsoDate } from "../domain/format"
import {
  CREATE_MODE_LABELS,
  FORM_OP_TYPES,
  UNASSIGNED,
  isFormOpType,
  type FormOpType,
} from "../domain/investment"
import {
  operationFormSchema,
  optionalAmount,
  optionalCustodian,
  type OperationFormValues,
} from "../domain/schemas"
import { AssetCombobox } from "./asset-combobox"
import { CustodianSelect } from "./custodian-select"

type InvestmentOpFormProps = {
  mode: "create" | "edit"
  initialType?: FormOpType
  operation?: InvestmentOperation
  assets: AssetOption[]
  custodians: CustodianOption[]
  showTypeSelector?: boolean
  onSaved: () => void
  onCancel?: () => void
}

function initialValues(
  operation: InvestmentOperation | undefined,
  initialType: FormOpType
): OperationFormValues {
  if (!operation) {
    return {
      type: initialType,
      assetId: "",
      quantity: "",
      fiatAmount: "",
      priceUsd: "",
      feeUsd: "",
      date: todayIsoDate(),
      custodianId: UNASSIGNED,
      custodianToId: "",
      note: "",
    }
  }

  return {
    type: isFormOpType(operation.type) ? operation.type : "buy",
    assetId: operation.asset_id,
    quantity: operation.quantity,
    fiatAmount: operation.fiat_amount ?? "",
    priceUsd: operation.price_usd ?? "",
    feeUsd: operation.fee_usd === "0" ? "" : operation.fee_usd,
    date: operation.date,
    custodianId: operation.custodian_id ?? UNASSIGNED,
    custodianToId: operation.custodian_to_id ?? "",
    note: operation.note ?? "",
  }
}

function buildCreateInput(
  values: OperationFormValues,
  type: FormOpType
): CreateOperationInput {
  const userNote = values.note.trim()
  const input: CreateOperationInput = {
    date: values.date,
    asset_id: values.assetId,
    type,
    quantity: values.quantity.trim(),
    fiat_currency: "MXN",
    custodian_id: optionalCustodian(values.custodianId),
    note: userNote === "" ? undefined : userNote,
  }

  if (type === "transfer") {
    input.custodian_to_id = values.custodianToId
    return input
  }

  if (type !== "bonus" && type !== "yield") {
    input.fiat_amount = optionalAmount(values.fiatAmount)
    input.price_usd = optionalAmount(values.priceUsd)
  }

  const fee = optionalAmount(values.feeUsd)
  if (fee !== undefined) input.fee_usd = fee
  return input
}

function buildUpdateInput(values: OperationFormValues): UpdateOperationInput {
  const type = values.type
  const userNote = values.note.trim()
  const isTrade = type !== "transfer"

  return {
    date: values.date,
    asset_id: values.assetId,
    type,
    quantity: values.quantity.trim(),
    fiat_amount:
      isTrade && type !== "bonus" && type !== "yield"
        ? optionalAmount(values.fiatAmount) ?? null
        : null,
    fiat_currency: "MXN",
    price_usd:
      isTrade && type !== "bonus" && type !== "yield"
        ? optionalAmount(values.priceUsd) ?? null
        : null,
    fee_usd: optionalAmount(values.feeUsd) ?? "0",
    custodian_id: optionalCustodian(values.custodianId) ?? null,
    custodian_to_id:
      type === "transfer" ? values.custodianToId || null : null,
    note: userNote === "" ? null : userNote,
  }
}

function InvestmentOpForm({
  mode,
  initialType = "buy",
  operation,
  assets,
  custodians,
  showTypeSelector = true,
  onSaved,
  onCancel,
}: InvestmentOpFormProps) {
  const form = useForm<OperationFormValues>({
    resolver: zodResolver(operationFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: initialValues(operation, initialType),
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const type = useWatch({ control: form.control, name: "type" })
  const assetId = useWatch({ control: form.control, name: "assetId" })
  const pending = form.formState.isSubmitting
  const { errors } = form.formState
  const selectedAsset = assets.find((asset) => asset.id === assetId)
  const isTransfer = type === "transfer"
  const isAdjustment = type === "adjustment"
  const isZeroCost = type === "bonus" || type === "yield"

  const handleSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    try {
      if (mode === "edit" && operation) {
        await updateOperation(operation.id, buildUpdateInput(values))
        toast.success("Operación actualizada.")
      } else {
        await createOperation(buildCreateInput(values, values.type))
        toast.success("Operación guardada.")
      }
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
        {showTypeSelector ? (
          <Field data-invalid={Boolean(errors.type)}>
            <FieldLabel htmlFor="investment-type">
              Tipo de operación
            </FieldLabel>
            <Controller
              control={form.control}
              name="type"
              render={({ field }) => (
                <Select
                  value={field.value}
                  onValueChange={(value) => {
                    if (isFormOpType(value)) field.onChange(value)
                  }}
                >
                  <SelectTrigger
                    id="investment-type"
                    aria-label="Tipo de operación"
                    className="w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {FORM_OP_TYPES.map((option) => (
                      <SelectItem key={option} value={option}>
                        {CREATE_MODE_LABELS[option]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <FieldError errors={[errors.type]} />
          </Field>
        ) : null}

        <div className="grid gap-4 sm:grid-cols-2">
          <Field data-invalid={Boolean(errors.assetId)}>
            <FieldLabel htmlFor="investment-asset">Activo</FieldLabel>
            <Controller
              control={form.control}
              name="assetId"
              render={({ field }) => (
                <AssetCombobox
                  id="investment-asset"
                  label="Activo"
                  assets={assets}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                />
              )}
            />
            <FieldError errors={[errors.assetId]} />
          </Field>

          <Field data-invalid={Boolean(errors.date)}>
            <FieldLabel htmlFor="investment-date">Fecha</FieldLabel>
            <Input
              id="investment-date"
              type="date"
              aria-invalid={Boolean(errors.date)}
              disabled={pending}
              {...form.register("date")}
            />
            <FieldError errors={[errors.date]} />
          </Field>
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field data-invalid={Boolean(errors.quantity)}>
            <FieldLabel htmlFor="investment-quantity">Cantidad</FieldLabel>
            <Controller
              control={form.control}
              name="quantity"
              render={({ field }) => (
                <AmountInput
                  id="investment-quantity"
                  suffix={selectedAsset?.symbol ?? "UNIDADES"}
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.quantity)}
                />
              )}
            />
            {isAdjustment ? (
              <FieldDescription>
                Usa un número negativo para reducir la posición.
              </FieldDescription>
            ) : null}
            <FieldError errors={[errors.quantity]} />
          </Field>

          <Field data-invalid={Boolean(errors.feeUsd)}>
            <FieldLabel htmlFor="investment-fee">Comisión (USD)</FieldLabel>
            <Controller
              control={form.control}
              name="feeUsd"
              render={({ field }) => (
                <AmountInput
                  id="investment-fee"
                  suffix="USD"
                  value={field.value}
                  onChange={field.onChange}
                  disabled={pending}
                  aria-invalid={Boolean(errors.feeUsd)}
                />
              )}
            />
            <FieldDescription>
              Se reporta aparte y no cambia la ganancia o pérdida.
            </FieldDescription>
            <FieldError errors={[errors.feeUsd]} />
          </Field>
        </div>

        {!isTransfer && !isZeroCost ? (
          <div className="grid gap-4 sm:grid-cols-3">
            <Field data-invalid={Boolean(errors.fiatAmount)}>
              <FieldLabel htmlFor="investment-fiat">
                Monto en pesos
              </FieldLabel>
              <Controller
                control={form.control}
                name="fiatAmount"
                render={({ field }) => (
                  <AmountInput
                    id="investment-fiat"
                    suffix="MXN"
                    value={field.value}
                    onChange={field.onChange}
                    disabled={pending}
                    aria-invalid={Boolean(errors.fiatAmount)}
                  />
                )}
              />
              <FieldError errors={[errors.fiatAmount]} />
            </Field>

            <Field>
              <FieldLabel htmlFor="investment-currency">Moneda</FieldLabel>
              <Select value="MXN" disabled>
                <SelectTrigger
                  id="investment-currency"
                  aria-label="Moneda"
                  className="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="MXN">MXN</SelectItem>
                </SelectContent>
              </Select>
              <FieldDescription>
                Por ahora solo operamos en pesos mexicanos.
              </FieldDescription>
            </Field>

            <Field data-invalid={Boolean(errors.priceUsd)}>
              <FieldLabel htmlFor="investment-price">
                Precio del activo (USD)
              </FieldLabel>
              <Controller
                control={form.control}
                name="priceUsd"
                render={({ field }) => (
                  <AmountInput
                    id="investment-price"
                    suffix="USD"
                    value={field.value}
                    onChange={field.onChange}
                    disabled={pending}
                    aria-invalid={Boolean(errors.priceUsd)}
                  />
                )}
              />
              <FieldDescription>
                Si lo dejas vacío, se usa el precio histórico.
              </FieldDescription>
              <FieldError errors={[errors.priceUsd]} />
            </Field>
          </div>
        ) : null}

        {isTransfer ? (
          <div className="grid gap-4 sm:grid-cols-2">
            <Field data-invalid={Boolean(errors.custodianId)}>
              <FieldLabel htmlFor="investment-custodian-from">
                Custodio origen
              </FieldLabel>
              <Controller
                control={form.control}
                name="custodianId"
                render={({ field }) => (
                  <CustodianSelect
                    id="investment-custodian-from"
                    label="Custodio origen"
                    value={field.value === UNASSIGNED ? "" : field.value}
                    onChange={field.onChange}
                    custodians={custodians}
                  />
                )}
              />
              <FieldError errors={[errors.custodianId]} />
            </Field>

            <Field data-invalid={Boolean(errors.custodianToId)}>
              <FieldLabel htmlFor="investment-custodian-to">
                Custodio destino
              </FieldLabel>
              <Controller
                control={form.control}
                name="custodianToId"
                render={({ field }) => (
                  <CustodianSelect
                    id="investment-custodian-to"
                    label="Custodio destino"
                    value={field.value}
                    onChange={field.onChange}
                    custodians={custodians}
                  />
                )}
              />
              <FieldError errors={[errors.custodianToId]} />
            </Field>
          </div>
        ) : (
          <Field data-invalid={Boolean(errors.custodianId)}>
            <FieldLabel htmlFor="investment-custodian">Custodio</FieldLabel>
            <Controller
              control={form.control}
              name="custodianId"
              render={({ field }) => (
                <CustodianSelect
                  id="investment-custodian"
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
        )}

        <Field data-invalid={Boolean(errors.note)}>
          <FieldLabel htmlFor="investment-note">
            {isAdjustment ? "Motivo del ajuste" : "Nota"}
          </FieldLabel>
          <Textarea
            id="investment-note"
            aria-invalid={Boolean(errors.note)}
            disabled={pending}
            placeholder={
              isAdjustment
                ? "Explica por qué ajustas la posición."
                : "Nota opcional."
            }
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
          {mode === "edit" ? "Guardar cambios" : "Guardar"}
        </Button>
      </FormActions>
    </form>
  )
}

export { InvestmentOpForm }
