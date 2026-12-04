import * as React from "react"
import { cn } from "cn"

type TransactionRowProps = {
  note: React.ReactNode
  detail?: React.ReactNode
  amount: React.ReactNode
  badges?: React.ReactNode
  trailing?: React.ReactNode
  className?: string
}

function TransactionRow({
  note,
  detail,
  amount,
  badges,
  trailing,
  className,
}: TransactionRowProps) {
  return (
    <div
      data-slot="transaction-row"
      className={cn(
        "flex items-center justify-between gap-3 border-b border-border py-3 last:border-b-0",
        className
      )}
    >
      <div className="flex min-w-0 flex-col gap-0.5">
        <div className="flex flex-wrap items-center gap-2">
          <span className="truncate text-[15px] font-medium text-foreground">
            {note}
          </span>
          {badges}
        </div>
        {detail ? (
          <span className="truncate text-xs text-muted-foreground">{detail}</span>
        ) : null}
      </div>
      <div className="flex shrink-0 items-center gap-2">
        {amount}
        {trailing}
      </div>
    </div>
  )
}

export { TransactionRow }
