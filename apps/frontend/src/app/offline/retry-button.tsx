"use client"

import { RotateCw } from "lucide-react"

import { Button } from "@/components/ui/button"

function OfflineRetryButton() {
  return (
    <Button type="button" onClick={() => window.location.reload()}>
      <RotateCw aria-hidden="true" />
      Reintentar
    </Button>
  )
}

export { OfflineRetryButton }
