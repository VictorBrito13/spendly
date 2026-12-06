import type { Metadata } from "next"

import { AdminUsersPage } from "@/features/admin/ui/admin-users-page"

export const metadata: Metadata = {
  title: "Usuarios",
}

export default function AdminUsersRoutePage() {
  return <AdminUsersPage />
}
