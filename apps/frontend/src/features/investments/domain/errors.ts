import { ApiError } from "@/lib/api-client"

export function describeInvestmentError(error: unknown): string {
  if (!(error instanceof ApiError)) {
    return "Ocurrió un error inesperado. Inténtalo de nuevo."
  }

  switch (error.code) {
    case "investment_op_not_found":
      return "No encontramos esta operación. Puede que ya se haya eliminado."
    case "insufficient_position":
      return "La operación dejaría una posición negativa. Revisa la cantidad o registra primero la compra."
    case "invalid_transfer":
      return "La transferencia necesita un origen y un destino distintos, y no lleva monto ni precio."
    case "invalid_operation":
      return "Revisa los datos de la operación: hay una regla que no se cumple."
    case "unsupported_currency":
      return "Por ahora solo se permiten montos en pesos mexicanos (MXN)."
    case "asset_not_found":
      return "El activo ya no existe. Elige otro activo."
    case "custodian_not_found":
      return "El custodio ya no existe. Elige otro custodio."
    case "forbidden":
      return "Esta operación es de importación y no se puede modificar."
    case "validation_error":
      return "Revisa los datos e inténtalo de nuevo."
    case "unauthorized":
      return "Tu sesión expiró. Inicia sesión de nuevo."
    case "network_error":
      return "No pudimos conectar con el servidor. Revisa tu conexión e inténtalo de nuevo."
    case "rate_limited":
      return "Demasiadas solicitudes. Espera un momento e inténtalo de nuevo."
    default:
      return "No pudimos completar la solicitud. Inténtalo de nuevo."
  }
}
