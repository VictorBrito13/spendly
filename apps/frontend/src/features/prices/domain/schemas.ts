import { z } from "zod"

import {
  isFutureIsoDate,
  isValidIsoDate,
  parsePositiveDecimal,
  todayIsoDate,
} from "./format"

export const manualPriceDateSchema = z
  .string()
  .trim()
  .min(1, "Selecciona una fecha.")
  .refine(isValidIsoDate, "Selecciona una fecha válida.")

export type ManualPriceAssetLike = {
  id: string
  symbol: string
}

export function manualPriceFormSchema(
  assets: readonly ManualPriceAssetLike[]
) {
  return z
    .object({
      assetId: z.string().trim().min(1, "Selecciona un activo."),
      date: manualPriceDateSchema,
      priceUsd: z.string().trim().min(1, "Ingresa el precio en USD."),
      priceMxn: z.string().trim(),
    })
    .superRefine((value, context) => {
      if (isFutureIsoDate(value.date, todayIsoDate())) {
        context.addIssue({
          code: "custom",
          path: ["date"],
          message: "La fecha no puede ser futura.",
        })
      }

      const usd = parsePositiveDecimal(value.priceUsd)
      if (usd === null) {
        context.addIssue({
          code: "custom",
          path: ["priceUsd"],
          message: "Usa un precio mayor que cero.",
        })
      }

      const mxnRaw = value.priceMxn.trim()
      const mxn = mxnRaw === "" ? null : parsePositiveDecimal(mxnRaw)
      if (mxnRaw !== "" && mxn === null) {
        context.addIssue({
          code: "custom",
          path: ["priceMxn"],
          message: "Usa un precio mayor que cero o déjalo vacío.",
        })
      }

      const asset = assets.find((item) => item.id === value.assetId)
      if (asset?.symbol.toUpperCase() === "USD") {
        if (usd !== "1") {
          context.addIssue({
            code: "custom",
            path: ["priceUsd"],
            message: "Para USD el precio en dólares debe ser 1.",
          })
        }
        if (mxnRaw === "") {
          context.addIssue({
            code: "custom",
            path: ["priceMxn"],
            message: "Ingresa el tipo de cambio en pesos.",
          })
        }
      }
    })
}

export type ManualPriceFormValues = z.infer<
  ReturnType<typeof manualPriceFormSchema>
>

export function manualPriceFormDefaults(
  assetId = ""
): ManualPriceFormValues {
  return {
    assetId,
    date: todayIsoDate(),
    priceUsd: "",
    priceMxn: "",
  }
}
