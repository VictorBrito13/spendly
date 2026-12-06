"use client"

import * as React from "react"
import { useRouter } from "next/navigation"

import { Logo } from "@/components/atoms"
import { MonthSelector, UserMenu } from "@/components/molecules"
import { useAuth } from "@/features/auth/auth-provider"

import {
  ADMIN_GROUP,
  NAV_GROUPS,
  SETTINGS_ITEM,
  isActivePath,
} from "./nav-items"

function sectionLabel(pathname: string) {
  const items = [
    ...NAV_GROUPS.flatMap((group) => group.items),
    ...ADMIN_GROUP.items,
    SETTINGS_ITEM,
  ]
  return items.find((item) => isActivePath(pathname, item.href))?.label
}

function TopBar({ pathname }: { pathname: string }) {
  const router = useRouter()
  const { user, logout } = useAuth()
  const [month, setMonth] = React.useState(() => new Date())

  const label = sectionLabel(pathname) ?? "Panel"
  const email = user?.email ?? ""
  const initials = email
    ? email.split("@")[0].slice(0, 2).toUpperCase()
    : "SP"

  const signOut = async () => {
    await logout()
    router.replace("/login")
  }

  const userMenu = (
    <UserMenu
      name={email || "Usuario"}
      email={email}
      initials={initials}
      onProfile={() => router.push("/settings")}
      onSecurity={() => router.push("/settings/security")}
      onSignOut={() => void signOut()}
    />
  )

  return (
    <>
      <header className="flex h-header shrink-0 items-center justify-between border-b border-border bg-card px-4 lg:hidden">
        <Logo size={22} />
        <div className="flex items-center gap-2">
          <MonthSelector value={month} onChange={setMonth} />
          {userMenu}
        </div>
      </header>

      <header className="hidden h-header shrink-0 items-center justify-between border-b border-border bg-card px-6 lg:flex">
        <div className="flex items-center gap-2">
          <span className="text-sm text-muted-foreground">{label}</span>
        </div>
        <div className="flex items-center gap-2">
          <MonthSelector value={month} onChange={setMonth} />
          {userMenu}
        </div>
      </header>
    </>
  )
}

export { TopBar }
