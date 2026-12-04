import * as React from "react"
import { cn } from "cn"

type MoneyKind = "in" | "out" | "transfer" | "deficit"

type MoneyTextProps = Omit<React.ComponentProps<"span">, "children"> & {
  value: number
  kind?: MoneyKind
  currency?: string
  locale?: string
  /** Show the leading +/- sign. Defaults to true. */
  showSign?: boolean
  /** Force a color instead of the one implied by `kind`. */
  muted?: boolean
  size?: "xs" | "sm" | "base" | "lg" | "kpi" | "display"
}

const KIND_CLASS: Record<MoneyKind, string> = {
  in: "text-money-in",
  out: "text-money-out",
  transfer: "text-money-transfer",
  deficit: "text-money-deficit",
}

const SIZE_CLASS: Record<NonNullable<MoneyTextProps["size"]>, string> = {
  xs: "text-xs",
  sm: "text-sm",
  base: "text-base",
  lg: "text-2xl",
  kpi: "text-kpi",
  display: "text-display",
}

const formatterCache = new Map<string, Intl.NumberFormat>()

function getFormatter(locale: string, currency: string) {
  const key = `${locale}:${currency}`
  let formatter = formatterCache.get(key)
  if (!formatter) {
    formatter = new Intl.NumberFormat(locale, {
      style: "currency",
      currency,
      currencyDisplay: "narrowSymbol",
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    })
    formatterCache.set(key, formatter)
  }
  return formatter
}

function formatMoney(
  value: number,
  options: { locale?: string; currency?: string } = {}
) {
  const { locale = "es-MX", currency = "MXN" } = options
  return getFormatter(locale, currency).format(Math.abs(value))
}

function MoneyText({
  value,
  kind = "out",
  currency = "MXN",
  locale = "es-MX",
  showSign = true,
  muted = false,
  size = "sm",
  className,
  ...props
}: MoneyTextProps) {
  const resolvedKind: MoneyKind = value < 0 ? "deficit" : kind
  const sign = !showSign
    ? ""
    : value < 0 || resolvedKind === "out" || resolvedKind === "deficit"
      ? "−"
      : resolvedKind === "in"
        ? "+"
        : ""

  return (
    <span
      data-slot="money-text"
      data-kind={resolvedKind}
      className={cn(
        "font-medium tabular-nums whitespace-nowrap",
        muted ? "text-muted-foreground" : KIND_CLASS[resolvedKind],
        SIZE_CLASS[size],
        className
      )}
      {...props}
    >
      {sign}
      {formatMoney(value, { locale, currency })}
    </span>
  )
}

export { MoneyText, formatMoney }
export type { MoneyKind, MoneyTextProps }
