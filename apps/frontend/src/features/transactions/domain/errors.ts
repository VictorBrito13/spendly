import { ApiError } from "@/lib/api-client"

const FALLBACK = "No pudimos completar la solicitud. Inténtalo de nuevo."

const CODE_COPY: Record<string, string> = {
  transaction_not_found: "No encontramos este movimiento.",
  invalid_transfer:
    "Revisa los custodios: el origen y el destino deben ser distintos.",
  transaction_locked:
    "Este movimiento viene de una importación. Solo puedes cambiar la categoría y la nota.",
  validation_error: "Revisa los datos e inténtalo de nuevo.",
  invalid_body: "La solicitud no es válida. Revisa los datos.",
  invalid_reference: "La categoría o el custodio ya no existe.",
  duplicate_external_id: "Ya existe un movimiento con ese identificador.",
  forbidden: "No tienes permiso para realizar esta acción.",
  token_invalid: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_expired: "Tu sesión expiró. Inicia sesión de nuevo.",
  network_error:
    "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
  rate_limited: "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo.",
}

export function describeTransactionError(error: unknown): string {
  if (!(error instanceof ApiError)) return FALLBACK
  return CODE_COPY[error.code] ?? FALLBACK
}

export function isTransactionNotFound(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 404 || error.code === "transaction_not_found")
  )
}
