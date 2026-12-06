"use client"

import * as React from "react"

import {
  getImport,
  listCategoryOptions,
  listImports,
} from "../api/client"
import type {
  CatalogOption,
  ImportBatchDto,
  ImportRowDto,
} from "../api/types"
import { DEFAULT_ROW_LIMIT } from "../domain/types"

type ResourceStatus = "loading" | "success" | "error"

function isAbort(error: unknown) {
  return error instanceof DOMException && error.name === "AbortError"
}

type HistoryState = {
  status: ResourceStatus
  items: ImportBatchDto[]
  error: unknown
}

export function useImportHistory() {
  const [state, setState] = React.useState<HistoryState>({
    status: "loading",
    items: [],
    error: null,
  })
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    listImports({ limit: 100 }, controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return
        setState({ status: "success", items: result.items, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState({ status: "error", items: [], error })
      })

    return () => controller.abort()
  }, [reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({ ...current, status: "loading", error: null }))
    setReloadKey((key) => key + 1)
  }, [])

  return { ...state, reload }
}

type DetailState = {
  status: ResourceStatus
  batch: ImportBatchDto | null
  rows: ImportRowDto[]
  nextCursor: number | null
  headers: string[]
  error: unknown
}

export function useImportBatch(id: string) {
  const [state, setState] = React.useState<DetailState>({
    status: "loading",
    batch: null,
    rows: [],
    nextCursor: null,
    headers: [],
    error: null,
  })
  const [reloadKey, setReloadKey] = React.useState(0)
  const [loadingMore, setLoadingMore] = React.useState(false)

  React.useEffect(() => {
    const controller = new AbortController()

    getImport(id, { row_limit: DEFAULT_ROW_LIMIT }, controller.signal)
      .then((detail) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          batch: detail.batch,
          rows: detail.rows,
          nextCursor: detail.next_cursor,
          headers: detail.headers ?? [],
          error: null,
        })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState({
          status: "error",
          batch: null,
          rows: [],
          nextCursor: null,
          headers: [],
          error,
        })
      })

    return () => controller.abort()
  }, [id, reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({ ...current, status: "loading", error: null }))
    setReloadKey((key) => key + 1)
  }, [])

  const loadMore = React.useCallback(async () => {
    if (!state.nextCursor || loadingMore) return
    setLoadingMore(true)
    try {
      const detail = await getImport(id, {
        row_cursor: state.nextCursor,
        row_limit: DEFAULT_ROW_LIMIT,
      })
      setState((current) => ({
        ...current,
        rows: [...current.rows, ...detail.rows],
        nextCursor: detail.next_cursor,
      }))
    } finally {
      setLoadingMore(false)
    }
  }, [id, loadingMore, state.nextCursor])

  return { ...state, reload, loadMore, loadingMore }
}

type CatalogState = {
  status: ResourceStatus
  categories: CatalogOption[]
  error: unknown
}

export function useCategoryOptions() {
  const [state, setState] = React.useState<CatalogState>({
    status: "loading",
    categories: [],
    error: null,
  })
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    listCategoryOptions(controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          categories: result.items,
          error: null,
        })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState({ status: "error", categories: [], error })
      })

    return () => controller.abort()
  }, [reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({ ...current, status: "loading", error: null }))
    setReloadKey((key) => key + 1)
  }, [])

  return { ...state, reload }
}
