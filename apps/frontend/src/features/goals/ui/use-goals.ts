"use client"

import * as React from "react"

import { listGoals } from "../api/client"
import type { GoalDto } from "../domain/types"

type State = {
  status: "loading" | "success" | "error"
  items: GoalDto[]
  error: unknown
}

export function useGoals(includeArchived = false) {
  const [state, setState] = React.useState<State>({
    status: "loading",
    items: [],
    error: null,
  })
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    listGoals({ includeArchived }, controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return
        setState({ status: "success", items: result.items, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({ status: "error", items: [], error })
      })

    return () => controller.abort()
  }, [includeArchived, reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({ ...current, status: "loading", error: null }))
    setReloadKey((key) => key + 1)
  }, [])

  return { ...state, reload }
}
