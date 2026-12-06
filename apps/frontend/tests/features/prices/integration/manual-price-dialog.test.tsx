import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import {
  catalogHandlers,
  createCatalogMockStore,
} from "@/features/catalogs/api/msw"
import { CatalogPage } from "@/features/catalogs/ui/catalog-page"
import {
  createPriceMockStore,
  priceHandlers,
} from "@/features/prices/api/msw"

import { server } from "../../../mocks/server"

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn() }),
}))

async function openManualPrice(
  user: ReturnType<typeof userEvent.setup>,
  symbol: string
) {
  await user.click(
    screen.getByRole("button", { name: `Acciones para ${symbol}` })
  )
  await user.click(await screen.findByRole("menuitem", { name: "Precio manual" }))
  return screen.findByRole("dialog")
}

describe("given the asset catalog with price management", () => {
  it("when a manual price is submitted from a row then it is created", async () => {
    const user = userEvent.setup()
    const priceStore = createPriceMockStore()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(priceStore)
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("BTC")

    const dialog = await openManualPrice(user, "BTC")
    await user.type(within(dialog).getByLabelText("Precio en USD"), "60000")
    await user.type(
      within(dialog).getByLabelText("Precio en MXN (opcional)"),
      "1050000"
    )
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(priceStore.snapshots).toHaveLength(1)
    })
    expect(priceStore.snapshots[0]).toMatchObject({
      asset_id: "asset-3",
      price_usd: "60000",
      price_mxn: "1050000",
      provider: "manual",
    })
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument()
    })
  })

  it("when the price is empty or zero then validation blocks the request", async () => {
    const user = userEvent.setup()
    const priceStore = createPriceMockStore()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(priceStore)
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("BTC")

    const dialog = await openManualPrice(user, "BTC")
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    expect(
      await within(dialog).findByText("Ingresa el precio en USD.")
    ).toBeInTheDocument()

    const priceInput = within(dialog).getByLabelText("Precio en USD")
    await user.type(priceInput, "0")

    expect(
      await within(dialog).findByText("Usa un precio mayor que cero.")
    ).toBeInTheDocument()
    expect(priceStore.snapshots).toHaveLength(0)
  })

  it("when a manual price already exists then the dialog offers replacement", async () => {
    const user = userEvent.setup()
    const priceStore = createPriceMockStore()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(priceStore, { createConflict: true })
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("BTC")

    const dialog = await openManualPrice(user, "BTC")
    await user.type(within(dialog).getByLabelText("Precio en USD"), "61000")
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText("Ya existe un precio manual")
    ).toBeInTheDocument()

    await user.click(
      screen.getByRole("button", { name: "Reemplazar precio" })
    )

    await waitFor(() => {
      expect(priceStore.snapshots).toHaveLength(1)
    })
    expect(priceStore.snapshots[0]).toMatchObject({
      asset_id: "asset-3",
      price_usd: "61000",
      provider: "manual",
    })
  })

  it("when the USD asset is selected then the USD price is 1 and the rate is required", async () => {
    const user = userEvent.setup()
    const priceStore = createPriceMockStore()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(priceStore)
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("USD")

    const dialog = await openManualPrice(user, "USD")
    const usdInput = within(dialog).getByLabelText("Precio en USD")

    await waitFor(() => {
      expect(usdInput).toHaveValue("1")
    })
    expect(usdInput).toBeDisabled()

    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))
    expect(
      await within(dialog).findByText("Ingresa el tipo de cambio en pesos.")
    ).toBeInTheDocument()

    await user.type(
      within(dialog).getByLabelText("Precio en MXN (opcional)"),
      "17.50"
    )
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(priceStore.snapshots).toHaveLength(1)
    })
    expect(priceStore.snapshots[0]).toMatchObject({
      asset_id: "asset-2",
      price_usd: "1",
      price_mxn: "17.5",
    })
  })

  it("when the server forbids the write then the reason is shown in the dialog", async () => {
    const user = userEvent.setup()
    const priceStore = createPriceMockStore()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(priceStore, { forbidden: true })
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("BTC")

    const dialog = await openManualPrice(user, "BTC")
    await user.type(within(dialog).getByLabelText("Precio en USD"), "60000")
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    expect(
      await within(dialog).findByText(
        "No tienes permiso para realizar esta acción."
      )
    ).toBeInTheDocument()
    expect(priceStore.snapshots).toHaveLength(0)
  })
})
