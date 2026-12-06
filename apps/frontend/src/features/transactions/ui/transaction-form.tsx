"use client"

import * as React from "react"
import { zodResolver } from "@hookform/resolvers/zod"
import { LockKeyhole, TriangleAlert } from "lucide-react"
import { Controller, useForm, useWatch } from "react-hook-form"

import {
  AmountInput,
  SourceBadge,
  StatusBadge,
} from "@/components/atoms"
import { FormActions } from "@/components/molecules"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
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
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { useOnlineStatus } from "@/hooks/use-online-status"

import type {
  CatalogOption,
  CustodianOption,
  TransactionDto,
} from "../api/types"
import { describeTransactionError } from "../domain/errors"
import { todayIsoDate } from "../domain/format"
import {
  transactionFormSchema,
  type TransactionFormValues,
} from "../domain/schemas"
import {
  MAX_NOTE_LENGTH,
  TRANSACTION_SOURCE_LABELS,
  TRANSACTION_STATUS_LABELS,
  TRANSACTION_TYPE_LABELS,
  isImportedSource,
  type TransactionType,
} from "../domain/types"
import { TRANSACTION_COPY, TRANSACTION_TYPE_ORDER } from "./transaction-copy"

type TransactionFormSubmitOptions = {
  saveAndAdd: boolean
}

type TransactionFormProps = {
  mode: "create" | "edit"
  transaction?: TransactionDto | null
  initialType?: TransactionType
  categories: CatalogOption[]
  custodians: CustodianOption[]
  optionsStatus: "loading" | "success" | "error"
  onRetryOptions?: () => void
  onSubmit: (
    values: TransactionFormValues,
    options: TransactionFormSubmitOptions
  ) => Promise<void>
  onCancel?: () => void
}

function defaultValues(
  mode: "create" | "edit",
  transaction: TransactionDto | null | undefined,
  initialType: TransactionType | undefined
): TransactionFormValues {
  if (mode === "edit" && transaction) {
    return {
      type: transaction.type,
      amount: transaction.amount,
      date: transaction.date,
      categoryId: transaction.category_id,
      custodianId: transaction.custodian_id,
      custodianToId: transaction.custodian_to_id,
      note: transaction.note ?? "",
    }
  }

  return {
    type: initialType ?? "expense",
    amount: "",
    date: todayIsoDate(),
    categoryId: null,
    custodianId: null,
    custodianToId: null,
    note: "",
  }
}

function TransactionForm({
  mode,
  transaction,
  initialType,
  categories,
  custodians,
  optionsStatus,
  onRetryOptions,
  onSubmit,
  onCancel,
}: TransactionFormProps) {
  const online = useOnlineStatus()
  const [formError, setFormError] = React.useState<string | null>(null)
  const [intent, setIntent] = React.useState<"save" | "save-and-add">("save")

  const form = useForm<TransactionFormValues>({
    resolver: zodResolver(transactionFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: defaultValues(mode, transaction, initialType),
  })

  const pending = form.formState.isSubmitting
  const { errors } = form.formState
  const type = useWatch({ control: form.control, name: "type" })
  const locked =
    mode === "edit" && transaction
      ? isImportedSource(transaction.source)
      : false
  const optionsReady = optionsStatus === "success"
  const lockedFields = locked || pending

  const changeType = (next: TransactionType) => {
    form.setValue("type", next, {
      shouldValidate: form.formState.isSubmitted,
    })
    if (next === "transfer") {
      form.setValue("categoryId", null, {
        shouldValidate: form.formState.isSubmitted,
      })
    } else {
      form.setValue("custodianToId", null, {
        shouldValidate: form.formState.isSubmitted,
      })
    }
  }

  const handleSubmit = form.handleSubmit(async (values, event) => {
    setFormError(null)
    const nativeEvent = event?.nativeEvent
    const submitter =
      nativeEvent instanceof SubmitEvent ? nativeEvent.submitter : null
    const saveAndAdd =
      mode === "create" &&
      submitter instanceof HTMLButtonElement &&
      submitter.value === "save-and-add"
    try {
      await onSubmit(values, { saveAndAdd })
      if (saveAndAdd) {
        form.reset({
          type: values.type,
          amount: "",
          date: values.date,
          categoryId: null,
          custodianId: null,
          custodianToId: null,
          note: "",
        })
      }
    } catch (error) {
      setFormError(describeTransactionError(error))
    }
  })

  return (
    <form
      noValidate
      className="flex flex-col gap-4"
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

      {!online ? (
        <Alert>
          <AlertTitle>{TRANSACTION_COPY.offlineNotice}</AlertTitle>
        </Alert>
      ) : null}

      {locked ? (
        <Alert>
          <LockKeyhole aria-hidden="true" />
          <AlertTitle>{TRANSACTION_COPY.lockedHint}</AlertTitle>
        </Alert>
      ) : null}

      {optionsStatus === "error" ? (
        <Alert variant="destructive">
          <TriangleAlert aria-hidden="true" />
          <AlertTitle>{TRANSACTION_COPY.optionsError}</AlertTitle>
          {onRetryOptions ? (
            <AlertDescription>
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={onRetryOptions}
              >
                Reintentar
              </Button>
            </AlertDescription>
          ) : null}
        </Alert>
      ) : null}

      <div className="flex flex-wrap items-center gap-2">
        <SourceBadge>
          {mode === "edit" && transaction
            ? TRANSACTION_SOURCE_LABELS[transaction.source]
            : TRANSACTION_SOURCE_LABELS.manual}
        </SourceBadge>
        {mode === "edit" && transaction ? (
          <StatusBadge
            tone={transaction.status === "pending" ? "warning" : "success"}
          >
            {TRANSACTION_STATUS_LABELS[transaction.status]}
          </StatusBadge>
        ) : null}
      </div>

      <div className="flex flex-col gap-5 rounded-xl border border-border bg-card p-4 lg:p-6">
        <Field data-invalid={Boolean(errors.type)}>
          <FieldLabel>Tipo</FieldLabel>
          <Controller
            control={form.control}
            name="type"
            render={({ field }) => (
              <ToggleGroup
                type="single"
                value={field.value}
                onValueChange={(value) => {
                  if (value) changeType(value as TransactionType)
                }}
                disabled={lockedFields}
                aria-label="Tipo"
              >
                {TRANSACTION_TYPE_ORDER.map((option) => (
                  <ToggleGroupItem
                    key={option}
                    value={option}
                    aria-label={TRANSACTION_TYPE_LABELS[option]}
                  >
                    {TRANSACTION_TYPE_LABELS[option]}
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            )}
          />
          <FieldError errors={[errors.type]} />
        </Field>

        <Field data-invalid={Boolean(errors.amount)}>
          <FieldLabel htmlFor="transaction-amount">Monto</FieldLabel>
          <AmountInput
            id="transaction-amount"
            aria-invalid={Boolean(errors.amount)}
            disabled={lockedFields}
            {...form.register("amount")}
          />
          <FieldDescription>MXN · máximo 2 decimales.</FieldDescription>
          <FieldError errors={[errors.amount]} />
        </Field>

        <Field data-invalid={Boolean(errors.date)}>
          <FieldLabel htmlFor="transaction-date">Fecha</FieldLabel>
          <Input
            id="transaction-date"
            type="date"
            aria-invalid={Boolean(errors.date)}
            disabled={lockedFields}
            {...form.register("date")}
          />
          <FieldError errors={[errors.date]} />
        </Field>

        {type === "transfer" ? (
          <div className="grid gap-5 sm:grid-cols-2">
            <Field data-invalid={Boolean(errors.custodianId)}>
              <FieldLabel htmlFor="transaction-custodian-from">Desde</FieldLabel>
              <Controller
                control={form.control}
                name="custodianId"
                render={({ field }) => (
                  <Select
                    value={field.value ?? undefined}
                    onValueChange={field.onChange}
                    disabled={lockedFields || !optionsReady}
                  >
                    <SelectTrigger
                      id="transaction-custodian-from"
                      className="w-full"
                      aria-label="Desde"
                      aria-invalid={Boolean(errors.custodianId)}
                    >
                      <SelectValue placeholder="Selecciona un custodio" />
                    </SelectTrigger>
                    <SelectContent>
                      {custodians.map((custodian) => (
                        <SelectItem key={custodian.id} value={custodian.id}>
                          {custodian.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError errors={[errors.custodianId]} />
            </Field>

            <Field data-invalid={Boolean(errors.custodianToId)}>
              <FieldLabel htmlFor="transaction-custodian-to">Hacia</FieldLabel>
              <Controller
                control={form.control}
                name="custodianToId"
                render={({ field }) => (
                  <Select
                    value={field.value ?? undefined}
                    onValueChange={field.onChange}
                    disabled={lockedFields || !optionsReady}
                  >
                    <SelectTrigger
                      id="transaction-custodian-to"
                      className="w-full"
                      aria-label="Hacia"
                      aria-invalid={Boolean(errors.custodianToId)}
                    >
                      <SelectValue placeholder="Selecciona un custodio" />
                    </SelectTrigger>
                    <SelectContent>
                      {custodians.map((custodian) => (
                        <SelectItem key={custodian.id} value={custodian.id}>
                          {custodian.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError errors={[errors.custodianToId]} />
            </Field>
          </div>
        ) : (
          <>
            <Field data-invalid={Boolean(errors.categoryId)}>
              <FieldLabel htmlFor="transaction-category">Categoría</FieldLabel>
              <Controller
                control={form.control}
                name="categoryId"
                render={({ field }) => (
                  <Select
                    value={field.value ?? "none"}
                    onValueChange={(next) =>
                      field.onChange(next === "none" ? null : next)
                    }
                    disabled={pending || !optionsReady}
                  >
                    <SelectTrigger
                      id="transaction-category"
                      className="w-full"
                      aria-label="Categoría"
                      aria-invalid={Boolean(errors.categoryId)}
                    >
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="none">Sin categoría</SelectItem>
                      {categories.map((category) => (
                        <SelectItem key={category.id} value={category.id}>
                          {category.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError errors={[errors.categoryId]} />
            </Field>

            <Field data-invalid={Boolean(errors.custodianId)}>
              <FieldLabel htmlFor="transaction-custodian">Custodio</FieldLabel>
              <Controller
                control={form.control}
                name="custodianId"
                render={({ field }) => (
                  <Select
                    value={field.value ?? "none"}
                    onValueChange={(next) =>
                      field.onChange(next === "none" ? null : next)
                    }
                    disabled={lockedFields || !optionsReady}
                  >
                    <SelectTrigger
                      id="transaction-custodian"
                      className="w-full"
                      aria-label="Custodio"
                      aria-invalid={Boolean(errors.custodianId)}
                    >
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="none">Sin custodio</SelectItem>
                      {custodians.map((custodian) => (
                        <SelectItem key={custodian.id} value={custodian.id}>
                          {custodian.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError errors={[errors.custodianId]} />
            </Field>
          </>
        )}

        <Field data-invalid={Boolean(errors.note)}>
          <FieldLabel htmlFor="transaction-note">Nota</FieldLabel>
          <Textarea
            id="transaction-note"
            rows={3}
            maxLength={MAX_NOTE_LENGTH}
            aria-invalid={Boolean(errors.note)}
            disabled={pending}
            {...form.register("note")}
          />
          <FieldDescription>
            Máximo {MAX_NOTE_LENGTH} caracteres.
          </FieldDescription>
          <FieldError errors={[errors.note]} />
        </Field>
      </div>

      <FormActions>
        {onCancel ? (
          <Button
            type="button"
            variant="outline"
            disabled={pending}
            onClick={onCancel}
          >
            {TRANSACTION_COPY.cancel}
          </Button>
        ) : null}
        {mode === "create" ? (
          <Button
            type="submit"
            name="intent"
            value="save-and-add"
            variant="outline"
            disabled={pending || !online}
            aria-busy={pending}
            onClick={() => setIntent("save-and-add")}
          >
            {pending && intent === "save-and-add" ? <Spinner /> : null}
            {TRANSACTION_COPY.saveAndAdd}
          </Button>
        ) : null}
        <Button
          type="submit"
          name="intent"
          value="save"
          disabled={pending || !online}
          aria-busy={pending}
          onClick={() => setIntent("save")}
        >
          {pending && intent === "save" ? <Spinner /> : null}
          {mode === "edit"
            ? TRANSACTION_COPY.saveChanges
            : TRANSACTION_COPY.save}
        </Button>
      </FormActions>
    </form>
  )
}

export { TransactionForm }
export type { TransactionFormSubmitOptions }
