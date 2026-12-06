import { z } from "zod"

import {
  DATASET_KINDS,
  IMPORT_SOURCE_KINDS,
  MAX_BULK_ROWS,
  MAX_UPLOAD_BYTES,
  MAX_UPLOAD_LABEL,
  MAPPING_FIELDS_BY_DATASET,
  type DatasetKind,
} from "./types"

export const datasetKindSchema = z.enum(DATASET_KINDS, {
  error: "Selecciona el tipo de datos.",
})

export const importSourceKindSchema = z.enum(IMPORT_SOURCE_KINDS, {
  error: "Selecciona el origen del archivo.",
})

export const fileSelectionSchema = z
  .object({
    name: z.string().trim().min(1, "Selecciona un archivo."),
    size: z.number().int().nonnegative(),
    type: z.string().optional(),
  })
  .superRefine((file, context) => {
    if (!file.name.toLowerCase().endsWith(".csv")) {
      context.addIssue({
        code: "custom",
        message: "Solo aceptamos archivos CSV. Exporta tu hoja como CSV.",
      })
    }
    if (file.size === 0) {
      context.addIssue({
        code: "custom",
        message: "El archivo está vacío.",
      })
    }
    if (file.size > MAX_UPLOAD_BYTES) {
      context.addIssue({
        code: "custom",
        message: `El archivo supera el límite de ${MAX_UPLOAD_LABEL}.`,
      })
    }
  })

export type FileSelection = z.infer<typeof fileSelectionSchema>

export function validateFileSelection(file: File): string | null {
  const result = fileSelectionSchema.safeParse({
    name: file.name,
    size: file.size,
    type: file.type,
  })
  if (result.success) return null
  return result.error.issues[0]?.message ?? "El archivo no es válido."
}

const rowIdSchema = z
  .string()
  .trim()
  .min(1, "La fila no es válida.")

export const rowPatchSchema = z
  .object({
    row_ids: z
      .array(rowIdSchema)
      .min(1, "Selecciona al menos una fila.")
      .max(MAX_BULK_ROWS, `Puedes aplicar cambios a máximo ${MAX_BULK_ROWS} filas.`),
    category_id: z.string().trim().min(1).nullable().optional(),
    include: z.boolean().optional(),
  })
  .superRefine((patch, context) => {
    const hasCategory = patch.category_id !== undefined
    const hasInclude = patch.include !== undefined
    if (hasCategory === hasInclude) {
      context.addIssue({
        code: "custom",
        message: "Indica exactamente una operación: categoría o inclusión.",
      })
    }
  })

export type RowPatchInput = z.infer<typeof rowPatchSchema>

export const mappingColumnSchema = z.object({
  header: z.string().trim().min(1, "La columna no es válida."),
  index: z.number().int().nonnegative(),
  confidence: z.union([z.string(), z.number()]).nullable().optional(),
})

export const mappingEditSchema = z
  .object({
    header_row: z
      .number()
      .int()
      .min(1, "La fila de encabezados debe ser mayor que cero."),
    mapping: z.record(z.string(), mappingColumnSchema),
  })
  .superRefine((value, context) => {
    const seen = new Set<number>()
    for (const column of Object.values(value.mapping)) {
      if (seen.has(column.index)) {
        context.addIssue({
          code: "custom",
          path: ["mapping"],
          message: "Cada columna solo puede usarse una vez.",
        })
        return
      }
      seen.add(column.index)
    }
  })
  .transform(({ header_row, mapping }) => ({ header_row, mapping }))

export type MappingEditValues = z.infer<typeof mappingEditSchema>

export function parseMappingEdit(
  dataset: DatasetKind,
  input: unknown
):
  | { ok: true; value: MappingEditValues }
  | { ok: false; message: string } {
  const result = mappingEditSchema.safeParse(input)
  if (!result.success) {
    return {
      ok: false,
      message: result.error.issues[0]?.message ?? "El mapeo no es válido.",
    }
  }
  const fields = MAPPING_FIELDS_BY_DATASET[dataset]
  const invalid = Object.keys(result.data.mapping).find(
    (field) => !fields.includes(field)
  )
  if (invalid) {
    return { ok: false, message: "El mapeo no es válido." }
  }
  return { ok: true, value: result.data }
}
