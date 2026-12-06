"use client"

import * as React from "react"
import { usePathname, useRouter } from "next/navigation"

import {
  AppShellTemplate,
  SessionExpiredDialog,
  SplashGate,
} from "@/components/organisms"
import { useAuth } from "@/features/auth/auth-provider"

export default function AppLayout({
  children,
}: {
  children: React.ReactNode
}) {
  const { status, sessionExpired, logout } = useAuth()
  const router = useRouter()
  const pathname = usePathname()

  const loginPath =
    pathname && pathname !== "/"
      ? `/login?next=${encodeURIComponent(pathname)}`
      : "/login"

  React.useEffect(() => {
    if (status === "unauthenticated" && !sessionExpired) {
      router.replace(loginPath)
    }
  }, [status, sessionExpired, loginPath, router])

  if (status === "loading") {
    return <SplashGate />
  }

  if (status === "unauthenticated" && !sessionExpired) {
    return <SplashGate />
  }

  const handleExpired = async () => {
    await logout()
    router.replace(loginPath)
  }

  return (
    <>
      <AppShellTemplate>{children}</AppShellTemplate>
      <SessionExpiredDialog
        open={sessionExpired}
        onConfirm={() => void handleExpired()}
      />
    </>
  )
}
