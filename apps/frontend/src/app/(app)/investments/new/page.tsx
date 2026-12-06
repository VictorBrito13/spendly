import type { Metadata } from "next"

import { NewInvestmentPage } from "@/features/investments/ui/new-investment-page"

export const metadata: Metadata = {
  title: "Nueva operación",
}

export default function NewInvestmentRoutePage() {
  return <NewInvestmentPage />
}
