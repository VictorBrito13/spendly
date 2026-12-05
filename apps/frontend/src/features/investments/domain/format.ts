import type { PortfolioCurrency } from "./investment"

const moneyFormatters = new Map<string, Intl.NumberFormat>()

function moneyFormatter(currency: PortfolioCurrency) {
  const cached = moneyFormatters.get(currency)
  if (cached) return cached

  const formatter = new Intl.NumberFormat("es-MX", {
    style: "currency",
    currency,
    currencyDisplay: currency === "USD" ? "code" : "narrowSymbol",
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
  moneyFormatters.set(currency, formatter)
  return formatter
}

function normalizeMinus(value: string): string {
  return value.replace(/^-/, "−")
}

export function decimalValue(value: string | number | null | undefined): number {
  if (value === null || value === undefined) return 0
  const parsed = typeof value === "number" ? value : Number(value)
  return Number.isFinite(parsed) ? parsed : 0
}

export function parseDecimalString(
  value: string | null | undefined
): number | null {
  if (value === null || value === undefined) return null
  const trimmed = value.trim()
  if (!/^-?\d+(\.\d+)?$/.test(trimmed)) return null
  const parsed = Number(trimmed)
  return Number.isFinite(parsed) ? parsed : null
}

export function formatMoney(
  value: string | number | null | undefined,
  currency: PortfolioCurrency = "MXN"
): string {
  return normalizeMinus(
    moneyFormatter(currency).format(decimalValue(value)).replace(/\u00a0/g, " ")
  )
}

export function formatSignedMoney(
  value: string | number | null | undefined,
  currency: PortfolioCurrency = "MXN"
): string {
  const amount = decimalValue(value)
  const formatted = formatMoney(amount, currency)
  return amount > 0 ? `+${formatted}` : formatted
}

export function formatPercent(
  value: string | number | null | undefined,
  options: { signed?: boolean } = {}
): string {
  if (value === null || value === undefined) return "—"
  const amount = decimalValue(value)
  const formatter = new Intl.NumberFormat("es-MX", {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2,
    signDisplay: options.signed ? "exceptZero" : "auto",
  })
  return `${normalizeMinus(formatter.format(amount))} %`
}

export function formatQuantity(
  value: string | number | null | undefined,
  decimals = 8
): string {
  const formatter = new Intl.NumberFormat("es-MX", {
    minimumFractionDigits: 0,
    maximumFractionDigits: decimals,
  })
  return formatter.format(decimalValue(value))
}

export function formatDate(value: string | null | undefined): string {
  if (!value) return "—"
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value)
  if (!match) return value
  return `${match[3]}/${match[2]}/${match[1]}`
}

export function describeInvestmentWarning(warning: string): string {
  switch (warning) {
    case "unpaired_conversion":
      return "Hay una conversión sin par vinculado; revisa sus dos movimientos."
    case "estimated_fx":
      return "El tipo de cambio es estimado."
    case "unpriced_conversion":
      return "Hay una conversión sin valor registrado; no se usa como precio cero."
    default:
      return "Hay datos del portafolio que requieren revisión."
  }
}

export function todayIsoDate(date = new Date()): string {
  const month = String(date.getMonth() + 1).padStart(2, "0")
  const day = String(date.getDate()).padStart(2, "0")
  return `${date.getFullYear()}-${month}-${day}`
}
