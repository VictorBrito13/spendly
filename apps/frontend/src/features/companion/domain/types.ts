export type GoalProposal = {
  kind: "goal"
  name: string
  target_amount: string
  target_date: string | null
  note: string | null
}

export type ContributionProposal = {
  kind: "contribution"
  goal_id: string
  goal_name: string
  amount: string
  date: string
}

export type Proposal = GoalProposal | ContributionProposal

export type CompanionMessage = {
  id: string
  role: "user" | "assistant"
  content: string
  proposals: Proposal[]
  created_at: string
}

export type ConversationSummary = {
  id: string
  title: string
  created_at: string
  updated_at: string
  message_count: number
}

export type ConversationsResponse = { items: ConversationSummary[] }
export type MessagesResponse = { items: CompanionMessage[] }

export type SendMessageResponse = {
  message: CompanionMessage
  proposals: Proposal[]
  warnings: string[]
}

export const DISCLAIMER =
  "Acompañante de planeación. No es asesoría financiera ni predice mercados."

export function proposalKey(proposal: Proposal, index: number): string {
  return proposal.kind === "goal"
    ? `goal:${proposal.name}:${proposal.target_amount}:${index}`
    : `contribution:${proposal.goal_id}:${proposal.amount}:${proposal.date}:${index}`
}
