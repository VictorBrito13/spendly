"use client"

import * as React from "react"

import {
  getDashboard,
  getForecast,
  getForecastParams,
  getKpis,
  getSavings,
  saveForecastParams,
} from "../api/client"
import type {
  ForecastParamsRequest,
  ForecastParamsResponse,
  ForecastQuery,
  ForecastResponse,
  KpiList,
  MonthlySummary,
  PeriodQuery,
  SavingsResponse,
} from "../api/types"

type ResourceStatus = "loading" | "success" | "error"

type ResourceState<T> = {
  status: ResourceStatus
  data: T | null
  error: unknown
}

type Resource<T> = ResourceState<T> & {
  reload: () => void
}

function initialResource<T>(): ResourceState<T> {
  return { status: "loading", data: null, error: null }
}

function failureState<T>(error: unknown): ResourceState<T> {
  return { status: "error", data: null, error }
}

function isAbort(error: unknown) {
  return error instanceof DOMException && error.name === "AbortError"
}

function useReloadableResource<T>(
  fetchData: (signal: AbortSignal) => Promise<T>,
  dependencies: readonly unknown[]
): Resource<T> {
  const [state, setState] =
    React.useState<ResourceState<T>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)
  const fetchRef = React.useRef(fetchData)

  React.useEffect(() => {
    fetchRef.current = fetchData
  })

  React.useEffect(() => {
    const controller = new AbortController()

    fetchRef
      .current(controller.signal)
      .then((data) => {
        if (controller.signal.aborted) return
        setState({ status: "success", data, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState(failureState(error))
      })

    return () => controller.abort()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...dependencies, reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({
      status: "loading",
      data: current.data,
      error: null,
    }))
    setReloadKey((value) => value + 1)
  }, [])

  return { ...state, reload }
}

export function useDashboard(month: string): Resource<MonthlySummary> {
  return useReloadableResource(
    (signal) => getDashboard(month, signal),
    [month]
  )
}

export function useSavings(query: PeriodQuery): Resource<SavingsResponse> {
  return useReloadableResource(
    (signal) => getSavings(query, signal),
    [query.from, query.to]
  )
}

export function useKpis(query: PeriodQuery): Resource<KpiList> {
  return useReloadableResource(
    (signal) => getKpis(query, signal),
    [query.from, query.to]
  )
}

export function useForecast(
  query: ForecastQuery
): Resource<ForecastResponse> {
  return useReloadableResource(
    (signal) => getForecast(query, signal),
    [query.months, query.asOf]
  )
}

export type ForecastParamsResource = Resource<ForecastParamsResponse> & {
  save: (
    input: ForecastParamsRequest
  ) => Promise<ForecastParamsResponse>
}

export function useForecastParams(): ForecastParamsResource {
  const [state, setState] =
    React.useState<ResourceState<ForecastParamsResponse>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    getForecastParams(controller.signal)
      .then((data) => {
        if (controller.signal.aborted) return
        setState({ status: "success", data, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState(failureState(error))
      })

    return () => controller.abort()
  }, [reloadKey])

  const reload = React.useCallback(() => {
    setState((current) => ({
      status: "loading",
      data: current.data,
      error: null,
    }))
    setReloadKey((value) => value + 1)
  }, [])

  const save = React.useCallback(async (input: ForecastParamsRequest) => {
    const saved = await saveForecastParams(input)
    setState({ status: "success", data: saved, error: null })
    return saved
  }, [])

  return { ...state, reload, save }
}

export type { Resource, ResourceStatus }
