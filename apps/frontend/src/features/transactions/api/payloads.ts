import { canonicalAmount } from "../domain/format"
import type { TransactionFormValues } from "../domain/schemas"
import { isImportedSource } from "../domain/types"
import type {
  CreateTransactionInput,
  TransactionDto,
  UpdateTransactionInput,
} from "./types"

function notePayload(note: string): string | null {
  const trimmed = note.trim()
  return trimmed ? trimmed : null
}

export function toCreateInput(
  values: TransactionFormValues
): CreateTransactionInput {
  return {
    type: values.type,
    amount: canonicalAmount(values.amount),
    date: values.date,
    category_id:
      values.type === "transfer" ? null : values.categoryId || null,
    custodian_id: values.custodianId || null,
    custodian_to_id:
      values.type === "transfer" ? values.custodianToId || null : null,
    note: notePayload(values.note),
  }
}

export function toUpdateInput(
  transaction: TransactionDto,
  values: TransactionFormValues
): UpdateTransactionInput {
  if (isImportedSource(transaction.source)) {
    return {
      category_id:
        values.type === "transfer" ? null : values.categoryId || null,
      note: notePayload(values.note),
    }
  }

  return { ...toCreateInput(values) }
}
