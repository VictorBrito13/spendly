"use client"

import * as React from "react"
import { useRouter } from "next/navigation"

import { SplashGate } from "@/components/organisms"
import { useAuth } from "@/features/auth/auth-provider"

function AdminGuard({ children }: { children: React.ReactNode }) {
  const { status, user } = useAuth()
  const router = useRouter()
  const isAdmin = user?.role === "super_admin"

  React.useEffect(() => {
    if (status === "authenticated" && !isAdmin) {
      router.replace("/403")
    }
  }, [status, isAdmin, router])

  if (status === "authenticated" && isAdmin) {
    return <>{children}</>
  }

  return <SplashGate />
}

export { AdminGuard }
