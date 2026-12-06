import { request } from "@/lib/api-client"

import type {
  AssetOption,
  CatalogListResponse,
  CreateConversionInput,
  CreateOperationInput,
  ConversionResponse,
  CustodianOption,
  CustodianPortfolioResponse,
  InvestmentOperation,
  ListOperationsQuery,
  OperationListResponse,
  PortfolioQuery,
  PortfolioResponse,
  UpdateOperationInput,
} from "./types"

const INVESTMENTS_PATH = "/investments"

function operationsPath(id?: string) {
  return id
    ? `${INVESTMENTS_PATH}/operations/${encodeURIComponent(id)}`
    : `${INVESTMENTS_PATH}/operations`
}

function toQuery(params: Record<string, string | number | undefined>) {
  const query = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") query.set(key, String(value))
  }
  const suffix = query.toString()
  return suffix ? `?${suffix}` : ""
}

export function listOperations(
  query: ListOperationsQuery = {},
  signal?: AbortSignal
) {
  return request<OperationListResponse>(
    `${operationsPath()}${toQuery({
      from: query.from,
      to: query.to,
      asset_id: query.asset_id,
      custodian_id: query.custodian_id,
      type: query.type,
      cursor: query.cursor,
      limit: query.limit,
    })}`,
    { auth: true, signal }
  )
}

export function getOperation(id: string, signal?: AbortSignal) {
  return request<InvestmentOperation>(operationsPath(id), {
    auth: true,
    signal,
  })
}

export function createOperation(
  input: CreateOperationInput,
  signal?: AbortSignal
) {
  return request<InvestmentOperation>(operationsPath(), {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function updateOperation(
  id: string,
  input: UpdateOperationInput,
  signal?: AbortSignal
) {
  return request<InvestmentOperation>(operationsPath(id), {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}

export async function deleteOperation(id: string, signal?: AbortSignal) {
  await request<void>(operationsPath(id), {
    method: "DELETE",
    auth: true,
    signal,
  })
}

export function createConversion(
  input: CreateConversionInput,
  signal?: AbortSignal
) {
  return request<ConversionResponse>(`${INVESTMENTS_PATH}/conversions`, {
    method: "POST",
    auth: true,
    body: input,
    signal,
  })
}

export function getPortfolio(
  query: PortfolioQuery = {},
  signal?: AbortSignal
) {
  return request<PortfolioResponse>(
    `${INVESTMENTS_PATH}/portfolio${toQuery({
      as_of: query.as_of,
      currency: query.currency,
    })}`,
    { auth: true, signal }
  )
}

export function getPortfolioByCustodian(
  query: Pick<PortfolioQuery, "as_of"> = {},
  signal?: AbortSignal
) {
  return request<CustodianPortfolioResponse>(
    `${INVESTMENTS_PATH}/portfolio/custodians${toQuery({
      as_of: query.as_of,
    })}`,
    { auth: true, signal }
  )
}

export function listAssets(signal?: AbortSignal) {
  return request<CatalogListResponse<AssetOption>>("/assets?limit=500", {
    auth: true,
    signal,
  })
}

export function listCustodians(signal?: AbortSignal) {
  return request<CatalogListResponse<CustodianOption>>(
    "/custodians?limit=500",
    { auth: true, signal }
  )
}
