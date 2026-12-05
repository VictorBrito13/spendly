"use client"

import * as React from "react"

import { listUsers } from "../api/client"
import type { AdminUser } from "../api/types"

type AdminUsersState = {
  status: "loading" | "success" | "error"
  users: AdminUser[]
  error: unknown
}

const INITIAL_STATE: AdminUsersState = {
  status: "loading",
  users: [],
  error: null,
}

export function useAdminUsers() {
  const [state, setState] = React.useState<AdminUsersState>(INITIAL_STATE)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    listUsers(controller.signal)
      .then((users) => {
        if (controller.signal.aborted) return
        setState({ status: "success", users, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({ status: "error", users: [], error })
      })

    return () => controller.abort()
  }, [reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({
      ...current,
      status: "loading",
      error: null,
    }))
    setReloadKey((key) => key + 1)
  }, [])

  const replaceUser = React.useCallback((updated: AdminUser) => {
    setState((current) => ({
      ...current,
      users: current.users.map((user) =>
        user.id === updated.id ? updated : user
      ),
    }))
  }, [])

  return { ...state, reload, replaceUser }
}
