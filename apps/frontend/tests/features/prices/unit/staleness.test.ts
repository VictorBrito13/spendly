import { describe, expect, it } from "vitest"

import {
  describePriceStaleness,
  isPriceStale,
  priceAgeLabel,
} from "@/features/prices/domain/staleness"

describe("given a price snapshot", () => {
  it("when the server flags it stale then it is stale", () => {
    expect(
      isPriceStale({ stale: true, date: "2026-12-04" }, "2026-12-04")
    ).toBe(true)
    expect(
      describePriceStaleness({ stale: true, date: "2026-12-04" })
    ).toBe("Precio desactualizado")
  })

  it("when its date is before the requested date then it is stale", () => {
    expect(
      isPriceStale({ stale: false, date: "2026-12-03" }, "2026-12-04")
    ).toBe(true)
  })

  it("when it is from the same day then it is fresh", () => {
    expect(
      isPriceStale({ stale: false, date: "2026-12-04" }, "2026-12-04")
    ).toBe(false)
    expect(
      describePriceStaleness({ stale: false, date: "2026-12-04" })
    ).toBe("Precio al día")
  })
})

describe("given a price update timestamp", () => {
  const now = new Date("2026-12-04T12:00:00Z")

  it("when it was minutes ago then it says so", () => {
    expect(priceAgeLabel("2026-12-04T11:58:00Z", now)).toBe("hace 2 min")
    expect(priceAgeLabel("2026-12-04T11:59:30Z", now)).toBe(
      "hace un momento"
    )
  })

  it("when it was hours or days ago then it uses the coarse unit", () => {
    expect(priceAgeLabel("2026-12-04T09:00:00Z", now)).toBe("hace 3 h")
    expect(priceAgeLabel("2026-12-02T12:00:00Z", now)).toBe("hace 2 días")
    expect(priceAgeLabel("2026-12-03T12:00:00Z", now)).toBe("hace 1 día")
  })

  it("when it is missing then it explains there is no timestamp", () => {
    expect(priceAgeLabel(null)).toBe("Sin fecha de actualización")
  })
})
