import { z } from "zod"

import { isValidIsoDate, parseAmountInput } from "./format"
import {
  MAX_NOTE_LENGTH,
  MAX_QUERY_LENGTH,
  TRANSACTION_SOURCES,
  TRANSACTION_TYPES,
} from "./types"

export const transactionTypeSchema = z.enum(TRANSACTION_TYPES, {
  error: "Selecciona un tipo válido.",
})

export const transactionSourceSchema = z.enum(TRANSACTION_SOURCES, {
  error: "Selecciona una fuente válida.",
})

export const amountSchema = z
  .string()
  .trim()
  .min(1, "Ingresa un monto.")
  .superRefine((raw, context) => {
    if (!raw) return
    const parsed = parseAmountInput(raw)
    if (!parsed) {
      const tooManyDecimals = /[.,]\d{3,}$/.test(raw)
      context.addIssue({
        code: "custom",
        message: tooManyDecimals
          ? "Usa máximo 2 decimales."
          : "Ingresa un monto válido.",
      })
      return
    }
    if (parsed.value <= 0) {
      context.addIssue({
        code: "custom",
        message: "El monto debe ser mayor que cero.",
      })
    }
  })

export const transactionDateSchema = z
  .string()
  .trim()
  .superRefine((value, context) => {
    if (!value) {
      context.addIssue({
        code: "custom",
        message: "Selecciona una fecha.",
      })
      return
    }
    if (!isValidIsoDate(value)) {
      context.addIssue({
        code: "custom",
        message: "Selecciona una fecha válida.",
      })
    }
  })

export const noteSchema = z
  .string()
  .trim()
  .max(
    MAX_NOTE_LENGTH,
    `La nota debe tener máximo ${MAX_NOTE_LENGTH} caracteres.`
  )

export const transactionFormSchema = z
  .object({
    type: transactionTypeSchema,
    amount: amountSchema,
    date: transactionDateSchema,
    categoryId: z.string().nullable(),
    custodianId: z.string().nullable(),
    custodianToId: z.string().nullable(),
    note: noteSchema,
  })
  .superRefine((value, context) => {
    if (value.type === "transfer") {
      if (!value.custodianId) {
        context.addIssue({
          code: "custom",
          path: ["custodianId"],
          message: "Selecciona el custodio de origen.",
        })
      }
      if (!value.custodianToId) {
        context.addIssue({
          code: "custom",
          path: ["custodianToId"],
          message: "Selecciona el custodio de destino.",
        })
      }
      if (
        value.custodianId &&
        value.custodianToId &&
        value.custodianId === value.custodianToId
      ) {
        context.addIssue({
          code: "custom",
          path: ["custodianToId"],
          message: "El origen y el destino deben ser distintos.",
        })
      }
      if (value.categoryId) {
        context.addIssue({
          code: "custom",
          path: ["categoryId"],
          message: "Las transferencias no llevan categoría.",
        })
      }
      return
    }

    if (value.custodianToId) {
      context.addIssue({
        code: "custom",
        path: ["custodianToId"],
        message: "Solo las transferencias usan un custodio destino.",
      })
    }
  })

export type TransactionFormValues = z.infer<typeof transactionFormSchema>

export const transactionFiltersSchema = z
  .object({
    q: z
      .string()
      .trim()
      .max(
        MAX_QUERY_LENGTH,
        `La búsqueda debe tener máximo ${MAX_QUERY_LENGTH} caracteres.`
      )
      .optional(),
    from: z.string().optional(),
    to: z.string().optional(),
    categoryId: z.string().optional(),
    source: transactionSourceSchema.optional(),
    type: transactionTypeSchema.optional(),
  })
  .refine(
    (value) =>
      !value.from ||
      !value.to ||
      !isValidIsoDate(value.from) ||
      !isValidIsoDate(value.to) ||
      value.from <= value.to,
    {
      path: ["to"],
      message: "La fecha inicial no puede ser posterior a la final.",
    }
  )

export type TransactionFilterValues = z.infer<typeof transactionFiltersSchema>
