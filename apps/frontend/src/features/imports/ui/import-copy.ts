export const IMPORT_COPY = {
  listTitle: "Importar",
  listDescription:
    "Sube la exportación de tu hoja de Google Sheets o un CSV de tu banco o exchange.",
  uploaderTitle: "Sube un archivo",
  uploaderGuidance:
    "Usa la exportación de tu hoja de Google Sheets o el reporte de tu banco o exchange.",
  uploaderFormat:
    "No necesitas un formato exacto: detectamos las columnas y puedes corregirlas antes de confirmar.",
  uploaderPrivacy:
    "Solo CSV de hasta 5 MB. El archivo original se elimina al confirmar o descartar la importación.",
  datasetLabel: "Tipo de datos",
  sourceLabel: "Origen del archivo",
  dropzoneTitle: "Arrastra un archivo CSV aquí o elige uno",
  dropzoneDescription: "CSV de hasta 5 MB, incluida la exportación de Sheets.",
  parsing: "Analizando archivo…",
  historyTitle: "Importaciones anteriores",
  emptyTitle: "Aún no importas archivos.",
  emptyDescription:
    "Cuando importes tu primer archivo aparecerá aquí con su estado y totales.",
  loading: "Cargando importaciones…",
  uploadErrorTitle: "No se pudo importar el archivo",
  historyErrorTitle: "No pudimos cargar las importaciones",
  uploaded: "Archivo analizado. Revisa la importación.",
  cancelled: "Importación descartada.",
  reviewTitle: "Revisar importación",
  reviewDescription:
    "Revisa el mapeo, corrige categorías y confirma los datos que quieres importar.",
  mappingTitle: "Mapeo de columnas",
  mappingDescription:
    "Cada campo se toma de una columna detectada. Corrige el mapeo si algo no coincide.",
  headerRowLabel: "Fila de encabezados",
  saveMapping: "Guardar y reanalizar",
  savingMapping: "Reanalizando…",
  mappingSaved: "Mapeo actualizado y filas reanalizadas.",
  missingMappingTitle: "Faltan columnas obligatorias",
  bulkTitle: "Asignación masiva",
  bulkCategoryLabel: "Categoría para las seleccionadas",
  bulkApply: "Aplicar a las seleccionadas",
  bulkNone: "Sin categoría",
  bulkSelectPlaceholder: "Elegir categoría",
  selectedCount: "seleccionadas",
  newLabel: "Nuevas",
  duplicateLabel: "Duplicadas",
  invalidLabel: "Inválidas",
  importedLabel: "Importadas",
  reviewTableTitle: "Filas detectadas",
  noRowsTitle: "No hay filas para revisar",
  noRowsDescription:
    "Este archivo no produjo filas. Corrige el mapeo o descarta la importación.",
  noValidRows: "No hay filas válidas para importar. Revisa el mapeo o descarta la importación.",
  confirm: "Confirmar importación",
  confirming: "Importando…",
  discard: "Descartar",
  confirmTitle: "Confirmar importación",
  discardTitle: "¿Descartar esta importación?",
  discardDescription:
    "Se eliminará el archivo procesado y no se importará ninguna fila. Esta acción no se puede deshacer.",
  discardConfirm: "Descartar importación",
  confirmedTitle: "Importación confirmada",
  confirmedDescription:
    "Estas son las filas que se agregaron a tus finanzas.",
  alreadyConfirmed: "Esta importación ya fue confirmada y es de solo lectura.",
  cancelledTitle: "Importación descartada",
  cancelledDescription:
    "Esta importación se descartó. Puedes subir el archivo de nuevo cuando quieras.",
  rejectedTitle: "Filas rechazadas",
  skippedDuplicates: "duplicadas omitidas",
  backToImports: "Volver a importaciones",
  newImport: "Nueva importación",
  open: "Abrir",
  loadMore: "Cargar más filas",
  rowsPerPage: "Filas por página",
  page: "Página",
  of: "de",
  previousPage: "Anterior",
  nextPage: "Siguiente",
  notFoundTitle: "No encontramos esta importación",
  notFoundDescription:
    "Puede que se haya descartado o que no tengas acceso a ella.",
  totalsSuffix: "filas en total",
} as const

export function confirmDialogDescription(count: number, noun: string) {
  return `Se agregarán ${count} ${noun}. Las filas duplicadas e inválidas no se importan.`
}
