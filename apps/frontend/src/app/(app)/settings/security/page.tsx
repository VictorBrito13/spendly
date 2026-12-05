import type { Metadata } from "next"

import { SecurityPage } from "@/features/settings/ui/security-page"

export const metadata: Metadata = {
  title: "Seguridad",
}

export default function SecurityRoutePage() {
  return <SecurityPage />
}
