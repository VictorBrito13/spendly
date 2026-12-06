import * as React from "react"
import { cn } from "cn"

type AssetSymbolProps = {
  children: React.ReactNode
  className?: string
}

function AssetSymbol({ children, className }: AssetSymbolProps) {
  return (
    <span
      data-slot="asset-symbol"
      className={cn(
        "inline-flex items-center rounded-md bg-secondary px-1.5 py-0.5 font-mono text-xs font-medium text-secondary-foreground tabular-nums",
        className
      )}
    >
      {children}
    </span>
  )
}

export { AssetSymbol }
