import type { Metadata } from "next"

export const instant = false

import { GoalsPage } from "@/features/goals/ui/goals-page"

export const metadata: Metadata = {
  title: "Metas",
}

export default function GoalsRoutePage() {
  return <GoalsPage />
}
