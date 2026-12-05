"use client"

import * as React from "react"
import Link from "next/link"
import { Layers, Users } from "lucide-react"

import { ErrorState } from "@/components/molecules"
import { AdminTemplate } from "@/components/templates"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"

import { describeAdminError } from "./admin-errors"
import { useAdminUsers } from "./use-admin-users"

type ShortcutCardProps = {
  icon: React.ReactNode
  title: string
  description: string
  count: React.ReactNode
  href: string
  actionLabel: string
}

function ShortcutCard({
  icon,
  title,
  description,
  count,
  href,
  actionLabel,
}: ShortcutCardProps) {
  return (
    <Card className="gap-4 p-5">
      <div className="flex items-start justify-between gap-4">
        <div className="flex size-10 items-center justify-center rounded-xl bg-accent text-accent-foreground">
          {icon}
        </div>
        <div className="text-right">
          <div className="text-kpi font-semibold tabular-nums text-foreground">
            {count}
          </div>
          <span className="text-xs text-muted-foreground">registros</span>
        </div>
      </div>
      <div className="flex flex-1 flex-col gap-1">
        <h2 className="text-base font-medium text-foreground">{title}</h2>
        <p className="text-sm text-muted-foreground">{description}</p>
      </div>
      <div>
        <Button asChild variant="outline">
          <Link href={href}>{actionLabel}</Link>
        </Button>
      </div>
    </Card>
  )
}

function AdminLandingPage() {
  const { status, users, error, reload } = useAdminUsers()

  const usersCount =
    status === "loading" ? (
      <Skeleton className="ml-auto h-8 w-12" />
    ) : status === "success" ? (
      users.length
    ) : (
      "—"
    )

  return (
    <AdminTemplate
      title="Administración"
      description="Gestiona las cuentas y los catálogos globales de Spendly."
    >
      <section className="grid gap-3 sm:grid-cols-2 lg:gap-4">
        <ShortcutCard
          icon={<Users aria-hidden="true" className="size-5" />}
          title="Usuarios"
          description="Consulta cuentas, cambia roles y controla el acceso."
          count={usersCount}
          href="/admin/users"
          actionLabel="Ver usuarios"
        />
        <ShortcutCard
          icon={<Layers aria-hidden="true" className="size-5" />}
          title="Catálogos"
          description="Categorías, custodios y activos compartidos por toda la app."
          count="—"
          href="/admin/catalogs"
          actionLabel="Ver catálogos"
        />
      </section>

      {status === "error" ? (
        <ErrorState
          title="No pudimos cargar el conteo de usuarios"
          description={describeAdminError(error)}
          onRetry={reload}
        />
      ) : null}
    </AdminTemplate>
  )
}

export { AdminLandingPage }
