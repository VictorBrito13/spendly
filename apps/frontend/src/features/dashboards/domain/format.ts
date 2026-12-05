const MINUS = "\u2212"
const DECIMAL_PATTERN = /^-?\d+(\.\d+)?$/
const DASH = "—"

const moneyFormatters = new Map<string, Intl.NumberFormat>()

function moneyFormatter(currency: string) {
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

function normalizeMinus(value: string) {
  return value.replace(/-/g, MINUS).replace(/\u00a0/g, " ")
}

export function parseDecimal(value: unknown): number | null {
  if (typeof value === "number") {
    return Number.isFinite(value) ? value : null
  }
  if (typeof value !== "string") return null
  const trimmed = value.trim()
  if (!DECIMAL_PATTERN.test(trimmed)) return null
  const parsed = Number(trimmed)
  return Number.isFinite(parsed) ? parsed : null
}

function splitDecimal(value: string) {
  const trimmed = value.trim()
  if (!DECIMAL_PATTERN.test(trimmed)) return null
  const negative = trimmed.startsWith("-")
  const unsigned = negative ? trimmed.slice(1) : trimmed
  const [integer, fraction = ""] = unsigned.split(".")
  return { negative, integer, fraction }
}

function shiftDecimal(
  value: string,
  places: number,
  minDecimals = 0
): string | null {
  const parts = splitDecimal(value)
  if (!parts) return null

  const digits = `${parts.integer}${parts.fraction}`
  const point = parts.integer.length + places

  let integer: string
  let fraction: string
  if (point <= 0) {
    integer = "0"
    fraction = `${"0".repeat(-point)}${digits}`
  } else if (point >= digits.length) {
    integer = `${digits}${"0".repeat(point - digits.length)}`
    fraction = ""
  } else {
    integer = digits.slice(0, point)
    fraction = digits.slice(point)
  }

  integer = integer.replace(/^0+(?=\d)/, "") || "0"
  fraction = fraction.replace(/0+$/, "")
  while (fraction.length < minDecimals) fraction += "0"

  const sign = parts.negative && /[1-9]/.test(digits) ? "-" : ""
  return fraction ? `${sign}${integer}.${fraction}` : `${sign}${integer}`
}

export function percentToFraction(value: string): string | null {
  return shiftDecimal(value, -2, 2)
}

export function fractionToPercent(value: string): string | null {
  return shiftDecimal(value, 2)
}

export function trimDecimalZeros(value: string): string {
  if (!DECIMAL_PATTERN.test(value.trim())) return value
  const trimmed = value.trim()
  if (!trimmed.includes(".")) return trimmed
  return trimmed.replace(/\.?0+$/, "")
}

export function canonicalMoneyString(value: string): string | null {
  const parts = splitDecimal(value)
  if (!parts || parts.fraction.length > 2) return null
  const sign = parts.negative ? "-" : ""
  const integer = parts.integer.replace(/^0+(?=\d)/, "") || "0"
  return `${sign}${integer}.${parts.fraction.padEnd(2, "0")}`
}

export function formatMoney(
  value: string | number | null | undefined,
  options: { currency?: string; signed?: boolean } = {}
): string {
  const amount = parseDecimal(value)
  if (amount === null) return DASH
  const formatted = moneyFormatter(options.currency ?? "MXN").format(amount)
  const text = normalizeMinus(formatted)
  return options.signed && amount > 0 ? `+${text}` : text
}

export function formatSignedMoney(
  value: string | number | null | undefined,
  currency = "MXN"
): string {
  return formatMoney(value, { currency, signed: true })
}

export function formatPercent(
  value: string | number | null | undefined,
  options: { signed?: boolean } = {}
): string {
  const amount = parseDecimal(value)
  if (amount === null) return DASH
  const formatter = new Intl.NumberFormat("es-MX", {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2,
    signDisplay: options.signed ? "exceptZero" : "auto",
  })
  return `${normalizeMinus(formatter.format(amount))} %`
}

export function formatCount(value: string | number | null | undefined): string {
  const amount = parseDecimal(value)
  if (amount === null) return DASH
  return new Intl.NumberFormat("es-MX", {
    maximumFractionDigits: 0,
  }).format(amount)
}

export function formatMonths(value: string | number | null | undefined): string {
  const amount = parseDecimal(value)
  if (amount === null) return DASH
  const text = new Intl.NumberFormat("es-MX", {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2,
  }).format(amount)
  return `${text} ${Math.abs(amount) === 1 ? "mes" : "meses"}`
}

export type KpiUnit = "money_mxn" | "percent" | "count" | "months"

export function formatKpiValue(
  value: string | null | undefined,
  unit: KpiUnit
): string {
  if (value === null || value === undefined) return DASH
  switch (unit) {
    case "money_mxn":
      return formatMoney(value)
    case "percent":
      return formatPercent(value)
    case "count":
      return formatCount(value)
    case "months":
      return formatMonths(value)
    default:
      return formatMoney(value)
  }
}
