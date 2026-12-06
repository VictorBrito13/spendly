"use client"

import { AssetSymbol } from "@/components/atoms"
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
} from "@/components/ui/combobox"

import type { AssetOption } from "../api/types"
import { ASSET_CLASS_LABELS } from "../domain/investment"

type AssetComboboxProps = {
  id?: string
  label: string
  assets: AssetOption[]
  value: string
  onChange: (assetId: string) => void
  disabled?: boolean
  placeholder?: string
}

function AssetCombobox({
  id,
  label,
  assets,
  value,
  onChange,
  disabled = false,
  placeholder = "Buscar activo…",
}: AssetComboboxProps) {
  const selected = assets.find((asset) => asset.id === value) ?? null

  return (
    <Combobox
      items={assets}
      value={selected}
      onValueChange={(asset) => onChange(asset?.id ?? "")}
      itemToStringLabel={(asset) => asset.symbol}
      isItemEqualToValue={(left, right) => left.id === right.id}
    >
      <ComboboxInput
        id={id}
        aria-label={label}
        placeholder={placeholder}
        disabled={disabled}
      />
      <ComboboxContent>
        <ComboboxEmpty>No encontramos activos.</ComboboxEmpty>
        <ComboboxList>
          {(asset: AssetOption) => (
            <ComboboxItem key={asset.id} value={asset}>
              <AssetSymbol>{asset.symbol}</AssetSymbol>
              <span className="text-muted-foreground">
                {ASSET_CLASS_LABELS[asset.class] ?? asset.class}
              </span>
            </ComboboxItem>
          )}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  )
}

export { AssetCombobox }
