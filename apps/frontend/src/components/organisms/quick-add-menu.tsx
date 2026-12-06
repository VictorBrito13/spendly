"use client"

import * as React from "react"
import { Plus, Receipt, TrendingUp, Wallet } from "lucide-react"

import { Button } from "@/components/ui/button"
import {
  Drawer,
  DrawerContent,
  DrawerDescription,
  DrawerHeader,
  DrawerTitle,
} from "@/components/ui/drawer"

const ACTIONS = [
  { label: "Gasto", icon: Receipt },
  { label: "Ingreso", icon: Wallet },
  { label: "Inversión", icon: TrendingUp },
]

function QuickAddMenu() {
  const [open, setOpen] = React.useState(false)

  return (
    <>
      <button
        type="button"
        aria-label="Registrar movimiento"
        onClick={() => setOpen(true)}
        className="fixed right-4 bottom-[calc(var(--spacing-tabbar)+1.5rem)] z-(--z-fab) flex size-14 items-center justify-center rounded-full border border-border bg-fab text-fab-foreground shadow-pop transition-transform active:scale-95 lg:right-6 lg:bottom-6"
      >
        <Plus aria-hidden="true" className="size-6" />
      </button>

      <Drawer open={open} onOpenChange={setOpen}>
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Registrar</DrawerTitle>
            <DrawerDescription>
              Elige qué quieres registrar
            </DrawerDescription>
          </DrawerHeader>
          <div className="grid gap-2 px-4 pb-6">
            {ACTIONS.map((action) => {
              const Icon = action.icon
              return (
                <Button
                  key={action.label}
                  type="button"
                  variant="outline"
                  disabled
                  className="h-tap justify-start gap-3"
                  title="Disponible próximamente"
                >
                  <Icon aria-hidden="true" className="size-4" />
                  {action.label}
                  <span className="ml-auto text-xs font-normal text-muted-foreground">
                    Próximamente
                  </span>
                </Button>
              )
            })}
          </div>
        </DrawerContent>
      </Drawer>
    </>
  )
}

export { QuickAddMenu }
