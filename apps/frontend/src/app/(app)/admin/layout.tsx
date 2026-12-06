"use client"

import * as React from "react"

import { AdminGuard } from "@/features/admin/ui/admin-guard"

export default function AdminLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return <AdminGuard>{children}</AdminGuard>
}
