export type GoalStatus = "active" | "archived"

export type GoalProgress = {
  saved: string
  remaining: string
  ratio_bps: number
  achieved: boolean
}

export type GoalPace = {
  months_left: number
  required_monthly: string
  average_monthly: string | null
  on_track: boolean
}

export type GoalDto = {
  id: string
  name: string
  target_amount: string
  target_date: string | null
  note: string | null
  status: GoalStatus
  created_at: string
  updated_at: string
  progress: GoalProgress
  pace: GoalPace | null
  contributions_count: number
}

export type ContributionDto = {
  id: string
  goal_id: string
  amount: string
  date: string
  note: string | null
  created_at: string
}

export type CreateGoalInput = {
  name: string
  target_amount: string
  target_date?: string | null
  note?: string | null
}

export type UpdateGoalInput = Partial<CreateGoalInput> & {
  status?: GoalStatus
}

export type CreateContributionInput = {
  amount: string
  date: string
  note?: string | null
}

export type GoalsResponse = { items: GoalDto[] }
export type ContributionsResponse = { items: ContributionDto[] }

export function ratioPercent(ratioBps: number): number {
  return Math.max(0, Math.min(100, ratioBps / 100))
}

export function toAmount(value: string): number {
  const parsed = Number(value)
  return Number.isFinite(parsed) ? parsed : 0
}

export function formatDate(value: string | null): string {
  if (!value) return "Sin fecha"
  const date = new Date(`${value}T00:00:00`)
  if (Number.isNaN(date.getTime())) return "Sin fecha"
  return new Intl.DateTimeFormat("es-MX", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(date)
}
