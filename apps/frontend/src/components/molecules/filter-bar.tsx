import * as React from "react"
import { cn } from "cn"

type FilterBarProps = {
  children: React.ReactNode
  actions?: React.ReactNode
  className?: string
}

function FilterBar({ children, actions, className }: FilterBarProps) {
  return (
    <div
      data-slot="filter-bar"
      className={cn(
        "flex flex-wrap items-center justify-between gap-2",
        className
      )}
    >
      <div className="flex flex-1 flex-wrap items-center gap-2">{children}</div>
      {actions ? (
        <div className="flex items-center gap-2">{actions}</div>
      ) : null}
    </div>
  )
}

export { FilterBar }
