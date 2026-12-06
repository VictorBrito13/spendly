import { describe, expect, it } from "vitest"

import { ApiError } from "@/lib/api-client"
import { describeInvestmentError } from "@/features/investments/domain/errors"
import {
  formatMoney,
  formatPercent,
  formatQuantity,
  formatSignedMoney,
  parseDecimalString,
} from "@/features/investments/domain/format"
import {
  conversionFormSchema,
  fiatCurrencySchema,
  operationFormSchema,
  type OperationFormValues,
} from "@/features/investments/domain/schemas"

function validOperation(
  overrides: Partial<OperationFormValues> = {}
): OperationFormValues {
  return {
    type: "buy",
    assetId: "asset-btc",
    quantity: "1",
    fiatAmount: "1000",
    priceUsd: "50000",
    feeUsd: "1",
    date: "2026-12-04",
    custodianId: "custodian-bitso",
    custodianToId: "",
    note: "",
    ...overrides,
  }
}

describe("given an investment operation quantity", () => {
  it("when a buy has zero or negative quantity then it is rejected", () => {
    for (const quantity of ["0", "-1"]) {
      const result = operationFormSchema.safeParse(
        validOperation({ quantity })
      )
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error.issues[0]?.message).toBe(
          "La cantidad debe ser mayor que cero."
        )
      }
    }
  })

  it("when an adjustment is signed and has a reason then it is accepted", () => {
    const result = operationFormSchema.safeParse(
      validOperation({
        type: "adjustment",
        quantity: "-2",
        fiatAmount: "",
        priceUsd: "",
        note: "Corrección de saldo",
      })
    )

    expect(result.success).toBe(true)
  })

  it("when an adjustment has no reason then it is rejected", () => {
    const result = operationFormSchema.safeParse(
      validOperation({
        type: "adjustment",
        quantity: "-2",
        fiatAmount: "",
        priceUsd: "",
        note: "   ",
      })
    )

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues).toEqual(
        expect.arrayContaining([
          expect.objectContaining({
            path: ["note"],
            message: "Ingresa el motivo del ajuste.",
          }),
        ])
      )
    }
  })

  it("when an adjustment quantity is zero then it is rejected", () => {
    const result = operationFormSchema.safeParse(
      validOperation({
        type: "adjustment",
        quantity: "0",
        fiatAmount: "",
        priceUsd: "",
        note: "Sin cambio",
      })
    )

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "La cantidad del ajuste no puede ser cero."
      )
    }
  })
})

describe("given a transfer", () => {
  it("when origin and destination are the same then it is rejected", () => {
    const result = operationFormSchema.safeParse(
      validOperation({
        type: "transfer",
        custodianId: "custodian-bitso",
        custodianToId: "custodian-bitso",
        fiatAmount: "",
        priceUsd: "",
      })
    )

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues).toEqual(
        expect.arrayContaining([
          expect.objectContaining({
            path: ["custodianToId"],
            message: "El origen y el destino deben ser diferentes.",
          }),
        ])
      )
    }
  })

  it("when the origin is unassigned then it is rejected", () => {
    const result = operationFormSchema.safeParse(
      validOperation({
        type: "transfer",
        custodianId: "unassigned",
        custodianToId: "custodian-tangem",
        fiatAmount: "",
        priceUsd: "",
      })
    )

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues).toEqual(
        expect.arrayContaining([
          expect.objectContaining({
            path: ["custodianId"],
            message: "Selecciona el custodio de origen.",
          }),
        ])
      )
    }
  })
})

describe("given optional money fields", () => {
  it("when the fee is negative then it is rejected", () => {
    const result = operationFormSchema.safeParse(
      validOperation({ feeUsd: "-1" })
    )

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "El valor no puede ser negativo."
      )
    }
  })

  it("when the fiat currency is not MXN then it is rejected", () => {
    expect(fiatCurrencySchema.safeParse("MXN").success).toBe(true)
    expect(fiatCurrencySchema.safeParse("USD").success).toBe(false)
  })

  it("when bonus or yield carries a cash cost then it is rejected", () => {
    for (const type of ["bonus", "yield"] as const) {
      const result = operationFormSchema.safeParse(
        validOperation({ type, fiatAmount: "10" })
      )
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error.issues).toEqual(
          expect.arrayContaining([
            expect.objectContaining({
              path: ["fiatAmount"],
              message:
                "El bonus y el rendimiento no llevan costo en efectivo.",
            }),
          ])
        )
      }
    }
  })
})

describe("given a conversion", () => {
  const base = {
    date: "2026-12-04",
    outAssetId: "asset-btc",
    outQuantity: "0.001",
    inAssetId: "asset-usdc",
    inQuantity: "77",
    valueUsd: "77",
    feeUsd: "",
    custodianId: "unassigned",
    note: "",
  }

  it("when both assets differ and quantities are positive then it is accepted", () => {
    expect(conversionFormSchema.safeParse(base).success).toBe(true)
  })

  it("when both assets are the same then it is rejected", () => {
    const result = conversionFormSchema.safeParse({
      ...base,
      inAssetId: "asset-btc",
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues).toEqual(
        expect.arrayContaining([
          expect.objectContaining({
            path: ["inAssetId"],
            message: "Los activos de la conversión deben ser diferentes.",
          }),
        ])
      )
    }
  })

  it("when a quantity is zero then it is rejected", () => {
    const result = conversionFormSchema.safeParse({
      ...base,
      outQuantity: "0",
    })

    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe(
        "La cantidad que sale debe ser mayor que cero.",
      )
    }
  })
})

describe("given es-MX investment formatting", () => {
  it("when money is formatted then it uses the expected currency symbol", () => {
    expect(formatMoney("50656.94697", "MXN")).toBe("$50,656.95")
    expect(formatMoney("2762.1", "USD")).toBe("USD 2,762.10")
    expect(formatSignedMoney("-3326.96", "MXN")).toBe("−$3,326.96")
    expect(formatSignedMoney("1200", "MXN")).toBe("+$1,200.00")
  })

  it("when a percentage is formatted then it keeps the percent unit", () => {
    expect(formatPercent("-6.162876", { signed: true })).toBe("−6.16 %")
    expect(formatPercent("51.52")).toBe("51.52 %")
    expect(formatPercent(null)).toBe("—")
  })

  it("when a quantity is formatted then trailing zeros are trimmed", () => {
    expect(formatQuantity("0.00643065")).toBe("0.00643065")
    expect(formatQuantity("1.50000000")).toBe("1.5")
  })

  it("when a decimal string is parsed then invalid values return null", () => {
    expect(parseDecimalString("-12.5")).toBe(-12.5)
    expect(parseDecimalString("abc")).toBeNull()
    expect(parseDecimalString("")).toBeNull()
  })
})

describe("given an investment API error", () => {
  it("when the position is insufficient then the copy explains the oversell", () => {
    expect(
      describeInvestmentError(
        new ApiError(409, "insufficient_position", "negative position")
      )
    ).toContain("posición negativa")
  })

  it("when the currency is unsupported then the copy explains MXN only", () => {
    expect(
      describeInvestmentError(
        new ApiError(422, "unsupported_currency", "USD")
      )
    ).toBe("Por ahora solo se permiten montos en pesos mexicanos (MXN).")
  })

  it("when the operation is missing then the copy says it was not found", () => {
    expect(
      describeInvestmentError(
        new ApiError(404, "investment_op_not_found", "missing")
      )
    ).toContain("No encontramos esta operación")
  })
})
