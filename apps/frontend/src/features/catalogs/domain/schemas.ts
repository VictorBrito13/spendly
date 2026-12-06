import { z } from "zod"

import {
  ASSET_CLASSES,
  ASSET_KINDS,
  ASSET_KINDS_BY_CLASS,
  CUSTODIAN_TYPES,
  MAX_NAME_LENGTH,
  MAX_SYMBOL_LENGTH,
  type AssetClass,
  type AssetKind,
  type CustodianType,
} from "./catalog"

export const catalogNameSchema = z
  .string()
  .trim()
  .min(1, "Ingresa el nombre.")
  .max(
    MAX_NAME_LENGTH,
    `El nombre debe tener máximo ${MAX_NAME_LENGTH} caracteres.`
  )

export const catalogSymbolSchema = z
  .string()
  .trim()
  .toUpperCase()
  .min(1, "Ingresa el símbolo.")
  .max(
    MAX_SYMBOL_LENGTH,
    `El símbolo debe tener máximo ${MAX_SYMBOL_LENGTH} caracteres.`
  )
  .regex(
    /^[A-Z0-9._-]+$/,
    "Usa solo letras mayúsculas, números, punto, guion y guion bajo."
  )

export const custodianTypeSchema = z.enum(CUSTODIAN_TYPES, {
  error: "Selecciona un tipo válido.",
})

export const assetClassSchema = z.enum(ASSET_CLASSES, {
  error: "Selecciona una clase válida.",
})

export const assetKindSchema = z.enum(ASSET_KINDS, {
  error: "Selecciona un tipo válido.",
})

const decimalsSchema = z
  .number({ error: "Ingresa los decimales." })
  .int("Usa un número entero.")
  .min(0, "Debe estar entre 0 y 8.")
  .max(8, "Debe estar entre 0 y 8.")

export const categoryFormSchema = z.object({
  name: catalogNameSchema,
  countsAsRealSpending: z.boolean(),
})

export type CategoryFormValues = z.infer<typeof categoryFormSchema>

export const custodianFormSchema = z.object({
  name: catalogNameSchema,
  type: custodianTypeSchema,
  active: z.boolean(),
})

export type CustodianFormValues = z.infer<typeof custodianFormSchema>

export const assetFormSchema = z
  .object({
    symbol: catalogSymbolSchema,
    class: assetClassSchema,
    kind: assetKindSchema.nullable(),
    decimals: decimalsSchema,
  })
  .superRefine((value, context) => {
    if (value.class === "fiat") {
      if (value.kind !== null) {
        context.addIssue({
          code: "custom",
          path: ["kind"],
          message: "Los activos fiat no llevan tipo.",
        })
      }
      if (value.decimals !== 2) {
        context.addIssue({
          code: "custom",
          path: ["decimals"],
          message: "Los activos fiat deben tener 2 decimales.",
        })
      }
      return
    }

    if (
      value.kind === null ||
      !ASSET_KINDS_BY_CLASS[value.class].includes(value.kind)
    ) {
      context.addIssue({
        code: "custom",
        path: ["kind"],
        message: "Selecciona un tipo válido para la clase.",
      })
    }
  })

export type AssetFormValues = z.infer<typeof assetFormSchema>

export type { AssetClass, AssetKind, CustodianType }
