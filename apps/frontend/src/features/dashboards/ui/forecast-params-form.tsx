"use client"

import * as React from "react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Slider } from "@/components/ui/slider"

import { describeDashboardError } from "../domain/errors"
import {
  formValuesFromResponse,
  requestFromFormValues,
  validateForecastParamsForm,
  type ForecastParamsResponse,
} from "../domain/params"
import type { ForecastParamsFormValues } from "../domain/schemas"
import type { ForecastParamsRequest } from "../api/types"

type FieldName = keyof ForecastParamsFormValues

function sanitizeNumeric(value: string, allowNegative: boolean): string {
  const cleaned = value.replace(/[^0-9.-]/g, "")
  const negative = allowNegative && cleaned.startsWith("-")
  const unsigned = cleaned.replace(/-/g, "")
  const dot = unsigned.indexOf(".")
  const normalized =
    dot === -1
      ? unsigned
      : `${unsigned.slice(0, dot)}.${unsigned.slice(dot + 1).replace(/\./g, "")}`
  return `${negative ? "-" : ""}${normalized}`
}

type ParameterFieldProps = {
  id: string
  label: string
  description: string
  value: string
  suffix: string
  error?: string
  min?: number
  max?: number
  step?: number
  showSlider?: boolean
  onChange: (value: string) => void
}

function ParameterField({
  id,
  label,
  description,
  value,
  suffix,
  error,
  min,
  max = 0,
  step,
  showSlider,
  onChange,
}: ParameterFieldProps) {
  const sliderValue = Number(value)
  const allowNegative = typeof min === "number" && min < 0
  return (
    <Field data-invalid={error ? "true" : undefined}>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <div className="flex items-center gap-2">
        <Input
          id={id}
          inputMode="decimal"
          value={value}
          aria-invalid={error ? true : undefined}
          className="tabular-nums"
          onChange={(event) =>
            onChange(sanitizeNumeric(event.target.value, allowNegative))
          }
        />
        <span className="min-w-6 text-sm text-muted-foreground">{suffix}</span>
      </div>
      {showSlider ? (
        <Slider
          aria-label={`Ajustar ${label}`}
          value={[Number.isFinite(sliderValue) ? sliderValue : 0]}
          min={min}
          max={max}
          step={step ?? 1}
          onValueChange={(next) => {
            const [amount] = next
            if (typeof amount === "number") onChange(String(amount))
          }}
        />
      ) : null}
      <FieldDescription>{description}</FieldDescription>
      {error ? <FieldError>{error}</FieldError> : null}
    </Field>
  )
}

type ForecastParamsFormProps = {
  params: ForecastParamsResponse
  onSave: (input: ForecastParamsRequest) => Promise<void>
}

function ForecastParamsForm({ params, onSave }: ForecastParamsFormProps) {
  const [values, setValues] = React.useState<ForecastParamsFormValues>(() =>
    formValuesFromResponse(params)
  )
  const [errors, setErrors] = React.useState<Partial<Record<FieldName, string>>>(
    {}
  )
  const [saving, setSaving] = React.useState(false)

  const update = (field: FieldName, value: string) => {
    setValues((current) => ({ ...current, [field]: value }))
    setErrors((current) => ({ ...current, [field]: undefined }))
  }

  const reset = () => {
    setValues(formValuesFromResponse(params))
    setErrors({})
  }

  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const parsed = validateForecastParamsForm(values)
    if (!parsed.success) {
      const next: Partial<Record<FieldName, string>> = {}
      for (const issue of parsed.error.issues) {
        const field = issue.path[0]
        if (typeof field === "string" && !next[field as FieldName]) {
          next[field as FieldName] = issue.message
        }
      }
      setErrors(next)
      return
    }

    setSaving(true)
    try {
      await onSave(requestFromFormValues(parsed.data))
      toast.success("Parámetros guardados.")
    } catch (error) {
      toast.error(describeDashboardError(error))
      setValues(formValuesFromResponse(params))
    } finally {
      setSaving(false)
    }
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4" noValidate>
      <ParameterField
        id="planned-monthly-savings"
        label="Ahorro mensual planeado"
        description="Monto que planeas ahorrar cada mes para el escenario Plan."
        value={values.plannedMonthlySavings}
        suffix="MXN"
        min={0}
        error={errors.plannedMonthlySavings}
        onChange={(value) => update("plannedMonthlySavings", value)}
      />
      <ParameterField
        id="conservative-haircut"
        label="Recorte conservador"
        description="Porcentaje que se resta al ahorro histórico en el escenario Conservador."
        value={values.conservativeHaircutPct}
        suffix="%"
        min={0}
        max={100}
        showSlider
        error={errors.conservativeHaircutPct}
        onChange={(value) => update("conservativeHaircutPct", value)}
      />
      <ParameterField
        id="annual-change-volatiles"
        label="Cambio anual de volátiles"
        description="Variación anual esperada para tus activos volátiles."
        value={values.annualChangeVolatilesPct}
        suffix="%"
        min={-100}
        max={100}
        showSlider
        error={errors.annualChangeVolatilesPct}
        onChange={(value) => update("annualChangeVolatilesPct", value)}
      />
      <ParameterField
        id="annual-yield-stables"
        label="Rendimiento anual de estables"
        description="Rendimiento anual esperado para tus activos estables."
        value={values.annualYieldStablesPct}
        suffix="%"
        min={-100}
        max={100}
        showSlider
        error={errors.annualYieldStablesPct}
        onChange={(value) => update("annualYieldStablesPct", value)}
      />
      <p className="text-xs text-muted-foreground">
        Restablecer vuelve a los últimos valores guardados. Histórico y
        Conservador se calculan con tu ahorro real.
      </p>
      <div className="flex flex-wrap items-center gap-2">
        <Button type="submit" disabled={saving}>
          {saving ? "Guardando…" : "Guardar parámetros"}
        </Button>
        <Button
          type="button"
          variant="outline"
          disabled={saving}
          onClick={reset}
        >
          Restablecer
        </Button>
      </div>
    </form>
  )
}

export { ForecastParamsForm, ParameterField }
export type { ForecastParamsFormProps }
