import * as React from "react"

import { AuthTemplate } from "@/features/auth/ui/auth-template"

export default function AuthLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return <AuthTemplate>{children}</AuthTemplate>
}
