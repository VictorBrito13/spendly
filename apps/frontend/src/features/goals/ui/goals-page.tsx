"use client"

import * as React from "react"
import { Target, Wallet } from "lucide-react"
import { toast } from "sonner"

import {
  ConfirmDialog,
  EmptyState,
  ErrorState,
  PageHeader,
} from "@/components/molecules"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { Textarea } from "@/components/ui/textarea"
import { ApiError } from "@/lib/api-client"

import {
  addContribution,
  createGoal,
  deleteGoal,
  updateGoal,
} from "../api/client"
import type { GoalDto } from "../domain/types"
import { GoalCard } from "./goal-card"
import { useGoals } from "./use-goals"

function todayIso() {
  return new Date().toISOString().slice(0, 10)
}

function errorMessage(error: unknown) {
  if (error instanceof ApiError) {
    return error.detail ?? "No pudimos completar la operación."
  }
  return "No pudimos completar la operación."
}

function GoalsSkeleton() {
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      {Array.from({ length: 3 }).map((_, index) => (
        <div key={index} className="flex flex-col gap-3 rounded-xl border p-4">
          <Skeleton className="h-5 w-1/2" />
          <Skeleton className="h-2 w-full" />
          <Skeleton className="h-4 w-2/3" />
          <Skeleton className="h-8 w-24" />
        </div>
      ))}
    </div>
  )
}

function GoalsPage() {
  const goals = useGoals()
  const [createOpen, setCreateOpen] = React.useState(false)
  const [contributing, setContributing] = React.useState<GoalDto | null>(null)
  const [deleting, setDeleting] = React.useState<GoalDto | null>(null)

  const [name, setName] = React.useState("")
  const [targetAmount, setTargetAmount] = React.useState("")
  const [targetDate, setTargetDate] = React.useState("")
  const [note, setNote] = React.useState("")
  const [saving, setSaving] = React.useState(false)

  const [amount, setAmount] = React.useState("")
  const [date, setDate] = React.useState(todayIso())
  const [contribNote, setContribNote] = React.useState("")

  const resetCreate = () => {
    setName("")
    setTargetAmount("")
    setTargetDate("")
    setNote("")
  }

  const resetContribution = () => {
    setAmount("")
    setDate(todayIso())
    setContribNote("")
  }

  const handleCreate = async (event: React.FormEvent) => {
    event.preventDefault()
    setSaving(true)
    try {
      await createGoal({
        name,
        target_amount: targetAmount,
        target_date: targetDate || null,
        note: note || null,
      })
      toast.success("Meta creada")
      setCreateOpen(false)
      resetCreate()
      goals.reload()
    } catch (error) {
      toast.error(errorMessage(error))
    } finally {
      setSaving(false)
    }
  }

  const handleContribution = async (event: React.FormEvent) => {
    event.preventDefault()
    if (!contributing) return
    setSaving(true)
    try {
      await addContribution(contributing.id, {
        amount,
        date,
        note: contribNote || null,
      })
      toast.success("Abono registrado")
      setContributing(null)
      resetContribution()
      goals.reload()
    } catch (error) {
      toast.error(errorMessage(error))
    } finally {
      setSaving(false)
    }
  }

  const handleArchive = async (goal: GoalDto) => {
    try {
      await updateGoal(goal.id, { status: "archived" })
      toast.success("Meta archivada")
      goals.reload()
    } catch (error) {
      toast.error(errorMessage(error))
    }
  }

  const handleDelete = async () => {
    if (!deleting) return
    try {
      await deleteGoal(deleting.id)
      toast.success("Meta eliminada")
      setDeleting(null)
      goals.reload()
    } catch (error) {
      toast.error(errorMessage(error))
    }
  }

  return (
    <div data-slot="list-page-template" className="flex flex-col gap-4 lg:gap-6">
      <PageHeader
        title="Metas"
        description="Ahorra para lo que sigue y sigue tu avance."
        actions={
          <Button type="button" onClick={() => setCreateOpen(true)}>
            <Target aria-hidden="true" />
            Nueva meta
          </Button>
        }
      />

      {goals.status === "loading" ? <GoalsSkeleton /> : null}

      {goals.status === "error" ? (
        <ErrorState
          description="No pudimos cargar tus metas."
          onRetry={goals.reload}
        />
      ) : null}

      {goals.status === "success" && goals.items.length === 0 ? (
        <EmptyState
          icon={<Wallet aria-hidden="true" className="size-5" />}
          title="Aún no tienes metas"
          description="Crea una meta y registra abonos para seguir tu avance."
          action={
            <Button type="button" onClick={() => setCreateOpen(true)}>
              Nueva meta
            </Button>
          }
        />
      ) : null}

      {goals.status === "success" && goals.items.length > 0 ? (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
          {goals.items.map((goal) => (
            <GoalCard
              key={goal.id}
              goal={goal}
              onContribute={setContributing}
              onArchive={handleArchive}
              onDelete={setDeleting}
            />
          ))}
        </div>
      ) : null}

      <Dialog open={createOpen} onOpenChange={setCreateOpen}>
        <DialogContent>
          <form onSubmit={handleCreate} className="flex flex-col gap-4">
            <DialogHeader>
              <DialogTitle>Nueva meta</DialogTitle>
              <DialogDescription>
                Define cuánto quieres ahorrar y, si quieres, para cuándo.
              </DialogDescription>
            </DialogHeader>
            <label className="flex flex-col gap-1.5 text-sm">
              Nombre
              <Input
                value={name}
                onChange={(event) => setName(event.target.value)}
                placeholder="Viaje a Oaxaca"
                required
                maxLength={120}
              />
            </label>
            <label className="flex flex-col gap-1.5 text-sm">
              Monto objetivo (MXN)
              <Input
                inputMode="decimal"
                value={targetAmount}
                onChange={(event) => setTargetAmount(event.target.value)}
                placeholder="12000.00"
                required
              />
            </label>
            <label className="flex flex-col gap-1.5 text-sm">
              Fecha objetivo (opcional)
              <Input
                type="date"
                value={targetDate}
                onChange={(event) => setTargetDate(event.target.value)}
              />
            </label>
            <label className="flex flex-col gap-1.5 text-sm">
              Nota (opcional)
              <Textarea
                value={note}
                onChange={(event) => setNote(event.target.value)}
                maxLength={500}
              />
            </label>
            <DialogFooter>
              <Button
                type="button"
                variant="outline"
                onClick={() => setCreateOpen(false)}
              >
                Cancelar
              </Button>
              <Button type="submit" disabled={saving}>
                {saving ? "Guardando…" : "Crear meta"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={contributing !== null}
        onOpenChange={(open) => {
          if (!open) {
            setContributing(null)
            resetContribution()
          }
        }}
      >
        <DialogContent>
          <form onSubmit={handleContribution} className="flex flex-col gap-4">
            <DialogHeader>
              <DialogTitle>Abonar a {contributing?.name}</DialogTitle>
              <DialogDescription>
                Registra cuánto apartaste para esta meta.
              </DialogDescription>
            </DialogHeader>
            <label className="flex flex-col gap-1.5 text-sm">
              Monto (MXN)
              <Input
                inputMode="decimal"
                value={amount}
                onChange={(event) => setAmount(event.target.value)}
                placeholder="500.00"
                required
              />
            </label>
            <label className="flex flex-col gap-1.5 text-sm">
              Fecha
              <Input
                type="date"
                value={date}
                onChange={(event) => setDate(event.target.value)}
                required
              />
            </label>
            <label className="flex flex-col gap-1.5 text-sm">
              Nota (opcional)
              <Textarea
                value={contribNote}
                onChange={(event) => setContribNote(event.target.value)}
                maxLength={500}
              />
            </label>
            <DialogFooter>
              <Button
                type="button"
                variant="outline"
                onClick={() => setContributing(null)}
              >
                Cancelar
              </Button>
              <Button type="submit" disabled={saving}>
                {saving ? "Guardando…" : "Registrar abono"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={deleting !== null}
        onOpenChange={(open) => {
          if (!open) setDeleting(null)
        }}
        title="Eliminar meta"
        description="Se conservará el historial de abonos, pero la meta dejará de aparecer."
        confirmLabel="Eliminar"
        destructive
        onConfirm={handleDelete}
      />
    </div>
  )
}

export { GoalsPage }
