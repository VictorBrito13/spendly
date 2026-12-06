import { describe, expect, it } from "vitest"

import { ApiError } from "@/lib/api-client"
import { describeCatalogError, inUseCount } from "@/features/catalogs/api/errors"
import { isCatalogKind } from "@/features/catalogs/domain/catalog"
import {
  assetFormSchema,
  categoryFormSchema,
  custodianFormSchema,
} from "@/features/catalogs/domain/schemas"

describe("given the catalog domain guards", () => {
  it("when a catalog kind is unknown then it is rejected", () => {
    expect(isCatalogKind("categories")).toBe(true)
    expect(isCatalogKind("custodians")).toBe(true)
    expect(isCatalogKind("assets")).toBe(true)
    expect(isCatalogKind("users")).toBe(false)
  })
})

describe("given the catalog name schema", () => {
  it("when the name has surrounding spaces then it is trimmed", () => {
    const result = categoryFormSchema.safeParse({
      name: "  Hogar  ",
      countsAsRealSpending: true,
    })

    expect(result.success).toBe(true)
    if (result.success) expect(result.data.name).toBe("Hogar")
  })

  it("when the name is empty or longer than 100 characters then it is rejected", () => {
    expect(
      categoryFormSchema.safeParse({
        name: "   ",
        countsAsRealSpending: true,
      }).success
    ).toBe(false)

    const result = categoryFormSchema.safeParse({
      name: "a".repeat(101),
      countsAsRealSpending: true,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "El nombre debe tener máximo 100 caracteres."
      )
    }
  })
})

describe("given the custodian form schema", () => {
  it("when the type is not a known custodian type then it is rejected", () => {
    const result = custodianFormSchema.safeParse({
      name: "Nu",
      type: "broker",
      active: true,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "Selecciona un tipo válido."
      )
    }
  })
})

describe("given the asset form schema", () => {
  it("when the symbol has spaces and lowercase then it is normalized", () => {
    const result = assetFormSchema.safeParse({
      symbol: " sol ",
      class: "crypto",
      kind: "coin",
      decimals: 8,
    })

    expect(result.success).toBe(true)
    if (result.success) expect(result.data.symbol).toBe("SOL")
  })

  it("when the symbol uses unsupported characters then it is rejected", () => {
    expect(
      assetFormSchema.safeParse({
        symbol: "BTC/USD",
        class: "crypto",
        kind: "coin",
        decimals: 8,
      }).success
    ).toBe(false)

    expect(
      assetFormSchema.safeParse({
        symbol: "A".repeat(21),
        class: "crypto",
        kind: "coin",
        decimals: 8,
      }).success
    ).toBe(false)
  })

  it("when the class and kind are a locked pair then it is accepted", () => {
    expect(
      assetFormSchema.safeParse({
        symbol: "USDC",
        class: "crypto",
        kind: "stablecoin",
        decimals: 8,
      }).success
    ).toBe(true)
    expect(
      assetFormSchema.safeParse({
        symbol: "PAXG",
        class: "commodity",
        kind: "metal",
        decimals: 8,
      }).success
    ).toBe(true)
    expect(
      assetFormSchema.safeParse({
        symbol: "VOO",
        class: "security",
        kind: "etf",
        decimals: 8,
      }).success
    ).toBe(true)
  })

  it("when the class and kind do not match then it is rejected", () => {
    const result = assetFormSchema.safeParse({
      symbol: "MXN",
      class: "fiat",
      kind: "coin",
      decimals: 2,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "Los activos fiat no llevan tipo."
      )
    }

    expect(
      assetFormSchema.safeParse({
        symbol: "BTC",
        class: "crypto",
        kind: "metal",
        decimals: 8,
      }).success
    ).toBe(false)
  })

  it("when fiat decimals are not 2 then it is rejected", () => {
    const result = assetFormSchema.safeParse({
      symbol: "MXN",
      class: "fiat",
      kind: null,
      decimals: 8,
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "Los activos fiat deben tener 2 decimales."
      )
    }
  })

  it("when decimals are outside 0–8 then it is rejected", () => {
    expect(
      assetFormSchema.safeParse({
        symbol: "BTC",
        class: "crypto",
        kind: "coin",
        decimals: 9,
      }).success
    ).toBe(false)
  })
})

describe("given a catalog API error", () => {
  it("when the server reports an in-use conflict then it extracts the count", () => {
    const error = new ApiError(
      409,
      "catalog_in_use",
      "catalog entry is in use in 7 records"
    )

    expect(inUseCount(error)).toBe(7)
    expect(describeCatalogError(error)).toBe("Está en uso en 7 registros.")
  })

  it("when the server forbids the action then it explains the permission issue", () => {
    expect(
      describeCatalogError(new ApiError(403, "forbidden", "forbidden"))
    ).toBe("No tienes permiso para realizar esta acción.")
  })
})
