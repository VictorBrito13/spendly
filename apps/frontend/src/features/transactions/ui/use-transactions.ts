"use client"

import * as React from "react"

import { listTransactions } from "../api/client"
import type { TransactionDto } from "../api/types"
import {
  DEFAULT_PAGE_LIMIT,
  type TransactionFilters,
} from "../domain/types"

type TransactionsState = {
  status: "loading" | "success" | "error"
  items: TransactionDto[]
  total: number
  error: unknown
}

const INITIAL_STATE: TransactionsState = {
  status: "loading",
  items: [],
  total: 0,
  error: null,
}

export function useTransactions(
  filters: TransactionFilters,
  page: number,
  limit = DEFAULT_PAGE_LIMIT
) {
  const [state, setState] = React.useState<TransactionsState>(INITIAL_STATE)
  const [reloadKey, setReloadKey] = React.useState(0)

  const from = filters.from ?? ""
  const to = filters.to ?? ""
  const categoryId = filters.categoryId ?? ""
  const source = filters.source ?? ""
  const q = filters.q ?? ""
  const type = filters.type ?? ""

  React.useEffect(() => {
    const controller = new AbortController()

    listTransactions(
      {
        from: from || undefined,
        to: to || undefined,
        categoryId: categoryId || undefined,
        source: source || undefined,
        q: q || undefined,
        type: type || undefined,
        page,
        limit,
      },
      controller.signal
    )
      .then((result) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          items: result.items,
          total: result.total,
          error: null,
        })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({
          status: "error",
          items: [],
          total: 0,
          error,
        })
      })

    return () => controller.abort()
  }, [from, to, categoryId, source, q, type, page, limit, reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({
      ...current,
      status: "loading",
      error: null,
    }))
    setReloadKey((key) => key + 1)
  }, [])

  return { ...state, reload }
}
