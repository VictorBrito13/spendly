import { render, screen } from "@testing-library/react"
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

describe("given the asset catalog", () => {
  it("when it renders then the price actions are available on rows and toolbar", async () => {
    const user = userEvent.setup()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(createPriceMockStore())
    )

    render(<CatalogPage kind="assets" />)
    await screen.findByText("BTC")

    expect(
      screen.getByRole("button", { name: "Actualizar precios" })
    ).toBeInTheDocument()

    await user.click(
      screen.getByRole("button", { name: "Acciones para BTC" })
    )
    expect(
      await screen.findByRole("menuitem", { name: "Precio manual" })
    ).toBeInTheDocument()
  })
})

describe("given another catalog kind", () => {
  it("when categories render then no row exposes a manual price action", async () => {
    const user = userEvent.setup()
    server.use(...catalogHandlers(createCatalogMockStore()))

    render(<CatalogPage kind="categories" />)
    await screen.findByText("Necesario")

    await user.click(
      screen.getByRole("button", { name: "Acciones para Necesario" })
    )

    expect(
      screen.queryByRole("menuitem", { name: "Precio manual" })
    ).not.toBeInTheDocument()
  })
})
