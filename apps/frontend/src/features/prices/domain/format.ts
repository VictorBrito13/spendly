const MINUS = "\u2212"
const MAX_SCALE = 8
const MIN_FRACTION_DIGITS = 2

export type ParsedDecimal = {
  canonical: string
  value: number
  scale: number
}

function stripGrouping(value: string): string | null {
  if (!value.includes(",")) return value

  const lastComma = value.lastIndexOf(",")
  const lastDot = value.lastIndexOf(".")

  if (lastComma > lastDot) {
    const [integer, ...rest] = value.split(",")
    if (rest.length !== 1 || !rest[0]) return null
    if (!/^\d+$/.test(integer) || !/^\d+$/.test(rest[0])) return null
    const fraction = rest[0]
    return fraction.length === 3 && integer.length <= 3
      ? `${integer}${fraction}`
      : `${integer}.${fraction}`
  }

  return value.replace(/,/g, "")
}

export function parseDecimal(
  raw: string,
  options: { allowNegative?: boolean; maxScale?: number } = {}
): ParsedDecimal | null {
  const maxScale = options.maxScale ?? MAX_SCALE
  let value = raw.trim().replace(/\s/g, "").replace(/^\$/, "")
  if (!value) return null

  const negative = value.startsWith("-")
  if (negative) {
    if (!options.allowNegative) return null
    value = value.slice(1)
  } else if (value.startsWith("+")) {
    value = value.slice(1)
  }

  const ungrouped = stripGrouping(value)
  if (ungrouped === null) return null
  value = ungrouped

  if (!/^\d+(\.\d+)?$/.test(value)) return null

  const [integerRaw, fractionRaw = ""] = value.split(".")
  if (fractionRaw.length > maxScale) return null

  const integer = integerRaw.replace(/^0+(?=\d)/, "")
  const fraction = fractionRaw.replace(/0+$/, "")
  const canonical = `${negative ? "-" : ""}${integer}${
    fraction ? `.${fraction}` : ""
  }`
  const numeric = Number(canonical)
  if (!Number.isFinite(numeric)) return null

  return {
    canonical,
    value: numeric,
    scale: fractionRaw.length,
  }
}

export function parsePositiveDecimal(raw: string): string | null {
  const parsed = parseDecimal(raw)
  if (!parsed || parsed.value <= 0) return null
  return parsed.canonical
}

export function isPositiveDecimal(raw: string): boolean {
  return parsePositiveDecimal(raw) !== null
}

function groupInteger(integer: string): string {
  return integer.replace(/\B(?=(\d{3})+(?!\d))/g, ",")
}

function formatFraction(fraction: string, minimum: number): string {
  return fraction.padEnd(minimum, "0")
}

export function formatDecimal(
  raw: string | null | undefined,
  options: { minimumFractionDigits?: number; maximumFractionDigits?: number } = {}
): string {
  if (raw === null || raw === undefined) return "—"
  const parsed = parseDecimal(raw, { allowNegative: true })
  if (!parsed) return raw

  const minimum = Math.max(
    options.minimumFractionDigits ?? MIN_FRACTION_DIGITS,
    0
  )
  const maximum = Math.max(
    options.maximumFractionDigits ?? MAX_SCALE,
    minimum
  )

  const negative = parsed.canonical.startsWith("-")
  const unsigned = negative ? parsed.canonical.slice(1) : parsed.canonical
  const [integer, fraction = ""] = unsigned.split(".")
  const padded = formatFraction(fraction, minimum).slice(0, maximum)
  const grouped = groupInteger(integer)

  return `${negative ? MINUS : ""}${grouped}${padded ? `.${padded}` : ""}`
}

export function formatUsdPrice(raw: string | null | undefined): string {
  return `USD ${formatDecimal(raw)}`
}

export function formatMxnPrice(raw: string | null | undefined): string {
  return `$${formatDecimal(raw)}`
}

export function formatFxRate(raw: string | null | undefined): string {
  return formatDecimal(raw, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 8,
  })
}

export function formatPriceDate(value: string | null | undefined): string {
  if (!value) return "—"
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value)
  return match ? `${match[3]}/${match[2]}/${match[1]}` : value
}

export function todayIsoDate(date = new Date()): string {
  const month = String(date.getMonth() + 1).padStart(2, "0")
  const day = String(date.getDate()).padStart(2, "0")
  return `${date.getFullYear()}-${month}-${day}`
}

export function isValidIsoDate(value: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const date = new Date(`${value}T00:00:00.000Z`)
  return (
    !Number.isNaN(date.getTime()) &&
    date.toISOString().slice(0, 10) === value
  )
}

export function isFutureIsoDate(
  value: string,
  today = todayIsoDate()
): boolean {
  return isValidIsoDate(value) && value > today
}
