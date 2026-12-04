import * as React from "react"
import { cn } from "cn"

type AllocationPart = {
  label?: React.ReactNode
  value: number
  /** Any CSS color, normally `var(--chart-n)`. */
  color: string
}

type AllocationBarProps = {
  parts: AllocationPart[]
  showLegend?: boolean
  height?: number
  className?: string
}

function AllocationBar({
  parts,
  showLegend = false,
  height = 14,
  className,
}: AllocationBarProps) {
  const total = parts.reduce((sum, part) => sum + part.value, 0)

  return (
    <div data-slot="allocation-bar" className={cn("flex flex-col gap-4", className)}>
      <div className="flex w-full overflow-hidden" style={{ height }}>
        {parts.map((part, index) => (
          <div
            key={index}
            className="h-full first:rounded-l-[3px] last:rounded-r-[3px]"
            style={{
              width: `${total > 0 ? (part.value / total) * 100 : 0}%`,
              backgroundColor: part.color,
              marginRight: index < parts.length - 1 ? 2 : 0,
            }}
          />
        ))}
      </div>
      {showLegend ? (
        <div className="flex flex-col gap-2">
          {parts.map((part, index) => (
            <div
              key={index}
              className="flex items-center justify-between gap-3"
            >
              <span className="flex items-center gap-2 text-sm text-foreground">
                <span
                  aria-hidden="true"
                  className="size-2.5 shrink-0 rounded-[3px]"
                  style={{ backgroundColor: part.color }}
                />
                {part.label}
              </span>
              <span className="text-sm font-medium tabular-nums text-foreground">
                {total > 0 ? Math.round((part.value / total) * 100) : 0}%
              </span>
            </div>
          ))}
        </div>
      ) : null}
    </div>
  )
}

export { AllocationBar }
export type { AllocationPart }
