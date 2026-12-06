"use client"

import * as React from "react"
import { usePathname } from "next/navigation"

import { AppSidebar } from "./app-sidebar"
import { BottomTabBar } from "./bottom-tab-bar"
import { OfflineBanner } from "./offline-banner"
import { QuickAddMenu } from "./quick-add-menu"
import { TopBar } from "./top-bar"

function AppShellTemplate({ children }: { children: React.ReactNode }) {
  const pathname = usePathname()

  return (
    <div className="flex min-h-dvh bg-background text-foreground">
      <AppSidebar />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar pathname={pathname} />
        <OfflineBanner />
        <main className="flex-1 p-page pb-[calc(var(--spacing-tabbar)+1.5rem)] lg:p-6 lg:pb-6">
          <div className="mx-auto w-full max-w-[var(--page-max)]">{children}</div>
        </main>
      </div>
      <BottomTabBar />
      <QuickAddMenu />
    </div>
  )
}

export { AppShellTemplate }
