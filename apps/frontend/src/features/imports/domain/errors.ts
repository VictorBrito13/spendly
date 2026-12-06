import { ApiError } from "@/lib/api-client"

const FALLBACK = "No pudimos completar la solicitud. Inténtalo de nuevo."
const RETRYABLE_FALLBACK =
  "No pudimos cargar la importación. Revisa tu conexión e inténtalo de nuevo."

const ERROR_COPY: Record<string, string> = {
  import_not_found: "No encontramos esta importación.",
  unsupported_file:
    "Solo aceptamos archivos CSV de hasta 5 MB. Exporta tu hoja o reporte como CSV e inténtalo de nuevo.",
  parse_error:
    "No pudimos leer el archivo. Revisa que sea un CSV válido y que tenga encabezados.",
  file_too_large: "El archivo supera el límite de 5 MB.",
  too_many_rows: "El archivo tiene más de 20,000 filas de datos.",
  invalid_row: "Una de las filas no se puede procesar.",
  invalid_mapping:
    "El mapeo no es válido: revisa las columnas asignadas y que no se repitan.",
  duplicate_batch:
    "Ya existe una importación pendiente de este mismo archivo. Ábrela desde el historial.",
  invalid_state:
    "Esta importación ya no se puede modificar porque fue confirmada o descartada.",
  invalid_reference: "La categoría seleccionada ya no existe.",
  validation_error: "Revisa los datos e inténtalo de nuevo.",
  invalid_body: "La solicitud no es válida. Revisa los datos.",
  forbidden: "No tienes permiso para realizar esta acción.",
  unauthorized: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_invalid: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_expired: "Tu sesión expiró. Inicia sesión de nuevo.",
  missing_token: "Tu sesión expiró. Inicia sesión de nuevo.",
  network_error:
    "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
  rate_limited:
    "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo.",
  internal_error: "Ocurrió un error inesperado. Inténtalo de nuevo.",
}

const WARNING_COPY: Record<string, string> = {
  mapping_ai_failed:
    "La sugerencia con IA no estuvo disponible; usamos la detección automática. Puedes corregir el mapeo.",
  missing_required_field:
    "No se detectaron todas las columnas obligatorias. Corrige el mapeo para continuar.",
  ambiguous_header:
    "Hay más de una columna parecida. Revisa el mapeo antes de confirmar.",
  unknown_headers:
    "Algunos encabezados no se reconocieron. Revisa el mapeo antes de confirmar.",
  ambiguous_date:
    "Hay fechas ambiguas; verifica el formato del archivo.",
}

const ROW_ERROR_COPY: Record<string, string> = {
  invalid_date: "La fecha no es válida.",
  ambiguous_date: "La fecha es ambigua; verifica el formato.",
  ambiguous_number: "El número es ambiguo.",
  invalid_number: "El número no es válido.",
  amount_scale: "El monto tiene más de 2 decimales.",
  negative_amount: "El monto no puede ser negativo.",
  ambiguous_amount: "La fila tiene ingreso y gasto al mismo tiempo.",
  unknown_category: "La categoría no existe en el catálogo.",
  unknown_custodian: "El custodio no existe en el catálogo.",
  unknown_asset: "El activo no existe en el catálogo.",
  invalid_transfer:
    "La transferencia necesita un origen y un destino distintos.",
  missing_transfer_origin: "La transferencia no indica su origen.",
  missing_adjustment_reason: "El ajuste necesita un motivo.",
  unsupported_type: "El tipo de movimiento no es compatible.",
  unpaired_conversion:
    "La conversión no tiene par; se importará igual como advertencia.",
  row_too_long: "La fila tiene demasiadas columnas.",
  invalid_row: "La fila no es válida.",
  missing_mapping: "Faltan columnas obligatorias en el mapeo.",
  duplicate_external_id: "Ya existe un registro con estos mismos datos.",
}

export function describeImportError(error: unknown): string {
  if (!(error instanceof ApiError)) return FALLBACK
  return ERROR_COPY[error.code] ?? RETRYABLE_FALLBACK
}

export function describeMappingWarning(code: string): string {
  return WARNING_COPY[code] ?? "Revisa el mapeo antes de confirmar."
}

export function describeRowError(
  code: string | null | undefined
): string | null {
  if (!code) return null
  return ROW_ERROR_COPY[code] ?? "Esta fila requiere revisión."
}

export function isImportNotFound(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 404 || error.code === "import_not_found")
  )
}

export function isInvalidState(error: unknown): boolean {
  return error instanceof ApiError && error.code === "invalid_state"
}

export function isDuplicateBatch(error: unknown): boolean {
  return error instanceof ApiError && error.code === "duplicate_batch"
}
