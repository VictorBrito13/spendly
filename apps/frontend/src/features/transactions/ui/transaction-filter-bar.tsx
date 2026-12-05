"use client"

import * as React from "react"
import { Search } from "lucide-react"

import { FilterBar } from "@/components/molecules"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"

import type { CatalogOption } from "../api/types"
import {
  TRANSACTION_SOURCES,
  TRANSACTION_SOURCE_LABELS,
  TRANSACTION_TYPES,
  TRANSACTION_TYPE_LABELS,
  hasActiveFilters,
  type TransactionFilters,
  type TransactionSource,
  type TransactionType,
} from "../domain/types"
import { TRANSACTION_COPY } from "./transaction-copy"

type TransactionFilterBarProps = {
  value: TransactionFilters
  categories: CatalogOption[]
  onChange: (value: TransactionFilters) => void
  onSubmit: () => void
  onClear: () => void
}

const ALL = "all"

function TransactionFilterBar({
  value,
  categories,
  onChange,
  onSubmit,
  onClear,
}: TransactionFilterBarProps) {
  const active = hasActiveFilters(value)

  return (
    <FilterBar>
      <form
        role="search"
        className="flex flex-1 flex-wrap items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault()
          onSubmit()
        }}
      >
        <Input
          type="search"
          className="min-w-44 max-w-sm flex-1"
          aria-label={TRANSACTION_COPY.searchLabel}
          placeholder={TRANSACTION_COPY.searchPlaceholder}
          value={value.q ?? ""}
          onChange={(event) =>
            onChange({ ...value, q: event.target.value || undefined })
          }
        />

        <div className="flex items-center gap-1.5">
          <Input
            type="date"
            className="w-36"
            aria-label="Desde"
            value={value.from ?? ""}
            onChange={(event) =>
              onChange({ ...value, from: event.target.value || undefined })
            }
          />
          <span aria-hidden="true" className="text-muted-foreground">
            –
          </span>
          <Input
            type="date"
            className="w-36"
            aria-label="Hasta"
            value={value.to ?? ""}
            onChange={(event) =>
              onChange({ ...value, to: event.target.value || undefined })
            }
          />
        </div>

        <Select
          value={value.categoryId ?? ALL}
          onValueChange={(next) =>
            onChange({
              ...value,
              categoryId: next === ALL ? undefined : next,
            })
          }
        >
          <SelectTrigger className="w-40" aria-label="Categoría">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Todas las categorías</SelectItem>
            {categories.map((category) => (
              <SelectItem key={category.id} value={category.id}>
                {category.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Select
          value={value.source ?? ALL}
          onValueChange={(next) =>
            onChange({
              ...value,
              source: next === ALL ? undefined : (next as TransactionSource),
            })
          }
        >
          <SelectTrigger className="w-36" aria-label="Fuente">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Todas las fuentes</SelectItem>
            {TRANSACTION_SOURCES.map((source) => (
              <SelectItem key={source} value={source}>
                {TRANSACTION_SOURCE_LABELS[source]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Select
          value={value.type ?? ALL}
          onValueChange={(next) =>
            onChange({
              ...value,
              type: next === ALL ? undefined : (next as TransactionType),
            })
          }
        >
          <SelectTrigger className="w-36" aria-label="Tipo">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Todos los tipos</SelectItem>
            {TRANSACTION_TYPES.map((type) => (
              <SelectItem key={type} value={type}>
                {TRANSACTION_TYPE_LABELS[type]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Button type="submit" variant="outline">
          <Search aria-hidden="true" />
          {TRANSACTION_COPY.filterAction}
        </Button>

        {active ? (
          <Button type="button" variant="ghost" onClick={onClear}>
            {TRANSACTION_COPY.clearFilters}
          </Button>
        ) : null}
      </form>
    </FilterBar>
  )
}

export { TransactionFilterBar }
