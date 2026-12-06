const MINUS = "\u2212"

export function formatImportDate(value: string | null | undefined): string {
  if (!value) return "—"
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value)
  if (!match) return value
  return `${match[3]}/${match[2]}/${match[1]}`
}

export function formatImportDateTime(value: string | null | undefined): string {
  if (!value) return "—"
  const date = formatImportDate(value)
  const time = /T(\d{2}:\d{2})/.exec(value)?.[1]
  return time ? `${date} ${time}` : date
}

export function formatSignedMoney(
  value: string | number | null | undefined,
  options: { sign?: "positive" | "negative" | "none" } = {}
): string {
  const amount = decimalValue(value)
  const formatted = new Intl.NumberFormat("es-MX", {
    style: "currency",
    currency: "MXN",
    currencyDisplay: "narrowSymbol",
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
    .format(Math.abs(amount))
    .replace(/\u00a0/g, " ")
  const sign =
    options.sign === "none"
      ? ""
      : amount < 0 || options.sign === "negative"
        ? MINUS
        : options.sign === "positive"
          ? "+"
          : ""
  return `${sign}${formatted}`
}

export function formatQuantity(
  value: string | number | null | undefined,
  decimals = 8
): string {
  const amount = decimalValue(value)
  return new Intl.NumberFormat("es-MX", {
    minimumFractionDigits: 0,
    maximumFractionDigits: decimals,
  }).format(amount)
}

export function decimalValue(
  value: string | number | null | undefined
): number {
  if (value === null || value === undefined) return 0
  const parsed = typeof value === "number" ? value : Number(value)
  return Number.isFinite(parsed) ? parsed : 0
}

export function formatCount(value: number): string {
  return new Intl.NumberFormat("es-MX").format(value)
}
