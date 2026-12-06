"use client"

import { TriangleAlert } from "lucide-react"

import { useOnlineStatus } from "@/hooks/use-online-status"

function OfflineBanner() {
  const online = useOnlineStatus()
  if (online) return null

  return (
    <div
      role="status"
      className="sticky top-0 z-(--z-sticky) flex items-center justify-center gap-2 border-b border-warning/30 bg-warning-subtle px-4 py-2 text-sm text-warning-text"
    >
      <TriangleAlert aria-hidden="true" className="size-4" />
      Sin conexión. Los cambios se enviarán al reconectar.
    </div>
  )
}

export { OfflineBanner }
