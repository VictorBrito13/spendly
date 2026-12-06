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
  ImportRowStatsDto,
} from "../api/types"
import {
  DEFAULT_IMPORT_PAGE_SIZE,
  DEFAULT_ROW_LIMIT,
  isReadOnlyStatus,
} from "../domain/types"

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
  stats: ImportRowStatsDto | null
  rejectedRows: ImportRowDto[]
  headers: string[]
  error: unknown
}

type PageResult = {
  rows: ImportRowDto[]
  nextCursor: number | null
}

export function useImportBatch(id: string) {
  const [state, setState] = React.useState<DetailState>({
    status: "loading",
    batch: null,
    rows: [],
    stats: null,
    rejectedRows: [],
    headers: [],
    error: null,
  })
  const [page, setPage] = React.useState(1)
  const [pageSize, setPageSizeState] = React.useState<number>(
    DEFAULT_IMPORT_PAGE_SIZE
  )
  const [nextCursor, setNextCursor] = React.useState<number | null>(null)
  const [loadingPage, setLoadingPage] = React.useState(false)
  const [reloadKey, setReloadKey] = React.useState(0)

  const pagesRef = React.useRef(new Map<number, PageResult>())
  const startsRef = React.useRef(new Map<number, number | null>())
  const pageRef = React.useRef(page)
  pageRef.current = page

  React.useEffect(() => {
    const controller = new AbortController()
    pagesRef.current = new Map()
    startsRef.current = new Map([[1, null]])
    setPage(1)
    setLoadingPage(false)
    setState((current) => ({ ...current, status: "loading", error: null }))

    getImport(id, { row_limit: pageSize }, controller.signal)
      .then((detail) => {
        if (controller.signal.aborted) return
        pagesRef.current.set(1, {
          rows: detail.rows,
          nextCursor: detail.next_cursor,
        })
        if (detail.next_cursor != null) {
          startsRef.current.set(2, detail.next_cursor)
        }
        setNextCursor(detail.next_cursor)
        setState({
          status: "success",
          batch: detail.batch,
          rows: detail.rows,
          stats: detail.stats ?? null,
          rejectedRows: [],
          headers: detail.headers ?? [],
          error: null,
        })
        if (isReadOnlyStatus(detail.batch.status)) {
          getImport(
            id,
            { row_status: "rejected", row_limit: DEFAULT_ROW_LIMIT },
            controller.signal
          )
            .then((rejected) => {
              if (controller.signal.aborted) return
              setState((current) => ({
                ...current,
                rejectedRows: rejected.rows,
              }))
            })
            .catch(() => undefined)
        }
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState({
          status: "error",
          batch: null,
          rows: [],
          stats: null,
          rejectedRows: [],
          headers: [],
          error,
        })
      })

    return () => controller.abort()
  }, [id, pageSize, reloadKey])

  const loadPage = React.useCallback(
    async (target: number, signal?: AbortSignal) => {
      const start = target === 1 ? null : startsRef.current.get(target)
      if (target !== 1 && !startsRef.current.has(target)) return null
      const detail = await getImport(
        id,
        { row_cursor: start ?? undefined, row_limit: pageSize },
        signal
      )
      pagesRef.current.set(target, {
        rows: detail.rows,
        nextCursor: detail.next_cursor,
      })
      if (detail.next_cursor != null) {
        startsRef.current.set(target + 1, detail.next_cursor)
      } else {
        startsRef.current.delete(target + 1)
      }
      return detail
    },
    [id, pageSize]
  )

  const goToPage = React.useCallback(
    async (target: number) => {
      const current = pageRef.current
      if (target < 1 || target === current) return
      if (target !== current - 1 && target !== current + 1) return

      const cached = pagesRef.current.get(target)
      if (cached) {
        setPage(target)
        setNextCursor(cached.nextCursor)
        setState((state) => ({ ...state, rows: cached.rows }))
        return
      }

      setLoadingPage(true)
      try {
        const detail = await loadPage(target)
        if (!detail) return
        setPage(target)
        setNextCursor(detail.next_cursor)
        setState((state) => ({
          status: "success",
          batch: detail.batch,
          rows: detail.rows,
          stats: detail.stats ?? null,
          rejectedRows: state.rejectedRows,
          headers: detail.headers ?? state.headers,
          error: null,
        }))
      } catch (error) {
        if (!isAbort(error)) {
          setState((state) => ({ ...state, error }))
        }
      } finally {
        setLoadingPage(false)
      }
    },
    [loadPage]
  )

  const reload = React.useCallback(async () => {
    if (!state.batch) {
      setReloadKey((key) => key + 1)
      return
    }
    const target = pageRef.current
    setLoadingPage(true)
    try {
      const detail = await loadPage(target)
      if (!detail) {
        setReloadKey((key) => key + 1)
        return
      }
      setNextCursor(detail.next_cursor)
      let rejectedRows: ImportRowDto[] | undefined
      if (isReadOnlyStatus(detail.batch.status)) {
        try {
          const rejected = await getImport(id, {
            row_status: "rejected",
            row_limit: DEFAULT_ROW_LIMIT,
          })
          rejectedRows = rejected.rows
        } catch {
          rejectedRows = undefined
        }
      } else {
        rejectedRows = []
      }
      setState((state) => ({
        status: "success",
        batch: detail.batch,
        rows: detail.rows,
        stats: detail.stats ?? null,
        rejectedRows: rejectedRows ?? state.rejectedRows,
        headers: detail.headers ?? state.headers,
        error: null,
      }))
    } catch (error) {
      if (!isAbort(error)) {
        setState((state) => ({ ...state, error }))
      }
    } finally {
      setLoadingPage(false)
    }
  }, [id, loadPage, state.batch])

  const setPageSize = React.useCallback((size: number) => {
    setPageSizeState((current) => (current === size ? current : size))
  }, [])

  const pageCount = Math.max(
    1,
    Math.ceil((state.batch?.total_rows ?? 0) / pageSize)
  )

  return {
    ...state,
    page,
    pageSize,
    pageCount,
    nextCursor,
    loadingPage,
    reload,
    goToPage,
    setPageSize,
  }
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
