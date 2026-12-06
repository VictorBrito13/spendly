import type { TransactionType } from "./types"

const MINUS = "\u2212"

export type ParsedAmount = {
  canonical: string
  value: number
  scale: number
}

export function parseAmountInput(raw: string): ParsedAmount | null {
  let value = raw.trim().replace(/\s/g, "").replace(/^\$/, "")
  if (!value) return null

  const negative = value.startsWith("-")
  if (negative) value = value.slice(1)
  if (!value) return null

  if (value.includes(",") && value.includes(".")) {
    const lastComma = value.lastIndexOf(",")
    const lastDot = value.lastIndexOf(".")
    value =
      lastComma > lastDot
        ? value.replace(/\./g, "").replace(",", ".")
        : value.replace(/,/g, "")
  } else if (value.includes(",")) {
    const [integer, ...rest] = value.split(",")
    if (rest.length !== 1 || !rest[0]) return null
    const fraction = rest[0]
    if (!/^\d+$/.test(integer) || !/^\d+$/.test(fraction)) return null
    value =
      fraction.length === 3 && integer.length <= 3
        ? `${integer}${fraction}`
        : `${integer}.${fraction}`
  }

  if (!/^\d+(\.\d+)?$/.test(value)) return null

  const [integerRaw, fractionRaw = ""] = value.split(".")
  if (fractionRaw.length > 2) return null

  const integer = integerRaw.replace(/^0+(?=\d)/, "")
  const fraction = fractionRaw.padEnd(2, "0")
  const canonical = `${negative ? "-" : ""}${integer}.${fraction}`
  const numeric = Number(canonical)
  if (!Number.isFinite(numeric)) return null

  return {
    canonical,
    value: numeric,
    scale: fractionRaw.length,
  }
}

export function canonicalAmount(raw: string): string {
  return parseAmountInput(raw)?.canonical ?? raw
}

export function amountToNumber(raw: string): number {
  const parsed = parseAmountInput(raw)
  return parsed ? parsed.value : 0
}

export function formatMxn(raw: string): string {
  const parsed = parseAmountInput(raw)
  if (!parsed) return "$0.00"

  const [integer, fraction] = parsed.canonical
    .replace("-", "")
    .split(".")
  const grouped = integer.replace(/\B(?=(\d{3})+(?!\d))/g, ",")
  const sign = parsed.canonical.startsWith("-") ? MINUS : ""
  return `${sign}$${grouped}.${fraction}`
}

export function formatTransactionAmount(item: {
  amount: string
  type: TransactionType
}): string {
  const formatted = formatMxn(item.amount)
  if (item.type === "expense") return `${MINUS}${formatted}`
  if (item.type === "income") return `+${formatted}`
  return formatted
}

export function formatDate(isoDate: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(isoDate)
  if (!match) return isoDate
  return `${match[3]}/${match[2]}/${match[1]}`
}

export function todayIsoDate(): string {
  const now = new Date()
  const month = String(now.getMonth() + 1).padStart(2, "0")
  const day = String(now.getDate()).padStart(2, "0")
  return `${now.getFullYear()}-${month}-${day}`
}

export function isValidIsoDate(value: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const date = new Date(`${value}T00:00:00.000Z`)
  return !Number.isNaN(date.getTime()) && date.toISOString().slice(0, 10) === value
}
