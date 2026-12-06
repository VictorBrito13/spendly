import type { Metadata } from "next"

import { SettingsPage } from "@/features/settings/ui/settings-page"

export const metadata: Metadata = {
  title: "Ajustes",
}

export default function SettingsRoutePage() {
  return <SettingsPage />
}
