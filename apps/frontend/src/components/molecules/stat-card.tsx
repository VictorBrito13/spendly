import * as React from "react"
import { cn } from "cn"

import { Card } from "@/components/ui/card"

type StatCardProps = {
  label: React.ReactNode
  value: React.ReactNode
  trend?: React.ReactNode
  hero?: boolean
  className?: string
}

function StatCard({ label, value, trend, hero, className }: StatCardProps) {
  return (
    <Card
      data-slot="stat-card"
      className={cn(
        "gap-2 rounded-xl border border-border p-4 ring-0 lg:p-5",
        hero && "col-span-2",
        className
      )}
    >
      <span className="text-[13px] text-muted-foreground">{label}</span>
      <div className="flex flex-wrap items-baseline gap-2.5">
        {typeof value === "string" || typeof value === "number" ? (
          <span
            className={cn(
              "font-semibold tabular-nums text-foreground",
              hero ? "text-kpi" : "text-2xl"
            )}
          >
            {value}
          </span>
        ) : (
          value
        )}
        {trend}
      </div>
    </Card>
  )
}

export { StatCard }
