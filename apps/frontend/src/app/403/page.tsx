import type { Metadata } from "next"
import Link from "next/link"
import { ShieldX } from "lucide-react"

import { ErrorPageTemplate } from "@/components/templates"
import { Button } from "@/components/ui/button"

export const metadata: Metadata = {
  title: "Acceso denegado",
}

export default function ForbiddenPage() {
  return (
    <ErrorPageTemplate
      title="Acceso denegado"
      description="No tienes permiso para ver esta sección."
      icon={<ShieldX aria-hidden="true" />}
      action={
        <Button asChild>
          <Link href="/">Ir al panel</Link>
        </Button>
      }
    />
  )
}
