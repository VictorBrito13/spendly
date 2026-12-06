const MONTH_PATTERN = /^(\d{4})-(0[1-9]|1[0-2])$/

const SHORT_MONTHS = [
  "Ene",
  "Feb",
  "Mar",
  "Abr",
  "May",
  "Jun",
  "Jul",
  "Ago",
  "Sep",
  "Oct",
  "Nov",
  "Dic",
]

const LONG_MONTHS = [
  "enero",
  "febrero",
  "marzo",
  "abril",
  "mayo",
  "junio",
  "julio",
  "agosto",
  "septiembre",
  "octubre",
  "noviembre",
  "diciembre",
]

type MonthParts = {
  year: number
  month: number
}

function partsOf(value: string): MonthParts | null {
  const match = MONTH_PATTERN.exec(value)
  if (!match) return null
  return { year: Number(match[1]), month: Number(match[2]) }
}

function pad(value: number, size = 2) {
  return String(value).padStart(size, "0")
}

function fromParts({ year, month }: MonthParts) {
  return `${pad(year, 4)}-${pad(month)}`
}

function monthIndex(parts: MonthParts) {
  return parts.year * 12 + (parts.month - 1)
}

export function isMonth(value: unknown): value is string {
  return typeof value === "string" && MONTH_PATTERN.test(value)
}

export function parseMonth(value: unknown): string | null {
  if (typeof value !== "string") return null
  const parts = partsOf(value.trim())
  return parts ? fromParts(parts) : null
}

export function addMonths(value: string, delta: number): string {
  const parts = partsOf(value)
  if (!parts) return value
  const index = monthIndex(parts) + delta
  const year = Math.floor(index / 12)
  const month = (index % 12 + 12) % 12 + 1
  return fromParts({ year, month })
}

export function compareMonths(left: string, right: string): number {
  const leftParts = partsOf(left)
  const rightParts = partsOf(right)
  if (!leftParts || !rightParts) return 0
  return monthIndex(leftParts) - monthIndex(rightParts)
}

export function monthsBetween(from: string, to: string): number {
  return Math.abs(compareMonths(from, to)) + 1
}

export function monthRange(from: string, to: string): string[] {
  if (!isMonth(from) || !isMonth(to)) return []
  const start = compareMonths(from, to) <= 0 ? from : to
  const end = compareMonths(from, to) <= 0 ? to : from
  const months: string[] = []
  let current = start
  for (let guard = 0; guard < 240; guard += 1) {
    months.push(current)
    if (current === end) break
    current = addMonths(current, 1)
  }
  return months
}

export function lastNMonths(anchor: string, count: number): string[] {
  const size = Math.max(1, Math.floor(count))
  const months: string[] = []
  for (let offset = size - 1; offset >= 0; offset -= 1) {
    months.push(addMonths(anchor, -offset))
  }
  return months
}

export function monthFromDate(date: Date): string {
  return fromParts({
    year: date.getFullYear(),
    month: date.getMonth() + 1,
  })
}

export function currentMonth(now: Date = new Date()): string {
  return monthFromDate(now)
}

export function lastCompleteMonth(now: Date = new Date()): string {
  return addMonths(monthFromDate(now), -1)
}

export function monthToDate(value: string): Date {
  const parts = partsOf(value)
  const base = parts ?? { year: 1970, month: 1 }
  return new Date(base.year, base.month - 1, 1)
}

export function formatMonthLabel(
  value: string,
  style: "short" | "long" = "short"
): string {
  const parts = partsOf(value)
  if (!parts) return value
  if (style === "long") {
    return `${LONG_MONTHS[parts.month - 1]} de ${parts.year}`
  }
  return `${SHORT_MONTHS[parts.month - 1]} ${parts.year}`
}

export function capitalize(value: string) {
  return value.charAt(0).toUpperCase() + value.slice(1)
}

export function formatMonthRange(from: string, to: string): string {
  if (from === to) return formatMonthLabel(from)
  const fromParts = partsOf(from)
  const toParts = partsOf(to)
  if (!fromParts || !toParts) return `${from} – ${to}`
  if (fromParts.year === toParts.year) {
    return `${SHORT_MONTHS[fromParts.month - 1]} – ${SHORT_MONTHS[toParts.month - 1]} ${toParts.year}`
  }
  return `${formatMonthLabel(from)} – ${formatMonthLabel(to)}`
}
