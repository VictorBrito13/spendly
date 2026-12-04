import * as React from "react"
import { CircleCheck, Info, TriangleAlert } from "lucide-react"
import { cn } from "cn"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"

import type { FormAlertTone } from "./auth-errors"

const TONE_CLASS: Record<FormAlertTone, string> = {
  danger:
    "border-destructive/20 bg-destructive-subtle text-destructive-text [&_[data-slot=alert-description]]:text-current/90",
  warning:
    "border-warning/30 bg-warning-subtle text-warning-text [&_[data-slot=alert-description]]:text-current/90",
  info: "border-info/20 bg-info-subtle text-info-text [&_[data-slot=alert-description]]:text-current/90",
  success:
    "border-success/20 bg-success-subtle text-success-text [&_[data-slot=alert-description]]:text-current/90",
}

const TONE_ICON: Record<FormAlertTone, React.ReactNode> = {
  danger: <TriangleAlert aria-hidden="true" />,
  warning: <TriangleAlert aria-hidden="true" />,
  info: <Info aria-hidden="true" />,
  success: <CircleCheck aria-hidden="true" />,
}

type FormAlertProps = React.ComponentProps<"div"> & {
  tone: FormAlertTone
  title?: React.ReactNode
  children?: React.ReactNode
}

function FormAlert({
  tone,
  title,
  children,
  className,
  ...props
}: FormAlertProps) {
  return (
    <Alert
      className={cn("rounded-xl px-3 py-2.5 focus-visible:outline-none", TONE_CLASS[tone], className)}
      {...props}
    >
      {TONE_ICON[tone]}
      {title ? <AlertTitle>{title}</AlertTitle> : null}
      {children ? <AlertDescription>{children}</AlertDescription> : null}
    </Alert>
  )
}

export { FormAlert }
