"use client"

import * as React from "react"
import { cn } from "cn"
import { Eye, EyeOff } from "lucide-react"

import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@/components/ui/field"
import {
  InputGroup,
  InputGroupButton,
  InputGroupInput,
} from "@/components/ui/input-group"

type PasswordFieldProps = Omit<React.ComponentProps<"input">, "type"> & {
  label: string
  hint?: React.ReactNode
  error?: React.ReactNode
  containerClassName?: string
  visible?: boolean
  onVisibilityChange?: (visible: boolean) => void
}

function PasswordField({
  label,
  hint,
  error,
  id,
  className,
  containerClassName,
  visible: visibleProp,
  onVisibilityChange,
  ...props
}: PasswordFieldProps) {
  const generatedId = React.useId()
  const fieldId = id ?? generatedId
  const [internalVisible, setInternalVisible] = React.useState(false)
  const visible = visibleProp ?? internalVisible

  const toggleVisible = () => {
    const next = !visible
    if (onVisibilityChange) {
      onVisibilityChange(next)
    } else {
      setInternalVisible(next)
    }
  }

  return (
    <Field
      data-invalid={error ? true : undefined}
      className={containerClassName}
    >
      <FieldLabel htmlFor={fieldId}>{label}</FieldLabel>
      <InputGroup className="h-tap bg-card lg:h-9">
        <InputGroupInput
          id={fieldId}
          type={visible ? "text" : "password"}
          aria-invalid={error ? true : undefined}
          className={cn("text-base lg:text-sm", className)}
          {...props}
        />
        <InputGroupButton
          type="button"
          size="icon-sm"
          variant="ghost"
          aria-label={visible ? "Ocultar contraseña" : "Mostrar contraseña"}
          aria-pressed={visible}
          onClick={toggleVisible}
        >
          {visible ? <EyeOff /> : <Eye />}
        </InputGroupButton>
      </InputGroup>
      {error ? (
        <FieldError>{error}</FieldError>
      ) : hint ? (
        <FieldDescription>{hint}</FieldDescription>
      ) : null}
    </Field>
  )
}

export { PasswordField }
