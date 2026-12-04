"use client"

import * as React from "react"
import { cn } from "cn"
import { Monitor, Moon, Sun } from "lucide-react"
import { useTheme } from "next-themes"

import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"

type ThemeToggleProps = {
  className?: string
}

const emptySubscribe = () => () => {}

function ThemeToggle({ className }: ThemeToggleProps) {
  const { theme, setTheme } = useTheme()
  const mounted = React.useSyncExternalStore(
    emptySubscribe,
    () => true,
    () => false
  )

  if (!mounted) {
    return (
      <div
        aria-hidden="true"
        className={cn("h-8 w-32 rounded-lg bg-secondary", className)}
      />
    )
  }

  return (
    <ToggleGroup
      type="single"
      value={theme ?? "system"}
      onValueChange={(value) => {
        if (value) setTheme(value)
      }}
      variant="outline"
      size="sm"
      aria-label="Tema"
      className={cn("bg-card", className)}
    >
      <ToggleGroupItem value="light" aria-label="Claro">
        <Sun aria-hidden="true" />
        <span className="hidden sm:inline">Claro</span>
      </ToggleGroupItem>
      <ToggleGroupItem value="dark" aria-label="Oscuro">
        <Moon aria-hidden="true" />
        <span className="hidden sm:inline">Oscuro</span>
      </ToggleGroupItem>
      <ToggleGroupItem value="system" aria-label="Sistema">
        <Monitor aria-hidden="true" />
        <span className="hidden sm:inline">Sistema</span>
      </ToggleGroupItem>
    </ToggleGroup>
  )
}

export { ThemeToggle }
