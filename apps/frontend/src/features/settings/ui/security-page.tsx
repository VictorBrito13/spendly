"use client"

import { Card } from "@/components/ui/card"
import { SettingsTemplate } from "@/components/templates"
import { PasswordForm } from "@/features/auth/ui/password-form"

function SecurityPage() {
  return (
    <SettingsTemplate
      title="Seguridad"
      description="Cambia tu contraseña."
      breadcrumb={[
        { label: "Ajustes", href: "/settings" },
        { label: "Seguridad" },
      ]}
    >
      <Card className="max-w-lg p-5">
        <PasswordForm />
      </Card>
    </SettingsTemplate>
  )
}

export { SecurityPage }
