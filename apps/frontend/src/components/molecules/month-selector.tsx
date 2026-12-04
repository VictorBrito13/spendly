"use client"

import * as React from "react"
import { cn } from "cn"
import { ChevronLeft, ChevronRight } from "lucide-react"

import { Button } from "@/components/ui/button"
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover"

const MONTHS = [
  "ene",
  "feb",
  "mar",
  "abr",
  "may",
  "jun",
  "jul",
  "ago",
  "sep",
  "oct",
  "nov",
  "dic",
]

function formatMonth(date: Date) {
  const label = date.toLocaleDateString("es-MX", {
    month: "short",
    year: "numeric",
  })
  return label.charAt(0).toUpperCase() + label.slice(1)
}

type MonthSelectorProps = {
  value?: Date
  onChange?: (date: Date) => void
  className?: string
}

function MonthSelector({ value, onChange, className }: MonthSelectorProps) {
  const current = value ?? new Date()
  const [open, setOpen] = React.useState(false)
  const [viewYear, setViewYear] = React.useState(current.getFullYear())

  const shift = (delta: number) => {
    const next = new Date(current.getFullYear(), current.getMonth() + delta, 1)
    onChange?.(next)
  }

  const select = (month: number) => {
    onChange?.(new Date(viewYear, month, 1))
    setOpen(false)
  }

  return (
    <div
      data-slot="month-selector"
      className={cn("inline-flex items-center gap-0.5", className)}
    >
      <Button
        type="button"
        variant="ghost"
        size="icon-lg"
        aria-label="Mes anterior"
        onClick={() => shift(-1)}
      >
        <ChevronLeft />
      </Button>

      <Popover
        open={open}
        onOpenChange={(next) => {
          setOpen(next)
          if (next) setViewYear(current.getFullYear())
        }}
      >
        <PopoverTrigger asChild>
          <Button
            type="button"
            variant="outline"
            size="lg"
            className="min-w-24 justify-center font-medium"
          >
            {formatMonth(current)}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-64" align="center">
          <div className="mb-1 flex items-center justify-between">
            <Button
              type="button"
              variant="ghost"
              size="icon"
              aria-label="Año anterior"
              onClick={() => setViewYear((year) => year - 1)}
            >
              <ChevronLeft />
            </Button>
            <span className="text-sm font-medium tabular-nums">{viewYear}</span>
            <Button
              type="button"
              variant="ghost"
              size="icon"
              aria-label="Año siguiente"
              onClick={() => setViewYear((year) => year + 1)}
            >
              <ChevronRight />
            </Button>
          </div>
          <div className="grid grid-cols-3 gap-1">
            {MONTHS.map((month, index) => {
              const selected =
                index === current.getMonth() &&
                viewYear === current.getFullYear()
              return (
                <Button
                  key={month}
                  type="button"
                  variant={selected ? "default" : "ghost"}
                  size="sm"
                  className="justify-center capitalize"
                  onClick={() => select(index)}
                >
                  {month}
                </Button>
              )
            })}
          </div>
        </PopoverContent>
      </Popover>

      <Button
        type="button"
        variant="ghost"
        size="icon-lg"
        aria-label="Mes siguiente"
        onClick={() => shift(1)}
      >
        <ChevronRight />
      </Button>
    </div>
  )
}

export { MonthSelector }
