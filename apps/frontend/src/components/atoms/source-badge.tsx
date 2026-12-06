import * as React from "react"
import { cn } from "cn"

import { Badge } from "@/components/ui/badge"

type SourceBadgeProps = {
  children: React.ReactNode
  className?: string
}

function SourceBadge({ children, className }: SourceBadgeProps) {
  return (
    <Badge
      data-slot="source-badge"
      variant="secondary"
      className={cn(
        "rounded-md border-transparent px-2 py-0.5 text-xs font-medium",
        className
      )}
    >
      {children}
    </Badge>
  )
}

export { SourceBadge }
