"use client"

import * as React from "react"

import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"

import type { TransactionDto } from "../api/types"
import { describeTransactionError } from "../domain/errors"
import {
  formatDate,
  formatTransactionAmount,
} from "../domain/format"
import { TRANSACTION_COPY } from "./transaction-copy"

type TransactionDeleteDialogProps = {
  transaction: TransactionDto
  open: boolean
  onOpenChange: (open: boolean) => void
  onDelete: () => Promise<void>
}

function TransactionDeleteDialog({
  transaction,
  open,
  onOpenChange,
  onDelete,
}: TransactionDeleteDialogProps) {
  const [pending, setPending] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)

  const handleDelete = async () => {
    if (pending) return
    setPending(true)
    setError(null)
    try {
      await onDelete()
      onOpenChange(false)
    } catch (deleteError) {
      setError(describeTransactionError(deleteError))
    } finally {
      setPending(false)
    }
  }

  return (
    <AlertDialog
      open={open}
      onOpenChange={(next) => {
        if (!next && pending) return
        onOpenChange(next)
      }}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{TRANSACTION_COPY.deleteTitle}</AlertDialogTitle>
          <AlertDialogDescription>
            Se eliminará el movimiento del {formatDate(transaction.date)} por{" "}
            {formatTransactionAmount(transaction)}.{" "}
            {TRANSACTION_COPY.deleteDescription}
          </AlertDialogDescription>
        </AlertDialogHeader>

        {error ? (
          <p role="alert" className="text-sm text-destructive-text">
            {error}
          </p>
        ) : null}

        <AlertDialogFooter>
          <AlertDialogCancel disabled={pending}>Cancelar</AlertDialogCancel>
          <Button
            type="button"
            variant="destructive"
            disabled={pending}
            aria-busy={pending}
            onClick={() => {
              void handleDelete()
            }}
          >
            {pending ? <Spinner /> : null}
            {TRANSACTION_COPY.delete}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}

export { TransactionDeleteDialog }
