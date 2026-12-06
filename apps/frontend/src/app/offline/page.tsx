import type { Metadata } from "next"
import { CloudOff } from "lucide-react"

import { ErrorPageTemplate } from "@/components/templates"

import { OfflineRetryButton } from "./retry-button"

export const metadata: Metadata = {
  title: "Sin conexión",
}

export default function OfflinePage() {
  return (
    <ErrorPageTemplate
      title="Sin conexión"
      description="No pudimos cargar esta página. Revisa tu conexión e inténtalo de nuevo."
      icon={<CloudOff aria-hidden="true" />}
      showLogo
      action={<OfflineRetryButton />}
    />
  )
}
