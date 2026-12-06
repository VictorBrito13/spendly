import { ApiError } from "../api/client"

export type FormAlertTone = "danger" | "warning" | "info" | "success"

export type FormAlertState = {
  tone: FormAlertTone
  message: string
  rateLimited?: boolean
}

/**
 * Maps API problem codes to UI copy. The backend messages are diagnostic
 * (English, RFC 9457), so user-facing copy lives here.
 */
export function describeAuthError(error: unknown): FormAlertState {
  if (!(error instanceof ApiError)) {
    return {
      tone: "danger",
      message: "Ocurrió un error inesperado. Inténtalo de nuevo.",
    }
  }

  switch (error.code) {
    case "invalid_credentials":
      return { tone: "danger", message: "Credenciales inválidas" }
    case "account_inactive":
      return {
        tone: "danger",
        message: "Tu cuenta está inactiva. Contacta a un administrador.",
      }
    case "rate_limited":
      return {
        tone: "warning",
        message: "Demasiados intentos. Espera un momento e inténtalo de nuevo.",
        rateLimited: true,
      }
    case "network_error":
      return {
        tone: "danger",
        message:
          "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
      }
    case "email_taken":
      return {
        tone: "danger",
        message:
          "Este correo ya está registrado. Inicia sesión o usa otro correo.",
      }
    case "validation_error":
      return {
        tone: "danger",
        message: "Revisa los datos del formulario e inténtalo de nuevo.",
      }
    case "csrf_invalid":
    case "refresh_invalid":
    case "token_invalid":
    case "token_expired":
      return {
        tone: "warning",
        message: "Tu sesión expiró, inicia sesión de nuevo.",
      }
    default:
      return {
        tone: "danger",
        message: "No pudimos completar la solicitud. Inténtalo de nuevo.",
      }
  }
}

/** Only allow same-origin, absolute-path redirects. */
export function getSafeNext(next: string | null) {
  if (next && next.startsWith("/") && !next.startsWith("//")) return next
  return "/"
}
