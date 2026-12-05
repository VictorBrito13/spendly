import { describe, expect, it } from "vitest"

import {
  createManualSnapshot,
  getFxRate,
  getLatestPrices,
  refreshPrices,
  upsertManualSnapshot,
} from "@/features/prices/api/client"
import {
  createPriceMockStore,
  priceHandlers,
} from "@/features/prices/api/msw"

import { server } from "../../../mocks/server"

const manualInput = {
  date: "2026-12-04",
  asset_id: "asset-btc",
  price_usd: "61000",
}

describe("given the prices API handlers", () => {
  it("when latest prices are requested then the typed response is returned", async () => {
    server.use(...priceHandlers(createPriceMockStore()))

    const latest = await getLatestPrices({ asset_id: "asset-btc" })

    expect(latest.as_of).toBe("2026-12-04")
    expect(latest.stale).toBe(false)
    expect(latest.items).toHaveLength(1)
    expect(latest.items[0]).toMatchObject({
      symbol: "BTC",
      price_usd: "60000.00",
      provider: "cmc",
      is_manual: false,
    })
  })

  it("when the FX rate is requested for a date then that date is echoed", async () => {
    server.use(...priceHandlers(createPriceMockStore()))

    const fx = await getFxRate({ as_of: "2026-12-03" })

    expect(fx.date).toBe("2026-12-03")
    expect(fx.usd_mxn).toBe("17.50")
    expect(fx.is_manual).toBe(false)
  })

  it("when a refresh is requested then its report is returned", async () => {
    server.use(...priceHandlers(createPriceMockStore()))

    const report = await refreshPrices({ force: true })

    expect(report.updated).toBe(3)
    expect(report.provider_attempts[0]).toEqual({
      provider: "cmc",
      status: "ok",
    })
  })

  it("when a manual create conflicts then POST reports 409", async () => {
    server.use(...priceHandlers(createPriceMockStore()))

    const created = await createManualSnapshot(manualInput)
    expect(created).toMatchObject({
      asset_id: "asset-btc",
      price_usd: "61000",
      provider: "manual",
    })

    await expect(
      createManualSnapshot({ ...manualInput, price_usd: "62000" })
    ).rejects.toMatchObject({
      status: 409,
      code: "price_snapshot_exists",
    })
  })

  it("when a manual price is upserted then the snapshot is replaced", async () => {
    server.use(...priceHandlers(createPriceMockStore()))

    await createManualSnapshot(manualInput)
    const replaced = await upsertManualSnapshot({
      ...manualInput,
      price_usd: "62500",
      price_mxn: "1093750",
    })

    expect(replaced).toMatchObject({
      price_usd: "62500",
      price_mxn: "1093750",
      provider: "manual",
    })
  })

  it("when an invalid manual price is sent then the API reports 422", async () => {
    server.use(
      ...priceHandlers(createPriceMockStore(), { invalidPrice: true })
    )

    await expect(createManualSnapshot(manualInput)).rejects.toMatchObject({
      status: 422,
      code: "invalid_manual_price",
    })
  })

  it("when the caller lacks permission then the API reports 403", async () => {
    server.use(
      ...priceHandlers(createPriceMockStore(), { forbidden: true })
    )

    await expect(getLatestPrices()).rejects.toMatchObject({
      status: 403,
      code: "forbidden",
    })
  })
})
