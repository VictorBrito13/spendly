import { z } from "zod"

import { formulaText } from "./formulas"
import { formatMonthRange, monthsBetween } from "./month"
import { kpiSchema } from "./schemas"

export type Kpi = z.infer<typeof kpiSchema>
export type KpiUnit = Kpi["unit"]

type KpiMeta = {
  label: string
  formulaKey: string
}

const KPI_META: Record<string, KpiMeta> = {
  period_income: { label: "Ingresos", formulaKey: "F0" },
  period_real_spending: { label: "Gastos reales", formulaKey: "F1" },
  period_surplus: { label: "Ahorro", formulaKey: "F2" },
  period_savings_rate: { label: "Tasa de ahorro", formulaKey: "F3" },
  period_non_real_spending: {
    label: "Gastos no reales",
    formulaKey: "F4",
  },
  period_net_savings: { label: "Ahorro neto", formulaKey: "F5" },
  cumulative_net_worth: {
    label: "Patrimonio acumulado",
    formulaKey: "F6",
  },
  period_contributed_to_savings: {
    label: "Aportado a inversión",
    formulaKey: "F7",
  },
  period_contribution_rate: {
    label: "Tasa de aportación",
    formulaKey: "F11",
  },
  period_fees_paid: {
    label: "Comisiones del periodo",
    formulaKey: "F26",
  },
  average_surplus: { label: "Promedio de ahorro", formulaKey: "F8" },
  average_spending: { label: "Promedio de gastos", formulaKey: "F9" },
  average_income: { label: "Promedio de ingresos", formulaKey: "F9" },
  window_savings_rate: {
    label: "Tasa de ahorro de la ventana",
    formulaKey: "F10",
  },
  positive_months: { label: "Meses positivos", formulaKey: "F12" },
  positive_months_pct: {
    label: "% de meses positivos",
    formulaKey: "F12",
  },
  best_month: { label: "Mejor mes", formulaKey: "F13" },
  worst_month: { label: "Peor mes", formulaKey: "F13" },
  money_into_crypto: { label: "Dinero a cripto", formulaKey: "F18" },
  portfolio_liquid_pct: {
    label: "Portafolio líquido",
    formulaKey: "F19",
  },
  portfolio_volatile_pct: {
    label: "Portafolio volátil",
    formulaKey: "F19",
  },
  emergency_coverage_months: {
    label: "Cobertura de emergencia",
    formulaKey: "F20",
  },
  total_income_all_time: {
    label: "Ingresos históricos",
    formulaKey: "F14",
  },
  salary_income_all_time: {
    label: "Ingresos de salario",
    formulaKey: "F14",
  },
  total_saved_all_time: {
    label: "Ahorro histórico",
    formulaKey: "F15",
  },
  savings_rate_all_time: {
    label: "Tasa de ahorro histórica (salario)",
    formulaKey: "F16",
  },
  savings_rate_all_time_all_income: {
    label: "Tasa de ahorro histórica (ingreso total)",
    formulaKey: "F16",
  },
  fees_paid_lifetime: {
    label: "Comisiones históricas",
    formulaKey: "F26",
  },
}

const WINDOW_KPI_IDS = new Set([
  "average_surplus",
  "average_spending",
  "average_income",
  "window_savings_rate",
])

const CATEGORY_LABELS: Record<string, string> = {
  necesario: "Necesario",
  opcional: "Opcional",
  cultura: "Cultura",
  extraordinario: "Extraordinario",
  uncategorized: "Sin categoría",
}

function humanizeSlug(slug: string): string {
  return slug
    .split("_")
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ")
}

function categoryLabel(slug: string): string {
  return CATEGORY_LABELS[slug] ?? humanizeSlug(slug)
}

function categoryMeta(id: string): KpiMeta | null {
  const allTime = /^spending_by_category_(.+)_all_time$/.exec(id)
  if (allTime) {
    return {
      label: `Gasto histórico en ${categoryLabel(allTime[1])}`,
      formulaKey: "F17",
    }
  }
  const period = /^spending_by_category_(.+)$/.exec(id)
  if (period) {
    return {
      label: `Gasto en ${categoryLabel(period[1])}`,
      formulaKey: "F17",
    }
  }
  return null
}

export function kpiMeta(kpi: Kpi): KpiMeta {
  const meta = KPI_META[kpi.id] ?? categoryMeta(kpi.id)
  return {
    label: meta?.label ?? humanizeSlug(kpi.id),
    formulaKey: meta?.formulaKey ?? kpi.formula_key,
  }
}

export function kpiLabel(kpi: Kpi): string {
  const { label } = kpiMeta(kpi)
  if (!kpi.period || !WINDOW_KPI_IDS.has(kpi.id)) return label
  const months = monthsBetween(kpi.period.from, kpi.period.to)
  return `${label} (${months} meses)`
}

export function kpiDefinition(kpi: Kpi): string {
  return formulaText(kpi.formula_key || kpiMeta(kpi).formulaKey)
}

export function kpiPeriodLabel(kpi: Kpi): string | null {
  if (!kpi.period) return null
  return formatMonthRange(kpi.period.from, kpi.period.to)
}

export function describeKpiUnavailable(reason: string | null): string {
  switch (reason) {
    case "insufficient_history":
      return "Necesitas al menos 3 meses de datos para este indicador."
    case "not_modeled":
      return "Este indicador aún no está disponible."
    default:
      return "No disponible por ahora."
  }
}
