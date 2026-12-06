"use client"

import * as React from "react"

import {
  listCategoryOptions,
  listCustodianOptions,
} from "../api/client"
import type { CatalogOption, CustodianOption } from "../api/types"

type CatalogOptionsState = {
  status: "loading" | "success" | "error"
  categories: CatalogOption[]
  custodians: CustodianOption[]
  error: unknown
}

const INITIAL_STATE: CatalogOptionsState = {
  status: "loading",
  categories: [],
  custodians: [],
  error: null,
}

export function useCatalogOptions() {
  const [state, setState] =
    React.useState<CatalogOptionsState>(INITIAL_STATE)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    Promise.all([
      listCategoryOptions(controller.signal),
      listCustodianOptions(controller.signal),
    ])
      .then(([categories, custodians]) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          categories: categories.items,
          custodians: custodians.items,
          error: null,
        })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({
          status: "error",
          categories: [],
          custodians: [],
          error,
        })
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

  return { ...state, reload }
}
