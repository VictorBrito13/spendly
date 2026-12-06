"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { LogOut, ShieldCheck } from "lucide-react"

import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import {
  Field,
  FieldDescription,
  FieldLabel,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Separator } from "@/components/ui/separator"
import { SettingsTemplate } from "@/components/templates"
import { useAuth } from "@/features/auth/auth-provider"

function initialsFromEmail(email: string) {
  return email.split("@")[0]?.slice(0, 2).toUpperCase() || "SP"
}

function SettingsPage() {
  const router = useRouter()
  const { user, logout } = useAuth()
  const [signingOut, setSigningOut] = React.useState(false)

  const email = user?.email ?? ""

  const handleSignOut = async () => {
    setSigningOut(true)
    try {
      await logout()
    } finally {
      router.replace("/login")
    }
  }

  return (
    <SettingsTemplate
      title="Ajustes"
      description="Tu cuenta y preferencias."
    >
      <Card className="gap-4 p-5">
        <div className="flex items-center gap-3">
          <Avatar size="lg">
            <AvatarFallback className="bg-accent text-accent-foreground">
              {initialsFromEmail(email)}
            </AvatarFallback>
          </Avatar>
          <div className="flex min-w-0 flex-col gap-0.5">
            <h2 className="text-base font-medium text-foreground">Perfil</h2>
            <p className="break-all text-sm text-muted-foreground">{email}</p>
          </div>
        </div>
        <Separator />
        <Field>
          <FieldLabel htmlFor="settings-email">Correo electrónico</FieldLabel>
          <Input
            id="settings-email"
            type="email"
            value={email}
            readOnly
            autoComplete="email"
          />
          <FieldDescription>
            El correo de tu cuenta no se puede cambiar por ahora.
          </FieldDescription>
        </Field>
      </Card>

      <Card className="gap-0 p-5">
        <h2 className="pb-3 text-base font-medium text-foreground">
          Preferencias
        </h2>
        <div className="flex flex-col gap-4 border-t border-border pt-4">
          <Field>
            <FieldLabel htmlFor="settings-currency">Moneda base</FieldLabel>
            <Input id="settings-currency" value="MXN" readOnly />
            <FieldDescription>
              Todos los totales se muestran en pesos mexicanos.
            </FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="settings-month-start">
              Inicio del mes
            </FieldLabel>
            <Input id="settings-month-start" value="1" readOnly />
            <FieldDescription>
              Define cuándo cierra tu mes financiero. Disponible próximamente.
            </FieldDescription>
          </Field>
        </div>
      </Card>

      <Card className="p-5">
        <div className="flex items-center justify-between gap-4">
          <div className="flex min-w-0 items-center gap-3">
            <div className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-accent text-accent-foreground">
              <ShieldCheck aria-hidden="true" className="size-5" />
            </div>
            <div className="flex min-w-0 flex-col gap-0.5">
              <h2 className="text-base font-medium text-foreground">
                Seguridad
              </h2>
              <p className="text-sm text-muted-foreground">
                Cambia tu contraseña y cierra las demás sesiones.
              </p>
            </div>
          </div>
          <Button asChild variant="outline">
            <Link href="/settings/security">Abrir</Link>
          </Button>
        </div>
      </Card>

      <div>
        <Button
          type="button"
          variant="destructive"
          onClick={() => void handleSignOut()}
          disabled={signingOut}
        >
          <LogOut aria-hidden="true" />
          Cerrar sesión
        </Button>
      </div>
    </SettingsTemplate>
  )
}

export { SettingsPage }
