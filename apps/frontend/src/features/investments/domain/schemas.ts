import { z } from "zod"

import {
  FORM_OP_TYPES,
  PHASE_ONE_FIAT_CURRENCY,
  UNASSIGNED,
  type FormOpType,
} from "./investment"

const DECIMAL_PATTERN = /^-?\d+(\.\d+)?$/
const DATE_PATTERN = /^\d{4}-\d{2}-\d{2}$/

function isRealDate(value: string): boolean {
  const [year, month, day] = value.split("-").map(Number)
  const parsed = new Date(Date.UTC(year, month - 1, day))
  return (
    parsed.getUTCFullYear() === year &&
    parsed.getUTCMonth() === month - 1 &&
    parsed.getUTCDate() === day
  )
}

export const dateStringSchema = z
  .string()
  .trim()
  .regex(DATE_PATTERN, "Selecciona una fecha válida.")
  .refine(isRealDate, "Selecciona una fecha válida.")

export const decimalStringSchema = z
  .string()
  .trim()
  .min(1, "Ingresa una cantidad.")
  .regex(DECIMAL_PATTERN, "Usa solo números y un punto decimal.")

export const optionalNonNegativeDecimalSchema = z
  .string()
  .trim()
  .refine(
    (value) => value === "" || DECIMAL_PATTERN.test(value),
    "Usa solo números y un punto decimal."
  )
  .refine(
    (value) => value === "" || Number(value) >= 0,
    "El valor no puede ser negativo."
  )

export const fiatCurrencySchema = z.literal(PHASE_ONE_FIAT_CURRENCY, {
  error: "Por ahora solo operamos en pesos mexicanos.",
})

export const operationFormSchema = z
  .object({
    type: z.enum(FORM_OP_TYPES, {
      error: "Selecciona un tipo de operación.",
    }),
    assetId: z.string().trim().min(1, "Selecciona un activo."),
    quantity: decimalStringSchema,
    fiatAmount: optionalNonNegativeDecimalSchema,
    priceUsd: optionalNonNegativeDecimalSchema,
    feeUsd: optionalNonNegativeDecimalSchema,
    date: dateStringSchema,
    custodianId: z.string(),
    custodianToId: z.string(),
    note: z
      .string()
      .max(500, "La nota debe tener máximo 500 caracteres."),
  })
  .superRefine((value, context) => {
    const quantity = Number(value.quantity)

    if (value.type === "adjustment") {
      if (quantity === 0) {
        context.addIssue({
          code: "custom",
          path: ["quantity"],
          message: "La cantidad del ajuste no puede ser cero.",
        })
      }
    } else if (!(quantity > 0)) {
      context.addIssue({
        code: "custom",
        path: ["quantity"],
        message: "La cantidad debe ser mayor que cero.",
      })
    }

    if (value.type === "transfer") {
      const hasOrigin =
        value.custodianId !== "" && value.custodianId !== UNASSIGNED
      const hasDestination =
        value.custodianToId !== "" && value.custodianToId !== UNASSIGNED

      if (!hasOrigin) {
        context.addIssue({
          code: "custom",
          path: ["custodianId"],
          message: "Selecciona el custodio de origen.",
        })
      }
      if (!hasDestination) {
        context.addIssue({
          code: "custom",
          path: ["custodianToId"],
          message: "Selecciona el custodio de destino.",
        })
      }
      if (hasOrigin && hasDestination && value.custodianId === value.custodianToId) {
        context.addIssue({
          code: "custom",
          path: ["custodianToId"],
          message: "El origen y el destino deben ser diferentes.",
        })
      }
      if (value.fiatAmount.trim() !== "") {
        context.addIssue({
          code: "custom",
          path: ["fiatAmount"],
          message: "Una transferencia no lleva monto fiat.",
        })
      }
      if (value.priceUsd.trim() !== "") {
        context.addIssue({
          code: "custom",
          path: ["priceUsd"],
          message: "Una transferencia no lleva precio.",
        })
      }
    }

    if (
      (value.type === "bonus" || value.type === "yield") &&
      value.fiatAmount.trim() !== "" &&
      Number(value.fiatAmount) !== 0
    ) {
      context.addIssue({
        code: "custom",
        path: ["fiatAmount"],
        message: "El bonus y el rendimiento no llevan costo en efectivo.",
      })
    }

    if (value.type === "adjustment" && value.note.trim() === "") {
      context.addIssue({
        code: "custom",
        path: ["note"],
        message: "Ingresa el motivo del ajuste.",
      })
    }
  })

export type OperationFormValues = z.infer<typeof operationFormSchema>

export const conversionFormSchema = z
  .object({
    date: dateStringSchema,
    outAssetId: z.string().trim().min(1, "Selecciona el activo que sale."),
    outQuantity: decimalStringSchema,
    inAssetId: z.string().trim().min(1, "Selecciona el activo que entra."),
    inQuantity: decimalStringSchema,
    valueUsd: optionalNonNegativeDecimalSchema,
    feeUsd: optionalNonNegativeDecimalSchema,
    custodianId: z.string(),
    note: z
      .string()
      .max(500, "La nota debe tener máximo 500 caracteres."),
  })
  .superRefine((value, context) => {
    if (!(Number(value.outQuantity) > 0)) {
      context.addIssue({
        code: "custom",
        path: ["outQuantity"],
        message: "La cantidad que sale debe ser mayor que cero.",
      })
    }
    if (!(Number(value.inQuantity) > 0)) {
      context.addIssue({
        code: "custom",
        path: ["inQuantity"],
        message: "La cantidad que entra debe ser mayor que cero.",
      })
    }
    if (
      value.outAssetId !== "" &&
      value.inAssetId !== "" &&
      value.outAssetId === value.inAssetId
    ) {
      context.addIssue({
        code: "custom",
        path: ["inAssetId"],
        message: "Los activos de la conversión deben ser diferentes.",
      })
    }
  })

export type ConversionFormValues = z.infer<typeof conversionFormSchema>

export function optionalAmount(value: string): string | undefined {
  const trimmed = value.trim()
  return trimmed === "" ? undefined : trimmed
}

export function optionalCustodian(value: string): string | undefined {
  const trimmed = value.trim()
  return trimmed === "" || trimmed === UNASSIGNED ? undefined : trimmed
}

export function operationFormDefaults(
  date: string,
  type: FormOpType = "buy"
): OperationFormValues {
  return {
    type,
    assetId: "",
    quantity: "",
    fiatAmount: "",
    priceUsd: "",
    feeUsd: "",
    date,
    custodianId: UNASSIGNED,
    custodianToId: "",
    note: "",
  }
}

export function conversionFormDefaults(date: string): ConversionFormValues {
  return {
    date,
    outAssetId: "",
    outQuantity: "",
    inAssetId: "",
    inQuantity: "",
    valueUsd: "",
    feeUsd: "",
    custodianId: UNASSIGNED,
    note: "",
  }
}
