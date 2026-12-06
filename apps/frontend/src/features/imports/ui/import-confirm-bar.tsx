"use client"

import * as React from "react"

import { ConfirmDialog } from "@/components/molecules"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"

import { IMPORT_COPY, confirmDialogDescription } from "./import-copy"

type ImportConfirmBarProps = {
  pendingCount: number
  noun: string
  disabled: boolean
  confirming: boolean
  onConfirm: () => void
  onDiscard: () => void
}

function ImportConfirmBar({
  pendingCount,
  noun,
  disabled,
  confirming,
  onConfirm,
  onDiscard,
}: ImportConfirmBarProps) {
  const [confirmOpen, setConfirmOpen] = React.useState(false)
  const [discardOpen, setDiscardOpen] = React.useState(false)

  return (
    <>
      <div
        data-slot="import-confirm-bar"
        className="sticky bottom-0 z-20 -mx-4 mt-2 flex flex-wrap items-center justify-between gap-3 border-t border-border bg-background/95 px-4 py-3 backdrop-blur supports-[backdrop-filter]:bg-background/80 lg:-mx-6 lg:px-6"
      >
        <p className="text-sm text-muted-foreground" aria-live="polite">
          {pendingCount > 0
            ? `${pendingCount} ${noun} listos para importar`
            : IMPORT_COPY.noValidRows}
        </p>
        <div className="flex items-center gap-2">
          <Button
            type="button"
            variant="outline"
            onClick={() => setDiscardOpen(true)}
            disabled={confirming}
          >
            {IMPORT_COPY.discard}
          </Button>
          <Button
            type="button"
            onClick={() => setConfirmOpen(true)}
            disabled={disabled || confirming}
          >
            {confirming ? <Spinner aria-hidden="true" /> : null}
            {confirming ? IMPORT_COPY.confirming : IMPORT_COPY.confirm}
          </Button>
        </div>
      </div>

      <ConfirmDialog
        open={confirmOpen}
        onOpenChange={setConfirmOpen}
        title={IMPORT_COPY.confirmTitle}
        description={confirmDialogDescription(pendingCount, noun)}
        confirmLabel={IMPORT_COPY.confirm}
        onConfirm={() => {
          setConfirmOpen(false)
          onConfirm()
        }}
      />

      <ConfirmDialog
        open={discardOpen}
        onOpenChange={setDiscardOpen}
        title={IMPORT_COPY.discardTitle}
        description={IMPORT_COPY.discardDescription}
        confirmLabel={IMPORT_COPY.discardConfirm}
        destructive
        onConfirm={() => {
          setDiscardOpen(false)
          onDiscard()
        }}
      />
    </>
  )
}

export { ImportConfirmBar }
