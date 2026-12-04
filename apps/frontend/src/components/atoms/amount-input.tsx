import * as React from "react"
import { cn } from "cn"

import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
} from "@/components/ui/input-group"

type AmountInputProps = Omit<React.ComponentProps<"input">, "type"> & {
  suffix?: React.ReactNode
  containerClassName?: string
}

function AmountInput({
  suffix = "MXN",
  className,
  containerClassName,
  inputMode = "decimal",
  ...props
}: AmountInputProps) {
  return (
    <InputGroup
      className={cn("h-tap bg-card lg:h-9", containerClassName)}
      data-slot="amount-input"
    >
      <InputGroupInput
        type="text"
        inputMode={inputMode}
        autoComplete="off"
        className={cn("text-base tabular-nums lg:text-sm", className)}
        {...props}
      />
      {suffix ? (
        <InputGroupAddon align="inline-end">
          <InputGroupText className="text-xs uppercase">{suffix}</InputGroupText>
        </InputGroupAddon>
      ) : null}
    </InputGroup>
  )
}

export { AmountInput }
