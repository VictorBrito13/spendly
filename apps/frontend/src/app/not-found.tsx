import Link from "next/link"
import { SearchX } from "lucide-react"

import { ErrorPageTemplate } from "@/components/templates"
import { Button } from "@/components/ui/button"

export default function NotFoundPage() {
  return (
    <ErrorPageTemplate
      title="No encontramos esta página"
      description="La página que buscas no existe o se movió."
      icon={<SearchX aria-hidden="true" />}
      action={
        <Button asChild>
          <Link href="/">Ir al panel</Link>
        </Button>
      }
    />
  )
}
