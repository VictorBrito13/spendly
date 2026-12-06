import { describe, expect, it } from "vitest"

import {
  createOperation,
  deleteOperation,
  getOperation,
  getPortfolio,
  getPortfolioByCustodian,
  listOperations,
} from "@/features/investments/api/client"
import {
  createInvestmentMockStore,
  investmentHandlers,
} from "@/features/investments/api/msw"
import { ApiError } from "@/lib/api-client"

import { server } from "../../../mocks/server"

function buyInput() {
  return {
    date: "2026-12-04",
    asset_id: "asset-btc",
    type: "buy" as const,
    quantity: "0.001",
    fiat_amount: "110",
    fiat_currency: "MXN",
    price_usd: "60000",
    fee_usd: "1",
  }
}

describe("given the investments API handlers", () => {
  it("when the portfolio is fetched then fees and both MXN PNL figures are returned", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    const portfolio = await getPortfolio()

    expect(portfolio.fees_usd_total).toBe("12.50")
    expect(portfolio.fees_mxn_total).toBe("229.25")
    expect(portfolio.realized_pnl_mxn).toBe("-1144.67")
    expect(portfolio.unrealized_pnl_mxn).toBe("-2182.29")
    expect(portfolio.by_asset).toHaveLength(4)
  })

  it("when the custodian portfolio is fetched then the unassigned bucket exists", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    const portfolio = await getPortfolioByCustodian()

    expect(
      portfolio.custodians.some((custodian) => custodian.custodian_id === null)
    ).toBe(true)
  })

  it("when operations are filtered then only matching rows are returned", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    const all = await listOperations()
    expect(all.items).toHaveLength(2)

    const buys = await listOperations({ type: "buy" })
    expect(buys.items).toHaveLength(2)

    const sells = await listOperations({ type: "sell" })
    expect(sells.items).toHaveLength(0)

    const fromDecember = await listOperations({ from: "2026-12-01" })
    expect(fromDecember.items).toHaveLength(0)
  })

  it("when an operation is missing then the API reports 404", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    await expect(getOperation("op-missing")).rejects.toMatchObject({
      status: 404,
      code: "investment_op_not_found",
    })
  })

  it("when a non-MXN currency is sent then it is rejected", async () => {
    server.use(...investmentHandlers(createInvestmentMockStore()))

    await expect(
      createOperation({ ...buyInput(), fiat_currency: "USD" })
    ).rejects.toMatchObject({
      status: 422,
      code: "unsupported_currency",
    })
  })

  it("when an imported operation is deleted then it is forbidden", async () => {
    const store = createInvestmentMockStore()
    store.operations[0] = {
      ...store.operations[0],
      source: "import",
      external_id: "ext-1",
    }
    server.use(...investmentHandlers(store))

    await expect(deleteOperation("op-btc-buy")).rejects.toBeInstanceOf(ApiError)
    await expect(deleteOperation("op-btc-buy")).rejects.toMatchObject({
      status: 403,
      code: "forbidden",
    })
  })

  it("when the session is missing then the API reports 401", async () => {
    server.use(
      ...investmentHandlers(createInvestmentMockStore(), {
        unauthorized: true,
      })
    )

    await expect(getPortfolio()).rejects.toMatchObject({
      status: 401,
      code: "unauthorized",
    })
  })
})
