import type { TransactionType } from "../domain/types"

export const TRANSACTION_COPY = {
  listTitle: "Movimientos",
  listDescription:
    "Consulta, filtra y registra tus ingresos, gastos y transferencias.",
  newTitle: "Nuevo movimiento",
  newDescription:
    "Registra un ingreso, un gasto o una transferencia en pocos segundos.",
  detailTitle: "Detalle de movimiento",
  detailDescription:
    "Consulta y actualiza la información de este movimiento.",
  createAction: "Nuevo movimiento",
  back: "Atrás",
  emptyRegister: "Registrar movimiento",
  searchLabel: "Buscar por nota",
  searchPlaceholder: "Buscar por nota…",
  filterAction: "Filtrar",
  clearFilters: "Limpiar filtros",
  noResultsTitle: "Sin resultados",
  noResultsDescription:
    "No encontramos movimientos con esos filtros. Prueba con otros.",
  emptyTitle: "Aún no hay movimientos",
  emptyDescription:
    "Registra tu primer ingreso, gasto o transferencia para empezar.",
  previous: "Anterior",
  next: "Siguiente",
  page: "Página",
  of: "de",
  totalOne: "movimiento",
  totalMany: "movimientos",
  saved: "Movimiento guardado.",
  updated: "Movimiento actualizado.",
  deleted: "Movimiento eliminado.",
  save: "Guardar",
  saveAndAdd: "Guardar y registrar otro",
  saveChanges: "Guardar cambios",
  cancel: "Cancelar",
  delete: "Eliminar",
  deleteTitle: "¿Eliminar este movimiento?",
  deleteDescription: "Esta acción no se puede deshacer.",
  lockedHint:
    "Este movimiento viene de una importación. Solo puedes cambiar la categoría y la nota.",
  notFoundTitle: "No encontramos este movimiento",
  notFoundDescription:
    "Puede que se haya eliminado o que no tengas acceso a él.",
  backToList: "Volver a movimientos",
  pendingBanner: "movimientos por categorizar",
  offlineNotice:
    "Sin conexión. Puedes consultar, pero no guardar cambios hasta reconectar.",
  optionsError:
    "No pudimos cargar las categorías y los custodios.",
} as const

export const TRANSACTION_TYPE_ORDER: TransactionType[] = [
  "expense",
  "income",
  "transfer",
]
