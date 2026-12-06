import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import {
  createInvestmentMockStore,
  investmentHandlers,
} from "@/features/investments/api/msw"
import { NewInvestmentPage } from "@/features/investments/ui/new-investment-page"

import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({
  push: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: navigation.push }),
}))

async function selectOption(
  user: ReturnType<typeof userEvent.setup>,
  label: string,
  option: string
) {
  await user.click(screen.getByRole("combobox", { name: label }))
  await user.click(await screen.findByRole("option", { name: option }))
}

async function selectAsset(
  user: ReturnType<typeof userEvent.setup>,
  label: string,
  symbol: string
) {
  await user.click(await screen.findByLabelText(label))
  await user.click(await screen.findByRole("option", { name: new RegExp(symbol) }))
}

describe("given the new investment page", () => {
  it("when a buy is submitted then the operation is created", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Activo")

    await selectAsset(user, "Activo", "BTC")
    await user.type(screen.getByLabelText("Cantidad"), "0.5")
    await user.type(screen.getByLabelText("Monto en pesos"), "1000")
    await user.type(screen.getByLabelText("Comisión (USD)"), "2")
    await user.type(screen.getByLabelText("Nota"), "Compra de prueba")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith("/investments")
    })

    const created = store.operations[store.operations.length - 1]
    expect(created).toMatchObject({
      type: "buy",
      asset_id: "asset-btc",
      quantity: "0.5",
      fiat_amount: "1000",
      fee_usd: "2",
      note: "Compra de prueba",
      source: "manual",
    })
  })

  it("when a transfer is submitted then origin and destination are sent", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Tipo de operación")

    await selectOption(user, "Tipo de operación", "Transferencia")
    await screen.findByLabelText("Custodio origen")

    await selectAsset(user, "Activo", "BTC")
    await user.type(screen.getByLabelText("Cantidad"), "0.005")
    await selectOption(user, "Custodio origen", "Bitso")
    await selectOption(user, "Custodio destino", "Tangem")
    expect(screen.queryByLabelText("Monto en pesos")).not.toBeInTheDocument()
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith("/investments")
    })

    expect(store.operations[store.operations.length - 1]).toMatchObject({
      type: "transfer",
      custodian_id: "custodian-bitso",
      custodian_to_id: "custodian-tangem",
      fiat_amount: null,
      price_usd: null,
    })
  })

  it("when a conversion is submitted then a linked pair is created", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    const before = store.operations.length
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Tipo de operación")

    await selectOption(user, "Tipo de operación", "Conversión")
    await screen.findByLabelText("Activo que sale")

    await selectAsset(user, "Activo que sale", "BTC")
    await user.type(screen.getByLabelText("Cantidad que sale"), "0.001")
    await selectAsset(user, "Activo que entra", "USDC")
    await user.type(screen.getByLabelText("Cantidad que entra"), "77")
    await user.type(
      screen.getByLabelText("Valor de la conversión (USD)"),
      "77"
    )
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith("/investments")
    })

    expect(store.operations).toHaveLength(before + 2)
    const [out, incoming] = store.operations.slice(-2)
    expect(out.type).toBe("conversion_out")
    expect(incoming.type).toBe("conversion_in")
    expect(out.asset_id).toBe("asset-btc")
    expect(incoming.asset_id).toBe("asset-usdc")
    expect(out.conversion_id).toBe(incoming.conversion_id)
    expect(out.conversion_id).not.toBeNull()
  })

  it("when an adjustment has a signed quantity and reason then it is created", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Tipo de operación")

    await selectOption(user, "Tipo de operación", "Ajuste")
    await screen.findByLabelText("Activo")

    await selectAsset(user, "Activo", "BTC")
    await user.type(screen.getByLabelText("Cantidad"), "-0.002")
    await user.type(
      screen.getByLabelText("Motivo del ajuste"),
      "Corrección de saldo"
    )
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith("/investments")
    })

    expect(store.operations[store.operations.length - 1]).toMatchObject({
      type: "adjustment",
      quantity: "-0.002",
      note: "Corrección de saldo",
    })
  })

  it("when an adjustment has no reason then it is not submitted", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    const before = store.operations.length
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Tipo de operación")

    await selectOption(user, "Tipo de operación", "Ajuste")
    await screen.findByLabelText("Activo")

    await selectAsset(user, "Activo", "BTC")
    await user.type(screen.getByLabelText("Cantidad"), "-0.002")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText("Ingresa el motivo del ajuste.")
    ).toBeInTheDocument()
    expect(store.operations).toHaveLength(before)
    expect(navigation.push).not.toHaveBeenCalled()
  })

  it("when a sell exceeds the position then the 409 reason is shown", async () => {
    const user = userEvent.setup()
    const store = createInvestmentMockStore()
    const before = store.operations.length
    server.use(...investmentHandlers(store))

    render(<NewInvestmentPage />)
    await screen.findByLabelText("Tipo de operación")

    await selectOption(user, "Tipo de operación", "Venta")
    await screen.findByLabelText("Activo")

    await selectAsset(user, "Activo", "BTC")
    await user.type(screen.getByLabelText("Cantidad"), "0.5")
    await user.click(screen.getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText(
        "La operación dejaría una posición negativa. Revisa la cantidad o registra primero la compra."
      )
    ).toBeInTheDocument()
    expect(store.operations).toHaveLength(before)
    expect(navigation.push).not.toHaveBeenCalled()
  })
})
