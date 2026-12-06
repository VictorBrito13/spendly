import * as React from "react"

import { Logo } from "@/components/atoms"
import { ThemeToggle } from "@/components/molecules"

type AuthTemplateProps = {
  children: React.ReactNode
}

function AuthTemplate({ children }: AuthTemplateProps) {
  return (
    <main className="relative flex min-h-dvh flex-col items-center gap-6 bg-background px-4 py-10 text-foreground lg:justify-center lg:py-12">
      <div className="absolute top-4 right-4">
        <ThemeToggle />
      </div>
      <Logo size={30} />
      <div className="w-full max-w-[420px]">{children}</div>
    </main>
  )
}

export { AuthTemplate }
