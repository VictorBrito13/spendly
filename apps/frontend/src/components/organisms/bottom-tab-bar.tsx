"use client"

import * as React from "react"
import Link from "next/link"
import { usePathname, useRouter } from "next/navigation"
import { LogOut } from "lucide-react"
import { cn } from "cn"

import { Button } from "@/components/ui/button"
import {
  Drawer,
  DrawerContent,
  DrawerDescription,
  DrawerHeader,
  DrawerTitle,
} from "@/components/ui/drawer"
import { useAuth } from "@/features/auth/auth-provider"

import {
  ADMIN_GROUP,
  MOBILE_MORE,
  MOBILE_TABS,
  NAV_GROUPS,
  SETTINGS_ITEM,
  isActivePath,
} from "./nav-items"

function BottomTabBar() {
  const pathname = usePathname()
  const router = useRouter()
  const { user, logout } = useAuth()
  const [moreOpen, setMoreOpen] = React.useState(false)
  const MoreIcon = MOBILE_MORE.icon
  const isAdmin = user?.role === "super_admin"

  const signOut = async () => {
    setMoreOpen(false)
    await logout()
    router.replace("/login")
  }

  return (
    <>
      <nav
        aria-label="Navegación principal"
        className="fixed inset-x-0 bottom-0 z-(--z-tabbar) flex h-tabbar items-stretch border-t border-border bg-card pb-[env(safe-area-inset-bottom)] lg:hidden"
      >
        {MOBILE_TABS.map((tab) => {
          const Icon = tab.icon
          const active = isActivePath(pathname, tab.href)
          return (
            <Link
              key={tab.href}
              href={tab.href}
              aria-current={active ? "page" : undefined}
              className={cn(
                "flex flex-1 flex-col items-center justify-center gap-0.5 text-[11.5px]",
                active ? "font-semibold text-primary" : "font-medium text-muted-foreground"
              )}
            >
              <Icon aria-hidden="true" className="size-5" />
              {tab.label}
            </Link>
          )
        })}

        <button
          type="button"
          onClick={() => setMoreOpen(true)}
          className="flex flex-1 flex-col items-center justify-center gap-0.5 text-[11.5px] font-medium text-muted-foreground"
        >
          <MoreIcon aria-hidden="true" className="size-5" />
          {MOBILE_MORE.label}
        </button>
      </nav>

      <Drawer open={moreOpen} onOpenChange={setMoreOpen}>
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Más</DrawerTitle>
            <DrawerDescription>
              Todas las secciones de Spendly
            </DrawerDescription>
          </DrawerHeader>
          <div className="flex max-h-[60vh] flex-col gap-4 overflow-y-auto px-4 pb-6">
            {NAV_GROUPS.map((group) => (
              <div key={group.label} className="flex flex-col gap-0.5">
                <span className="px-2 py-1 text-xs font-medium text-muted-foreground">
                  {group.label}
                </span>
                {group.items.map((item) => {
                  const Icon = item.icon
                  if (item.disabled) {
                    return (
                      <span
                        key={item.href}
                        aria-disabled="true"
                        title="Próximamente"
                        className="flex h-tap cursor-not-allowed items-center gap-3 rounded-lg px-2 text-sm text-muted-foreground/40"
                      >
                        <Icon aria-hidden="true" className="size-4" />
                        {item.label}
                      </span>
                    )
                  }
                  return (
                    <Link
                      key={item.href}
                      href={item.href}
                      onClick={() => setMoreOpen(false)}
                      className="flex h-tap items-center gap-3 rounded-lg px-2 text-sm text-foreground"
                    >
                      <Icon aria-hidden="true" className="size-4" />
                      {item.label}
                    </Link>
                  )
                })}
              </div>
            ))}

            {isAdmin ? (
              <div className="flex flex-col gap-0.5">
                <span className="px-2 py-1 text-xs font-medium text-muted-foreground">
                  {ADMIN_GROUP.label}
                </span>
                {ADMIN_GROUP.items.map((item) => {
                  const Icon = item.icon
                  return (
                    <Link
                      key={item.href}
                      href={item.href}
                      onClick={() => setMoreOpen(false)}
                      className="flex h-tap items-center gap-3 rounded-lg px-2 text-sm text-foreground"
                    >
                      <Icon aria-hidden="true" className="size-4" />
                      {item.label}
                    </Link>
                  )
                })}
              </div>
            ) : null}

            <div className="flex flex-col gap-0.5 border-t border-border pt-2">
              <Link
                href={SETTINGS_ITEM.href}
                onClick={() => setMoreOpen(false)}
                className="flex h-tap items-center gap-3 rounded-lg px-2 text-sm text-foreground"
              >
                <SETTINGS_ITEM.icon aria-hidden="true" className="size-4" />
                {SETTINGS_ITEM.label}
              </Link>
              <Button
                type="button"
                variant="ghost"
                className="h-tap justify-start gap-3 px-2 text-destructive-text hover:bg-destructive-subtle"
                onClick={() => void signOut()}
              >
                <LogOut aria-hidden="true" className="size-4" />
                Cerrar sesión
              </Button>
            </div>
          </div>
        </DrawerContent>
      </Drawer>
    </>
  )
}

export { BottomTabBar }
