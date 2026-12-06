"use client"

import Link from "next/link"
import { usePathname } from "next/navigation"
import { cn } from "cn"

import { Logo } from "@/components/atoms"
import { useAuth } from "@/features/auth/auth-provider"

import {
  ADMIN_GROUP,
  NAV_GROUPS,
  SETTINGS_ITEM,
  isActivePath,
  type NavItem,
} from "./nav-items"

function SidebarLink({ item, active }: { item: NavItem; active: boolean }) {
  const Icon = item.icon
  const className = cn(
    "flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-sm transition-colors",
    item.disabled
      ? "cursor-not-allowed text-sidebar-foreground/40"
      : active
        ? "bg-sidebar-accent font-medium text-sidebar-accent-foreground"
        : "text-sidebar-foreground hover:bg-sidebar-accent/60"
  )
  const content = (
    <>
      <Icon aria-hidden="true" className="size-4 shrink-0" />
      <span className="truncate">{item.label}</span>
    </>
  )

  if (item.disabled) {
    return (
      <span
        aria-disabled="true"
        title="Próximamente"
        className={className}
      >
        {content}
      </span>
    )
  }

  return (
    <Link
      href={item.href}
      aria-current={active ? "page" : undefined}
      className={className}
    >
      {content}
    </Link>
  )
}

function AppSidebar() {
  const pathname = usePathname()
  const { user } = useAuth()
  const isAdmin = user?.role === "super_admin"

  return (
    <aside
      data-slot="app-sidebar"
      className="hidden w-[var(--sidebar-width)] shrink-0 flex-col gap-4 border-r border-sidebar-border bg-sidebar p-3 lg:flex"
    >
      <div className="px-2 py-2">
        <Logo size={26} />
      </div>

      <nav className="flex flex-1 flex-col gap-4 overflow-y-auto py-1">
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="flex flex-col gap-0.5">
            <span className="px-2.5 py-1 text-xs font-medium text-muted-foreground">
              {group.label}
            </span>
            {group.items.map((item) => (
              <SidebarLink
                key={item.href}
                item={item}
                active={!item.disabled && isActivePath(pathname, item.href)}
              />
            ))}
          </div>
        ))}

        {isAdmin ? (
          <div className="flex flex-col gap-0.5">
            <span className="px-2.5 py-1 text-xs font-medium text-muted-foreground">
              {ADMIN_GROUP.label}
            </span>
            {ADMIN_GROUP.items.map((item) => (
              <SidebarLink
                key={item.href}
                item={item}
                active={!item.disabled && isActivePath(pathname, item.href)}
              />
            ))}
          </div>
        ) : null}
      </nav>

      <div className="border-t border-sidebar-border pt-2">
        <SidebarLink
          item={SETTINGS_ITEM}
          active={isActivePath(pathname, SETTINGS_ITEM.href)}
        />
      </div>
    </aside>
  )
}

export { AppSidebar }
