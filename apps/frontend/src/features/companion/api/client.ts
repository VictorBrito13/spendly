import { request } from "@/lib/api-client"

import type {
  ContributionProposal,
  ConversationsResponse,
  GoalProposal,
  MessagesResponse,
  SendMessageResponse,
} from "../domain/types"

function conversationPath(id: string) {
  return `/companion/conversations/${encodeURIComponent(id)}`
}

export function listConversations(signal?: AbortSignal) {
  return request<ConversationsResponse>("/companion/conversations", {
    auth: true,
    signal,
  })
}

export type CreatedConversation = {
  id: string
  title: string
  created_at: string
  updated_at: string
}

export function createConversation(title?: string, signal?: AbortSignal) {
  return request<CreatedConversation>("/companion/conversations", {
    method: "POST",
    auth: true,
    body: title ? { title } : {},
    signal,
  })
}

export function listMessages(conversationId: string, signal?: AbortSignal) {
  return request<MessagesResponse>(
    `${conversationPath(conversationId)}/messages`,
    { auth: true, signal }
  )
}

export function sendMessage(
  conversationId: string,
  content: string,
  signal?: AbortSignal
) {
  return request<SendMessageResponse>(
    `${conversationPath(conversationId)}/messages`,
    { method: "POST", auth: true, body: { content }, signal }
  )
}

export function deleteConversation(conversationId: string) {
  return request<void>(conversationPath(conversationId), {
    method: "DELETE",
    auth: true,
  })
}

export function acceptGoalProposal(proposal: GoalProposal, signal?: AbortSignal) {
  return request<{ id: string }>("/goals", {
    method: "POST",
    auth: true,
    body: {
      name: proposal.name,
      target_amount: proposal.target_amount,
      target_date: proposal.target_date,
      note: proposal.note,
    },
    signal,
  })
}

export function acceptContributionProposal(
  proposal: ContributionProposal,
  signal?: AbortSignal
) {
  return request<{ id: string }>(
    `/goals/${encodeURIComponent(proposal.goal_id)}/contributions`,
    {
      method: "POST",
      auth: true,
      body: { amount: proposal.amount, date: proposal.date },
      signal,
    }
  )
}
