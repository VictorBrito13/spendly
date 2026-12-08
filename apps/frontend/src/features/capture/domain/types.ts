export type DraftKind = "expense" | "income"

export type FieldConfidence = {
  amount: number
  date: number
  merchant: number
}

export type CaptureDraft = {
  type: DraftKind
  amount: string | null
  date: string | null
  merchant: string | null
  note: string | null
  category_name: string | null
  category_id: string | null
  confidence: FieldConfidence
  needs_review: boolean
  issues: string[]
}

export type CaptureResponse = {
  capture_id: string
  model: string
  elapsed_ms: number
  drafts: CaptureDraft[]
}

export type CommitDraftInput = {
  type: DraftKind
  amount: string
  date: string
  merchant?: string | null
  note?: string | null
  category_id?: string | null
}

export type CommitResponse = {
  created: { index: number; transaction_id: string }[]
  rejected: { index: number; code: string; detail: string }[]
}

export type CategoryOption = {
  id: string
  name: string
}

export type CategoryListResponse = {
  items: CategoryOption[]
}

export const LOW_CONFIDENCE = 60

export function isLowConfidence(score: number): boolean {
  return score < LOW_CONFIDENCE
}
