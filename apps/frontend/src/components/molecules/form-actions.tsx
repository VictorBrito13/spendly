import * as React from "react"
import { cn } from "cn"

type FormActionsProps = {
  children: React.ReactNode
  sticky?: boolean
  className?: string
}

function FormActions({ children, sticky = true, className }: FormActionsProps) {
  return (
    <div
      data-slot="form-actions"
      className={cn(
        "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end",
        sticky &&
          "sticky bottom-0 z-(--z-sticky) rounded-xl border border-border bg-card/95 p-4 backdrop-blur supports-[backdrop-filter]:bg-card/80",
        className
      )}
    >
      {children}
    </div>
  )
}

export { FormActions }
