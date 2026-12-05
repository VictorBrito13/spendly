"use client"

import * as React from "react"

import { getTransaction } from "../api/client"
import type { TransactionDto } from "../api/types"

type TransactionState = {
  status: "loading" | "success" | "error"
  transaction: TransactionDto | null
  error: unknown
}

const INITIAL_STATE: TransactionState = {
  status: "loading",
  transaction: null,
  error: null,
}

export function useTransaction(id: string) {
  const [state, setState] = React.useState<TransactionState>(INITIAL_STATE)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    getTransaction(id, controller.signal)
      .then((transaction) => {
        if (controller.signal.aborted) return
        setState({ status: "success", transaction, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({ status: "error", transaction: null, error })
      })

    return () => controller.abort()
  }, [id, reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({
      ...current,
      status: "loading",
      error: null,
    }))
    setReloadKey((key) => key + 1)
  }, [])

  const replaceTransaction = React.useCallback(
    (transaction: TransactionDto) => {
      setState({ status: "success", transaction, error: null })
    },
    []
  )

  return { ...state, reload, replaceTransaction }
}
