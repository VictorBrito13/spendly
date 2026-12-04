import type { Metadata } from "next"
import { ChartColumn, TrendingUp, Wallet } from "lucide-react"

import { EmptyState, PageHeader, StatCard } from "@/components/molecules"
import { Button } from "@/components/ui/button"

export const metadata: Metadata = {
  title: "Panel",
}

export default function PanelPage() {
  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <PageHeader title="Panel" description="Diciembre 2026" />

      <section
        aria-label="Indicadores del mes"
        className="grid grid-cols-2 gap-3 lg:grid-cols-6 lg:gap-4"
      >
        <StatCard hero label="Ahorro del mes" value="—" />
        <StatCard label="Ingresos" value="—" />
        <StatCard label="Gastos" value="—" />
        <StatCard label="Tasa de ahorro" value="—" />
        <StatCard label="Saldo líquido" value="—" />
      </section>

      <section className="grid gap-4 lg:grid-cols-12 lg:gap-6">
        <EmptyState
          className="lg:col-span-8"
          icon={<ChartColumn aria-hidden="true" className="size-5" />}
          title="Ingresos vs gastos"
          description="Cuando registres movimientos verás aquí tu flujo de los últimos 6 meses."
        />
        <EmptyState
          className="lg:col-span-4"
          icon={<TrendingUp aria-hidden="true" className="size-5" />}
          title="Portafolio"
          description="Aún no tienes inversiones registradas."
        />
        <EmptyState
          className="lg:col-span-6"
          icon={<Wallet aria-hidden="true" className="size-5" />}
          title="Sin movimientos en este mes"
          description="Registra tu primer movimiento para empezar a ver tus números."
          action={
            <Button
              type="button"
              size="sm"
              disabled
              title="Disponible próximamente"
            >
              Registrar movimiento
            </Button>
          }
        />
        <EmptyState
          className="lg:col-span-6"
          icon={<ChartColumn aria-hidden="true" className="size-5" />}
          title="Patrimonio neto"
          description="Tu patrimonio aparecerá cuando haya datos."
        />
      </section>
    </div>
  )
}
