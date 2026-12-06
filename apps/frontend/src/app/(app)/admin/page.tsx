import type { Metadata } from "next"

import { AdminLandingPage } from "@/features/admin/ui/admin-landing-page"

export const metadata: Metadata = {
  title: "Administración",
}

export default function AdminPage() {
  return <AdminLandingPage />
}
