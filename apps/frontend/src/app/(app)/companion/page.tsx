import type { Metadata } from "next"

export const instant = false

import { CompanionPage } from "@/features/companion/ui/companion-page"

export const metadata: Metadata = {
  title: "Asistente",
}

export default function CompanionRoutePage() {
  return <CompanionPage />
}
