import type { CatalogKind } from "../domain/catalog"

export type CatalogCopy = {
  title: string
  description: string
  add: string
  singular: string
  searchLabel: string
  searchPlaceholder: string
  emptyTitle: string
  emptyDescription: string
  noResultsTitle: string
  noResultsDescription: string
  created: string
  updated: string
  deleted: string
}

export const CATALOG_COPY: Record<CatalogKind, CatalogCopy> = {
  categories: {
    title: "Categorías",
    description:
      "Clasifican tus movimientos y alimentan los reportes de gasto real.",
    add: "Agregar",
    singular: "categoría",
    searchLabel: "Buscar categorías",
    searchPlaceholder: "Buscar categorías…",
    emptyTitle: "No hay categorías",
    emptyDescription:
      "Agrega la primera categoría para clasificar tus movimientos.",
    noResultsTitle: "No encontramos categorías",
    noResultsDescription: "Prueba con otra búsqueda.",
    created: "Categoría creada.",
    updated: "Categoría actualizada.",
    deleted: "Categoría eliminada.",
  },
  custodians: {
    title: "Custodios",
    description:
      "Bancos, exchanges, billeteras y efectivo donde guardas tu dinero.",
    add: "Agregar",
    singular: "custodio",
    searchLabel: "Buscar custodios",
    searchPlaceholder: "Buscar custodios…",
    emptyTitle: "No hay custodios",
    emptyDescription:
      "Agrega el primer custodio para registrar dónde está tu dinero.",
    noResultsTitle: "No encontramos custodios",
    noResultsDescription: "Prueba con otra búsqueda.",
    created: "Custodio creado.",
    updated: "Custodio actualizado.",
    deleted: "Custodio eliminado.",
  },
  assets: {
    title: "Activos",
    description:
      "Monedas, criptomonedas y valores que usas en tus inversiones.",
    add: "Agregar",
    singular: "activo",
    searchLabel: "Buscar activos",
    searchPlaceholder: "Buscar activos por símbolo…",
    emptyTitle: "No hay activos",
    emptyDescription:
      "Agrega el primer activo para empezar a registrar inversiones.",
    noResultsTitle: "No encontramos activos",
    noResultsDescription: "Prueba con otro símbolo.",
    created: "Activo creado.",
    updated: "Activo actualizado.",
    deleted: "Activo eliminado.",
  },
}
