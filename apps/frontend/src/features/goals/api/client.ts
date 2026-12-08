import { request } from "@/lib/api-client"

import type {
  ContributionDto,
  ContributionsResponse,
  CreateContributionInput,
  CreateGoalInput,
  GoalDto,
  GoalsResponse,
  UpdateGoalInput,
} from "../domain/types"

function goalPath(id: string) {
  return `/goals/${encodeURIComponent(id)}`
}

export function listGoals(
  options: { includeArchived?: boolean } = {},
  signal?: AbortSignal
) {
  const suffix = options.includeArchived ? "?include_archived=true" : ""
  return request<GoalsResponse>(`/goals${suffix}`, { auth: true, signal })
}

export function getGoal(id: string, signal?: AbortSignal) {
  return request<GoalDto>(goalPath(id), { auth: true, signal })
}

export function createGoal(input: CreateGoalInput, signal?: AbortSignal) {
  return request<GoalDto>("/goals", {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function updateGoal(
  id: string,
  input: UpdateGoalInput,
  signal?: AbortSignal
) {
  return request<GoalDto>(goalPath(id), {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}

export function deleteGoal(id: string) {
  return request<void>(goalPath(id), { method: "DELETE", auth: true })
}

export function addContribution(
  goalId: string,
  input: CreateContributionInput,
  signal?: AbortSignal
) {
  return request<ContributionDto>(`${goalPath(goalId)}/contributions`, {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function listContributions(goalId: string, signal?: AbortSignal) {
  return request<ContributionsResponse>(`${goalPath(goalId)}/contributions`, {
    auth: true,
    signal,
  })
}

export function deleteContribution(goalId: string, contributionId: string) {
  return request<void>(
    `${goalPath(goalId)}/contributions/${encodeURIComponent(contributionId)}`,
    { method: "DELETE", auth: true }
  )
}
