"use client"

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"

import type { CustodianOption } from "../api/types"
import { UNASSIGNED } from "../domain/investment"

type CustodianSelectProps = {
  id: string
  label: string
  value: string
  onChange: (value: string) => void
  custodians: CustodianOption[]
  allowUnassigned?: boolean
  placeholder?: string
  disabled?: boolean
}

function CustodianSelect({
  id,
  label,
  value,
  onChange,
  custodians,
  allowUnassigned = false,
  placeholder = "Selecciona un custodio",
  disabled = false,
}: CustodianSelectProps) {
  return (
    <Select
      value={value === "" ? undefined : value}
      onValueChange={onChange}
      disabled={disabled}
    >
      <SelectTrigger id={id} aria-label={label} className="w-full">
        <SelectValue placeholder={placeholder} />
      </SelectTrigger>
      <SelectContent>
        {allowUnassigned ? (
          <SelectItem value={UNASSIGNED}>Sin asignar</SelectItem>
        ) : null}
        {custodians.map((custodian) => (
          <SelectItem key={custodian.id} value={custodian.id}>
            {custodian.name}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  )
}

export { CustodianSelect }
