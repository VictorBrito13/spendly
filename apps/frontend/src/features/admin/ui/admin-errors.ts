import { ApiError } from "@/lib/api-client"

export function describeAdminError(error: unknown) {
  if (!(error instanceof ApiError)) {
    return "Ocurrió un error inesperado. Inténtalo de nuevo."
  }

  switch (error.code) {
    case "last_super_admin":
      return "Debe quedar al menos un super administrador activo."
    case "forbidden":
      return "No tienes permiso para realizar esta acción."
    case "user_not_found":
      return "El usuario ya no existe. Actualiza la lista."
    case "network_error":
      return "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo."
    case "rate_limited":
      return "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo."
    default:
      return "No pudimos completar la solicitud. Inténtalo de nuevo."
  }
}
