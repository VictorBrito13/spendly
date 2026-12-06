import * as React from "react"
import { cn } from "cn"
import { Check, Clock, RefreshCw, TriangleAlert } from "lucide-react"

import { Badge } from "@/components/ui/badge"

type StatusTone = "success" | "warning" | "info" | "danger" | "neutral"

type StatusBadgeProps = {
  tone?: StatusTone
  icon?: React.ReactNode | null
  children: React.ReactNode
  className?: string
}

const TONE_CLASS: Record<StatusTone, string> = {
  success: "bg-success-subtle text-success-text",
  warning: "bg-warning-subtle text-warning-text",
  info: "bg-info-subtle text-info-text",
  danger: "bg-destructive-subtle text-destructive-text",
  neutral: "bg-secondary text-secondary-foreground",
}

const DEFAULT_ICON: Record<StatusTone, React.ReactNode> = {
  success: <Check aria-hidden="true" />,
  warning: <Clock aria-hidden="true" />,
  info: <RefreshCw aria-hidden="true" />,
  danger: <TriangleAlert aria-hidden="true" />,
  neutral: null,
}

function StatusBadge({
  tone = "neutral",
  icon,
  children,
  className,
}: StatusBadgeProps) {
  const leading = icon === undefined ? DEFAULT_ICON[tone] : icon

  return (
    <Badge
      data-slot="status-badge"
      data-tone={tone}
      variant="ghost"
      className={cn(
        "gap-1.5 rounded-md border-transparent px-2 py-0.5 text-xs font-medium [&>svg]:size-3.5",
        TONE_CLASS[tone],
        className
      )}
    >
      {leading}
      {children}
    </Badge>
  )
}

export { StatusBadge }
export type { StatusTone }
