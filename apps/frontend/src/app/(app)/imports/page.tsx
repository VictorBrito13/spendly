import type { Metadata } from "next"

import { ImportsPage } from "@/features/imports/ui/imports-page"

export const metadata: Metadata = {
  title: "Importar",
}

export default function ImportsRoutePage() {
  return <ImportsPage />
}
