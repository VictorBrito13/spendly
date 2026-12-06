import * as React from "react"
import type { Metadata } from "next"

import { Spinner } from "@/components/ui/spinner"
import { LoginForm } from "@/features/auth/ui/login-form"

export const metadata: Metadata = {
  title: "Iniciar sesión",
}

export default function LoginPage() {
  return (
    <React.Suspense
      fallback={
        <div className="flex min-h-80 items-center justify-center">
          <Spinner className="size-6" />
        </div>
      }
    >
      <LoginForm />
    </React.Suspense>
  )
}
