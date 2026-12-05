import * as React from "react"
import { cn } from "cn"

import { Logo } from "@/components/atoms"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty"

type ErrorPageTemplateProps = {
  title: React.ReactNode
  description?: React.ReactNode
  icon?: React.ReactNode
  action?: React.ReactNode
  showLogo?: boolean
  className?: string
}

function ErrorPageTemplate({
  title,
  description,
  icon,
  action,
  showLogo = false,
  className,
}: ErrorPageTemplateProps) {
  return (
    <main
      data-slot="error-page-template"
      className={cn(
        "flex min-h-dvh flex-col items-center justify-center gap-6 bg-background p-6 text-foreground",
        className
      )}
    >
      {showLogo ? <Logo size={30} /> : null}
      <Empty className="max-w-md border-0">
        <EmptyHeader>
          {icon ? <EmptyMedia variant="icon">{icon}</EmptyMedia> : null}
          <EmptyTitle role="heading" aria-level={1} className="text-lg">
            {title}
          </EmptyTitle>
          {description ? (
            <EmptyDescription>{description}</EmptyDescription>
          ) : null}
        </EmptyHeader>
        {action ? <EmptyContent>{action}</EmptyContent> : null}
      </Empty>
    </main>
  )
}

export { ErrorPageTemplate }
