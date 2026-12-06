"use client"

import * as React from "react"

import {
  getOperation,
  getPortfolio,
  getPortfolioByCustodian,
  listAssets,
  listCustodians,
  listOperations,
} from "../api/client"
import type {
  AssetOption,
  CustodianOption,
  CustodianPortfolioResponse,
  InvestmentOperation,
  PortfolioResponse,
} from "../api/types"
import type { PortfolioCurrency } from "../domain/investment"

type ResourceStatus = "loading" | "success" | "error"

type ResourceState<T> = {
  status: ResourceStatus
  data: T | null
  error: unknown
}

type Resource<T> = ResourceState<T> & {
  reload: () => void
}

type CatalogsState = {
  assets: AssetOption[]
  custodians: CustodianOption[]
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

export function usePortfolio(
  currency: PortfolioCurrency = "MXN"
): Resource<PortfolioResponse> {
  const [state, setState] =
    React.useState<ResourceState<PortfolioResponse>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    getPortfolio({ currency }, controller.signal)
      .then((data) => {
        if (controller.signal.aborted) return
        setState({ status: "success", data, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState(failureState(error))
      })

    return () => controller.abort()
  }, [currency, reloadKey])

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

export function useCustodianPortfolio(): Resource<CustodianPortfolioResponse> {
  const [state, setState] =
    React.useState<ResourceState<CustodianPortfolioResponse>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    getPortfolioByCustodian({}, controller.signal)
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

  return { ...state, reload }
}

export function useOperations(): Resource<InvestmentOperation[]> {
  const [state, setState] =
    React.useState<ResourceState<InvestmentOperation[]>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    listOperations({ limit: 50 }, controller.signal)
      .then((page) => {
        if (controller.signal.aborted) return
        setState({ status: "success", data: page.items, error: null })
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

  return { ...state, reload }
}

export function useInvestmentCatalogs(): Resource<CatalogsState> {
  const [state, setState] =
    React.useState<ResourceState<CatalogsState>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    Promise.all([listAssets(controller.signal), listCustodians(controller.signal)])
      .then(([assets, custodians]) => {
        if (controller.signal.aborted) return
        setState({
          status: "success",
          data: { assets: assets.items, custodians: custodians.items },
          error: null,
        })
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

  return { ...state, reload }
}

export function useOperation(id: string): Resource<InvestmentOperation> {
  const [state, setState] =
    React.useState<ResourceState<InvestmentOperation>>(initialResource)
  const [reloadKey, setReloadKey] = React.useState(0)

  React.useEffect(() => {
    const controller = new AbortController()

    getOperation(id, controller.signal)
      .then((data) => {
        if (controller.signal.aborted) return
        setState({ status: "success", data, error: null })
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return
        setState(failureState(error))
      })

    return () => controller.abort()
  }, [id, reloadKey])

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

export type InvestmentCatalogsResource = Resource<CatalogsState>
export type { Resource, ResourceStatus }
