export type FormulaKey =
  | "F0"
  | "F1"
  | "F2"
  | "F3"
  | "F4"
  | "F5"
  | "F6"
  | "F7"
  | "F8"
  | "F9"
  | "F10"
  | "F11"
  | "F12"
  | "F13"
  | "F14"
  | "F15"
  | "F16"
  | "F17"
  | "F18"
  | "F19"
  | "F20"
  | "F21"
  | "F22"
  | "F23"
  | "F24"
  | "F25"
  | "F26"

export const FORMULAS: Record<FormulaKey, string> = {
  F0: "Suma de los ingresos del periodo. Las ventas de activos no cuentan como ingreso y las transferencias no cuentan.",
  F1: "Suma de los gastos clasificados como gasto real. Las transferencias y las inversiones no son gasto.",
  F2: "Ingresos menos gastos reales del periodo.",
  F3: "Ahorro entre ingresos por 100. Si no hay ingresos, la tasa es 0 %.",
  F4: "Gastos que reducen tu efectivo pero no cuentan como gasto real, por ejemplo ajustes de conciliación.",
  F5: "Ingresos menos gastos reales y gastos no reales del periodo.",
  F6: "Ahorro neto acumulado desde el inicio. Por ahora se calcula sin ajustes de conciliación.",
  F7: "Compras menos ventas de inversión del periodo. Las transferencias no cuentan como aportación.",
  F8: "Ingresos menos gastos reales de la ventana, dividido entre los meses usados.",
  F9: "Gasto real o ingreso de la ventana, dividido entre los meses usados.",
  F10: "Ahorro de la ventana entre ingresos de la ventana por 100.",
  F11: "Aportado a inversión entre ingresos por 100.",
  F12: "Meses con ahorro mayor a cero dentro de la ventana. El porcentaje divide entre los meses usados.",
  F13: "Mes con el mayor o menor ahorro dentro de la ventana.",
  F14: "Ingresos acumulados desde el primer movimiento. La variante de salario solo suma notas que contienen «Salario».",
  F15: "Ingresos menos gastos reales y no reales desde el primer movimiento.",
  F16: "Ahorro total histórico entre ingresos por 100, con base salario o con el ingreso total.",
  F17: "Suma de gastos reales agrupados por categoría.",
  F18: "Inversión neta en activos volátiles del periodo: compras menos ventas.",
  F19: "Valor líquido o volátil entre el valor total del portafolio por 100.",
  F20: "Meses de gasto que cubre tu dinero líquido. Este indicador aún no está disponible.",
  F21: "Ahorro mensual planeado que capturas en los parámetros del pronóstico.",
  F22: "Promedio de ahorro de los últimos 6 meses completos.",
  F23: "Promedio de ahorro de los últimos 12 meses completos por (1 − recorte conservador).",
  F24: "Ahorro mensual del escenario multiplicado por el número de meses.",
  F25: "Patrimonio base más el ahorro acumulado del escenario más el crecimiento anual prorrateado por mes.",
  F26: "Comisiones pagadas en operaciones, convertidas a MXN al tipo de cambio de cada operación. Si no hay cotización para la fecha, se usa la más reciente disponible, por lo que el monto puede ser una estimación. No forman parte de la PNL.",
}

export function formulaText(key: string): string {
  return FORMULAS[key as FormulaKey] ?? "Este indicador se calcula con los datos registrados en Spendly."
}
