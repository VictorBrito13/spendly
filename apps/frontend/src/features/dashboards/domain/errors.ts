import { ApiError } from "@/lib/api-client"

const FALLBACK = "No pudimos completar la solicitud. Inténtalo de nuevo."

const CODE_COPY: Record<string, string> = {
  invalid_period:
    "El periodo no es válido. Revisa el mes o el rango de fechas.",
  invalid_forecast_params:
    "Revisa los parámetros: el ahorro no puede ser negativo y los porcentajes deben estar dentro de rango.",
  validation_error: "Revisa los datos e inténtalo de nuevo.",
  forbidden: "No tienes permiso para ver esta sección.",
  internal_error: "No pudimos cargar la información. Inténtalo de nuevo.",
  token_invalid: "Tu sesión expiró. Inicia sesión de nuevo.",
  token_expired: "Tu sesión expiró. Inicia sesión de nuevo.",
  unauthorized: "Tu sesión expiró. Inicia sesión de nuevo.",
  network_error:
    "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
  rate_limited:
    "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo.",
}

export function describeDashboardError(error: unknown): string {
  if (!(error instanceof ApiError)) return FALLBACK
  return CODE_COPY[error.code] ?? FALLBACK
}

export function isForbiddenError(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 403 || error.code === "forbidden")
  )
}

export function isUnauthorizedError(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 401 ||
      error.code === "unauthorized" ||
      error.code === "token_invalid" ||
      error.code === "token_expired")
  )
}
