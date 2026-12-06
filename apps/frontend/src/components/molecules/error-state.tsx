import * as React from "react"
import { cn } from "cn"
import { TriangleAlert } from "lucide-react"

import { Button } from "@/components/ui/button"

type ErrorStateProps = {
  title?: React.ReactNode
  description?: React.ReactNode
  retryLabel?: string
  onRetry?: () => void
  className?: string
}

function ErrorState({
  title = "No pudimos cargar la información",
  description,
  retryLabel = "Reintentar",
  onRetry,
  className,
}: ErrorStateProps) {
  return (
    <div
      role="alert"
      data-slot="error-state"
      className={cn(
        "flex items-start gap-3 rounded-xl border border-destructive/20 bg-destructive-subtle p-4 text-destructive-text",
        className
      )}
    >
      <TriangleAlert aria-hidden="true" className="mt-0.5 size-5 shrink-0" />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <p className="text-sm font-medium">{title}</p>
        {description ? (
          <p className="text-sm text-destructive-text/90">{description}</p>
        ) : null}
        {onRetry ? (
          <div className="mt-2">
            <Button type="button" variant="outline" size="sm" onClick={onRetry}>
              {retryLabel}
            </Button>
          </div>
        ) : null}
      </div>
    </div>
  )
}

export { ErrorState }
