import * as React from "react"
import { cn } from "cn"

import { StatusBadge } from "@/components/atoms/status-badge"
import type { StatusTone } from "@/components/atoms/status-badge"

type SyncStatusProps = {
  tone: StatusTone
  label: React.ReactNode
  detail?: React.ReactNode
  className?: string
}

function SyncStatus({ tone, label, detail, className }: SyncStatusProps) {
  return (
    <div
      data-slot="sync-status"
      className={cn("flex flex-wrap items-center gap-2", className)}
    >
      <StatusBadge tone={tone}>{label}</StatusBadge>
      {detail ? (
        <span className="text-xs text-muted-foreground">{detail}</span>
      ) : null}
    </div>
  )
}

export { SyncStatus }
