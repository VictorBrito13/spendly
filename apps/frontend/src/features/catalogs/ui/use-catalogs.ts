"use client"

import * as React from "react"

import { list } from "../api/client"
import type { CatalogRecord } from "../api/types"
import { CATALOG_PAGE_SIZE, type CatalogKind } from "../domain/catalog"

type CatalogsState = {
  status: "loading" | "success" | "error"
  entries: CatalogRecord[]
  total: number
  error: unknown
}

const INITIAL_STATE: CatalogsState = {
  status: "loading",
  entries: [],
  total: 0,
  error: null,
}

type UseCatalogsParams = {
  q: string
  offset: number
}

export function useCatalogs(kind: CatalogKind, params: UseCatalogsParams) {
  const [state, setState] = React.useState<CatalogsState>(INITIAL_STATE)
  const [reloadKey, setReloadKey] = React.useState(0)
  const query = params.q.trim()
  const offset = params.offset

  React.useEffect(() => {
    const controller = new AbortController()

    list(
      kind,
      {
        q: query || undefined,
        limit: CATALOG_PAGE_SIZE,
        offset,
      },
      controller.signal
    )
      .then((page) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          entries: page.items,
          total: page.total,
          error: null,
        })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return
        if (error instanceof DOMException && error.name === "AbortError") return
        setState({
          status: "error",
          entries: [],
          total: 0,
          error,
        })
      })

    return () => controller.abort()
  }, [kind, query, offset, reloadKey])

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
