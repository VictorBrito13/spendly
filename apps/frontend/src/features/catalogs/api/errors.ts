import { ApiError } from "@/lib/api-client"

const IN_USE_COUNT_RE = /in (\d+) records?/i

export function inUseCount(error: unknown): number | null {
  if (!(error instanceof ApiError) || error.code !== "catalog_in_use") {
    return null
  }
  const match = error.detail?.match(IN_USE_COUNT_RE)
  return match ? Number(match[1]) : null
}

export function describeCatalogError(error: unknown): string {
  if (!(error instanceof ApiError)) {
    return "Ocurrió un error inesperado. Inténtalo de nuevo."
  }

  switch (error.code) {
    case "catalog_not_found":
      return "El registro ya no existe. Actualiza la lista."
    case "duplicate_catalog_name":
      return "Ya existe un registro con ese nombre."
    case "duplicate_asset_symbol":
      return "Ya existe un activo con ese símbolo."
    case "catalog_in_use": {
      const count = inUseCount(error)
      return count === null
        ? "Está en uso y no se puede eliminar."
        : `Está en uso en ${count} registros.`
    }
    case "validation_error":
      return "Revisa los datos e inténtalo de nuevo."
    case "forbidden":
      return "No tienes permiso para realizar esta acción."
    case "network_error":
      return "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo."
    case "rate_limited":
      return "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo."
    default:
      return "No pudimos completar la solicitud. Inténtalo de nuevo."
  }
}
