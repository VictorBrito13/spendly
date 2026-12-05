"use client"

import * as React from "react"
import { zodResolver } from "@hookform/resolvers/zod"
import { TriangleAlert } from "lucide-react"
import { Controller, useForm, useWatch } from "react-hook-form"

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
  FieldContent,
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
import { Switch } from "@/components/ui/switch"
import { useIsMobile } from "@/hooks/use-mobile"

import { describeCatalogError } from "../api/errors"
import type {
  AssetRecord,
  CatalogCreateInput,
  CatalogRecord,
  CatalogUpdateInput,
  CategoryRecord,
  CustodianRecord,
} from "../api/types"
import {
  ASSET_CLASSES,
  ASSET_CLASS_LABELS,
  ASSET_KIND_LABELS,
  CUSTODIAN_TYPES,
  CUSTODIAN_TYPE_LABELS,
  assetKindsFor,
  defaultDecimals,
  type AssetClass,
  type AssetKind,
  type CatalogKind,
} from "../domain/catalog"
import {
  assetFormSchema,
  categoryFormSchema,
  custodianFormSchema,
  type AssetFormValues,
  type CategoryFormValues,
  type CustodianFormValues,
} from "../domain/schemas"
import { CATALOG_COPY } from "./catalog-copy"

type CatalogFormProps = {
  kind: CatalogKind
  mode: "create" | "edit"
  entry?: CatalogRecord | null
  open: boolean
  onOpenChange: (open: boolean) => void
  onSubmit: (input: CatalogCreateInput | CatalogUpdateInput) => Promise<void>
}

type FormBodyProps = {
  onCancel: () => void
  onSubmit: (input: CatalogCreateInput | CatalogUpdateInput) => Promise<void>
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

function FormFooter({
  pending,
  onCancel,
}: {
  pending: boolean
  onCancel: () => void
}) {
  return (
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
  )
}

function CategoryForm({
  entry,
  onCancel,
  onSubmit,
}: FormBodyProps & { entry?: CategoryRecord | null }) {
  const form = useForm<CategoryFormValues>({
    resolver: zodResolver(categoryFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: {
      name: entry?.name ?? "",
      countsAsRealSpending: entry?.counts_as_real_spending ?? true,
    },
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const pending = form.formState.isSubmitting
  const { errors } = form.formState

  const handleSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    try {
      await onSubmit({
        name: values.name,
        counts_as_real_spending: values.countsAsRealSpending,
      })
    } catch (error) {
      setFormError(describeCatalogError(error))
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
      {formError ? <FormError message={formError} /> : null}

      <Field data-invalid={Boolean(errors.name)}>
        <FieldLabel htmlFor="category-name">Nombre</FieldLabel>
        <Input
          id="category-name"
          autoComplete="off"
          aria-invalid={Boolean(errors.name)}
          disabled={pending}
          {...form.register("name")}
        />
        <FieldError errors={[errors.name]} />
      </Field>

      <Controller
        control={form.control}
        name="countsAsRealSpending"
        render={({ field }) => (
          <Field orientation="horizontal">
            <FieldContent>
              <FieldLabel htmlFor="category-real-spending">
                Cuenta como gasto real
              </FieldLabel>
              <FieldDescription>
                Se incluye en los gastos reales de los reportes.
              </FieldDescription>
            </FieldContent>
            <Switch
              id="category-real-spending"
              aria-label="Cuenta como gasto real"
              checked={field.value}
              onCheckedChange={field.onChange}
              disabled={pending}
            />
          </Field>
        )}
      />

      <FormFooter pending={pending} onCancel={onCancel} />
    </form>
  )
}

function CustodianForm({
  entry,
  onCancel,
  onSubmit,
}: FormBodyProps & { entry?: CustodianRecord | null }) {
  const form = useForm<CustodianFormValues>({
    resolver: zodResolver(custodianFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: {
      name: entry?.name ?? "",
      type: entry?.type ?? "bank",
      active: entry?.active ?? true,
    },
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const pending = form.formState.isSubmitting
  const { errors } = form.formState

  const handleSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    try {
      await onSubmit({
        name: values.name,
        type: values.type,
        active: values.active,
      })
    } catch (error) {
      setFormError(describeCatalogError(error))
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
      {formError ? <FormError message={formError} /> : null}

      <Field data-invalid={Boolean(errors.name)}>
        <FieldLabel htmlFor="custodian-name">Nombre</FieldLabel>
        <Input
          id="custodian-name"
          autoComplete="off"
          aria-invalid={Boolean(errors.name)}
          disabled={pending}
          {...form.register("name")}
        />
        <FieldError errors={[errors.name]} />
      </Field>

      <Field data-invalid={Boolean(errors.type)}>
        <FieldLabel htmlFor="custodian-type">Tipo</FieldLabel>
        <Controller
          control={form.control}
          name="type"
          render={({ field }) => (
            <Select
              value={field.value}
              onValueChange={field.onChange}
              disabled={pending}
            >
              <SelectTrigger
                id="custodian-type"
                className="w-full"
                aria-label="Tipo"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {CUSTODIAN_TYPES.map((type) => (
                  <SelectItem key={type} value={type}>
                    {CUSTODIAN_TYPE_LABELS[type]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError errors={[errors.type]} />
      </Field>

      <Controller
        control={form.control}
        name="active"
        render={({ field }) => (
          <Field orientation="horizontal">
            <FieldContent>
              <FieldLabel htmlFor="custodian-active">Activo</FieldLabel>
              <FieldDescription>
                Los custodios inactivos no se ofrecen en formularios nuevos.
              </FieldDescription>
            </FieldContent>
            <Switch
              id="custodian-active"
              aria-label="Activo"
              checked={field.value}
              onCheckedChange={field.onChange}
              disabled={pending}
            />
          </Field>
        )}
      />

      <FormFooter pending={pending} onCancel={onCancel} />
    </form>
  )
}

function AssetForm({
  entry,
  onCancel,
  onSubmit,
}: FormBodyProps & { entry?: AssetRecord | null }) {
  const form = useForm<AssetFormValues>({
    resolver: zodResolver(assetFormSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: {
      symbol: entry?.symbol ?? "",
      class: entry?.class ?? "fiat",
      kind: entry?.kind ?? null,
      decimals: entry?.decimals ?? 2,
    },
  })
  const [formError, setFormError] = React.useState<string | null>(null)
  const pending = form.formState.isSubmitting
  const { errors } = form.formState
  const watchedClass = useWatch({ control: form.control, name: "class" })
  const assetClass = watchedClass ?? "fiat"
  const kindOptions = assetKindsFor(assetClass)

  const handleSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    try {
      await onSubmit({
        symbol: values.symbol,
        class: values.class,
        kind: values.class === "fiat" ? null : values.kind,
        decimals: values.decimals,
      })
    } catch (error) {
      setFormError(describeCatalogError(error))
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
      {formError ? <FormError message={formError} /> : null}

      <Field data-invalid={Boolean(errors.symbol)}>
        <FieldLabel htmlFor="asset-symbol">Símbolo</FieldLabel>
        <Controller
          control={form.control}
          name="symbol"
          render={({ field }) => (
            <Input
              id="asset-symbol"
              autoComplete="off"
              autoCapitalize="characters"
              aria-invalid={Boolean(errors.symbol)}
              disabled={pending}
              value={field.value}
              name={field.name}
              ref={field.ref}
              onBlur={field.onBlur}
              onChange={(event) =>
                field.onChange(event.target.value.toUpperCase())
              }
            />
          )}
        />
        <FieldDescription>
          De 1 a 20 caracteres: A-Z, 0-9, punto, guion y guion bajo.
        </FieldDescription>
        <FieldError errors={[errors.symbol]} />
      </Field>

      <Field data-invalid={Boolean(errors.class)}>
        <FieldLabel htmlFor="asset-class">Clase</FieldLabel>
        <Controller
          control={form.control}
          name="class"
          render={({ field }) => (
            <Select
              value={field.value}
              disabled={pending}
              onValueChange={(value) => {
                const nextClass = value as AssetClass
                field.onChange(nextClass)
                form.setValue("kind", assetKindsFor(nextClass)[0] ?? null, {
                  shouldValidate: form.formState.isSubmitted,
                })
                form.setValue("decimals", defaultDecimals(nextClass), {
                  shouldValidate: form.formState.isSubmitted,
                })
              }}
            >
              <SelectTrigger
                id="asset-class"
                className="w-full"
                aria-label="Clase"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {ASSET_CLASSES.map((assetClassOption) => (
                  <SelectItem key={assetClassOption} value={assetClassOption}>
                    {ASSET_CLASS_LABELS[assetClassOption]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError errors={[errors.class]} />
      </Field>

      {kindOptions.length > 0 ? (
        <Field data-invalid={Boolean(errors.kind)}>
          <FieldLabel htmlFor="asset-kind">Tipo</FieldLabel>
          <Controller
            control={form.control}
            name="kind"
            render={({ field }) => (
              <Select
                value={field.value ?? undefined}
                onValueChange={(value) => field.onChange(value as AssetKind)}
                disabled={pending}
              >
                <SelectTrigger
                  id="asset-kind"
                  className="w-full"
                  aria-label="Tipo"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {kindOptions.map((kind) => (
                    <SelectItem key={kind} value={kind}>
                      {ASSET_KIND_LABELS[kind]}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          />
          <FieldError errors={[errors.kind]} />
        </Field>
      ) : (
        <FieldDescription>
          Los activos fiat usan 2 decimales y no llevan tipo.
        </FieldDescription>
      )}

      <Field data-invalid={Boolean(errors.decimals)}>
        <FieldLabel htmlFor="asset-decimals">Decimales</FieldLabel>
        <Controller
          control={form.control}
          name="decimals"
          render={({ field }) => (
            <Select
              value={String(field.value)}
              onValueChange={(value) => field.onChange(Number(value))}
              disabled={pending || assetClass === "fiat"}
            >
              <SelectTrigger
                id="asset-decimals"
                className="w-full"
                aria-label="Decimales"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {Array.from({ length: 9 }, (_, value) => (
                  <SelectItem key={value} value={String(value)}>
                    {value}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError errors={[errors.decimals]} />
      </Field>

      <FormFooter pending={pending} onCancel={onCancel} />
    </form>
  )
}

function formTitle(kind: CatalogKind, mode: "create" | "edit") {
  const singular = CATALOG_COPY[kind].singular
  if (mode === "edit") return `Editar ${singular}`
  return kind === "categories" ? `Nueva ${singular}` : `Nuevo ${singular}`
}

function CatalogForm({
  kind,
  mode,
  entry,
  open,
  onOpenChange,
  onSubmit,
}: CatalogFormProps) {
  const isMobile = useIsMobile()

  if (!open) return null

  const title = formTitle(kind, mode)
  const description =
    mode === "create"
      ? "Los cambios se aplican a toda la app."
      : "Actualiza los datos de este registro."
  const onCancel = () => onOpenChange(false)

  const form =
    kind === "categories" ? (
      <CategoryForm
        entry={entry as CategoryRecord | null | undefined}
        onCancel={onCancel}
        onSubmit={onSubmit}
      />
    ) : kind === "custodians" ? (
      <CustodianForm
        entry={entry as CustodianRecord | null | undefined}
        onCancel={onCancel}
        onSubmit={onSubmit}
      />
    ) : (
      <AssetForm
        entry={entry as AssetRecord | null | undefined}
        onCancel={onCancel}
        onSubmit={onSubmit}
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

export { CatalogForm }
