import * as React from "react"
import { cn } from "cn"
import { ArrowDown, ArrowUp, Minus } from "lucide-react"

type TrendTone = "positive" | "negative" | "neutral"

type TrendIndicatorProps = {
  /** Percentage value, e.g. 12 or 3.1. */
  value: number
  direction?: "up" | "down" | "flat"
  tone?: TrendTone
  /** Force a color instead of deriving it from direction. */
  className?: string
}

const TONE_CLASS: Record<TrendTone, string> = {
  positive: "text-money-in",
  negative: "text-money-deficit",
  neutral: "text-muted-foreground",
}

function TrendIndicator({
  value,
  direction = value >= 0 ? "up" : "down",
  tone,
  className,
}: TrendIndicatorProps) {
  const resolvedTone: TrendTone =
    tone ?? (direction === "flat" ? "neutral" : direction === "up" ? "positive" : "negative")
  const Icon = direction === "flat" ? Minus : direction === "up" ? ArrowUp : ArrowDown

  const label = new Intl.NumberFormat("es-MX", {
    maximumFractionDigits: 1,
  }).format(Math.abs(value))

  return (
    <span
      data-slot="trend-indicator"
      data-tone={resolvedTone}
      className={cn(
        "inline-flex items-center gap-0.5 text-[13px] font-medium tabular-nums",
        TONE_CLASS[resolvedTone],
        className
      )}
    >
      <Icon aria-hidden="true" className="size-3.5" />
      {label}%
    </span>
  )
}

export { TrendIndicator }
export type { TrendTone }
