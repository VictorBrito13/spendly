import type { Metadata } from "next"

import { InvestmentsPage } from "@/features/investments/ui/investments-page"

export const metadata: Metadata = {
  title: "Inversiones",
}

export default function InvestmentsRoutePage() {
  return <InvestmentsPage />
}
