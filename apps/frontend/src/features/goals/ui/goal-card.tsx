"use client"

import * as React from "react"
import { Archive, Plus, Target, Trash2 } from "lucide-react"

import { MoneyText } from "@/components/atoms"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Progress } from "@/components/ui/progress"

import { formatDate, ratioPercent, toAmount, type GoalDto } from "../domain/types"

type GoalCardProps = {
  goal: GoalDto
  onContribute: (goal: GoalDto) => void
  onArchive: (goal: GoalDto) => void
  onDelete: (goal: GoalDto) => void
}

function GoalCard({ goal, onContribute, onArchive, onDelete }: GoalCardProps) {
  const achieved = goal.progress.achieved
  const archived = goal.status === "archived"

  return (
    <Card className="flex flex-col gap-4 p-4" data-slot="goal-card">
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <span className="flex size-9 items-center justify-center rounded-lg bg-muted text-muted-foreground">
            <Target aria-hidden="true" className="size-4" />
          </span>
          <div className="min-w-0">
            <p className="truncate font-medium">{goal.name}</p>
            <p className="text-xs text-muted-foreground">
              {formatDate(goal.target_date)}
            </p>
          </div>
        </div>
        {achieved ? (
          <Badge variant="secondary">Lograda</Badge>
        ) : archived ? (
          <Badge variant="outline">Archivada</Badge>
        ) : null}
      </div>

      <div className="flex flex-col gap-1.5">
        <Progress value={ratioPercent(goal.progress.ratio_bps)} />
        <div className="flex items-baseline justify-between gap-2 text-sm">
          <span className="flex items-center gap-1 text-muted-foreground">
            <MoneyText
              value={toAmount(goal.progress.saved)}
              kind="transfer"
              size="sm"
              showSign={false}
            />
            <span>de</span>
            <MoneyText value={toAmount(goal.target_amount)} kind="transfer" size="sm" />
          </span>
          <span className="text-xs text-muted-foreground">
            {Math.round(ratioPercent(goal.progress.ratio_bps))}%
          </span>
        </div>
      </div>

      {goal.pace && !achieved ? (
        <p className="text-xs text-muted-foreground">
          Te faltan{" "}
          <MoneyText
            value={toAmount(goal.pace.required_monthly)}
            kind="transfer"
            size="xs"
            showSign={false}
          />{" "}
          al mes ·{" "}
          {goal.pace.on_track ? (
            <span className="text-money-in">vas bien</span>
          ) : (
            <span className="text-money-deficit">vas atrasado</span>
          )}
        </p>
      ) : null}

      {goal.note ? (
        <p className="text-xs text-muted-foreground">{goal.note}</p>
      ) : null}

      <div className="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          size="sm"
          onClick={() => onContribute(goal)}
          disabled={archived}
        >
          <Plus aria-hidden="true" />
          Abonar
        </Button>
        {!archived ? (
          <Button
            type="button"
            size="sm"
            variant="outline"
            onClick={() => onArchive(goal)}
          >
            <Archive aria-hidden="true" />
            Archivar
          </Button>
        ) : null}
        <Button
          type="button"
          size="icon-sm"
          variant="ghost"
          aria-label={`Eliminar ${goal.name}`}
          onClick={() => onDelete(goal)}
          className="ml-auto"
        >
          <Trash2 aria-hidden="true" />
        </Button>
      </div>
    </Card>
  )
}

export { GoalCard }
