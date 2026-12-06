import { ApiError } from "@/lib/api-client"

const FALLBACK = "No pudimos completar la solicitud. Inténtalo de nuevo."

const CODE_COPY: Record<string, string> = {
  price_provider_unavailable:
    "Ningún proveedor de precios está disponible. Inténtalo más tarde o captura un precio manual.",
  price_refresh_failed:
    "No se pudieron actualizar los precios. Se conservan los últimos precios disponibles.",
  invalid_manual_price:
    "El precio no es válido. Debe ser mayor que cero y la fecha no puede ser futura.",
  asset_not_found: "El activo no existe en el catálogo.",
  price_snapshot_exists:
    "Ya existe un precio manual para ese activo y fecha. Puedes reemplazarlo.",
  price_not_found: "No hay precios registrados para la fecha solicitada.",
  forbidden: "No tienes permiso para realizar esta acción.",
  validation_error: "Revisa los datos e inténtalo de nuevo.",
  unauthorized: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_invalid: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_expired: "Tu sesión expiró. Inicia sesión de nuevo.",
  network_error:
    "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
  rate_limited:
    "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo.",
}

export function describePriceError(error: unknown): string {
  if (!(error instanceof ApiError)) return FALLBACK
  return CODE_COPY[error.code] ?? FALLBACK
}

export function isSnapshotExists(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 409 || error.code === "price_snapshot_exists")
  )
}

export function isForbidden(error: unknown): boolean {
  return error instanceof ApiError && error.status === 403
}
