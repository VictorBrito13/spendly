import { describe, expect, it } from "vitest"

import {
  describePriceError,
  isForbidden,
  isSnapshotExists,
} from "@/features/prices/domain/errors"
import {
  PRICE_PROVIDERS,
  isPriceProvider,
  isManualProvider,
  providerLabel,
} from "@/features/prices/domain/providers"
import { ApiError } from "@/lib/api-client"

describe("given a price problem code", () => {
  it("when refresh fails then it explains that the last good prices remain", () => {
    expect(
      describePriceError(
        new ApiError(503, "price_refresh_failed", "refresh failed")
      )
    ).toBe(
      "No se pudieron actualizar los precios. Se conservan los últimos precios disponibles."
    )
  })

  it("when a provider is unavailable then it offers the manual fallback", () => {
    expect(
      describePriceError(
        new ApiError(503, "price_provider_unavailable", "no provider")
      )
    ).toContain("captura un precio manual")
  })

  it("when the manual price exists then it offers replacement", () => {
    const error = new ApiError(409, "price_snapshot_exists", "exists")
    expect(describePriceError(error)).toContain("reemplazarlo")
    expect(isSnapshotExists(error)).toBe(true)
  })

  it("when the manual price is invalid then it explains the positive rule", () => {
    expect(
      describePriceError(
        new ApiError(422, "invalid_manual_price", "invalid")
      )
    ).toContain("mayor que cero")
  })

  it("when access is forbidden then it reports permissions and detects it", () => {
    const error = new ApiError(403, "forbidden", "forbidden")
    expect(describePriceError(error)).toBe(
      "No tienes permiso para realizar esta acción."
    )
    expect(isForbidden(error)).toBe(true)
  })

  it("when the error is unknown then it falls back to generic Spanish copy", () => {
    expect(describePriceError(new Error("boom"))).toBe(
      "No pudimos completar la solicitud. Inténtalo de nuevo."
    )
  })
})

describe("given a price provider", () => {
  it("when it is a known provider then it has a Spanish label", () => {
    expect(PRICE_PROVIDERS).toContain("manual")
    expect(isPriceProvider("coingecko")).toBe(true)
    expect(providerLabel("cmc")).toBe("CoinMarketCap")
    expect(providerLabel("frankfurter")).toBe("Frankfurter")
  })

  it("when it is unknown then the raw value is shown", () => {
    expect(isPriceProvider("banxico")).toBe(false)
    expect(providerLabel("banxico")).toBe("banxico")
  })

  it("when it is manual then it is detected", () => {
    expect(isManualProvider("manual")).toBe(true)
    expect(isManualProvider("cmc")).toBe(false)
  })
})
