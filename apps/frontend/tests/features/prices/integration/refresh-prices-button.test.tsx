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

function renderCatalog(kind: "categories" | "custodians" | "assets") {
  return render(<CatalogPage kind={kind} />)
}

describe("given the assets catalog toolbar", () => {
  it("when prices are refreshed then the summary is shown without breaking the table", async () => {
    const user = userEvent.setup()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(createPriceMockStore())
    )

    renderCatalog("assets")
    await screen.findByText("BTC")

    await user.click(
      screen.getByRole("button", { name: "Actualizar precios" })
    )

    expect(
      await screen.findByText("Se actualizaron 3 precios.")
    ).toBeInTheDocument()
    expect(screen.getByText("BTC")).toBeInTheDocument()
  })

  it("when the provider is unavailable then the 503 message is surfaced", async () => {
    const user = userEvent.setup()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(createPriceMockStore(), { refreshUnavailable: true })
    )

    renderCatalog("assets")
    await screen.findByText("BTC")

    await user.click(
      screen.getByRole("button", { name: "Actualizar precios" })
    )

    expect(
      await screen.findByText(
        "No se pudieron actualizar los precios. Se conservan los últimos precios disponibles."
      )
    ).toBeInTheDocument()
    expect(screen.getByText("BTC")).toBeInTheDocument()
  })

  it("when the caller is forbidden then the reason is surfaced", async () => {
    const user = userEvent.setup()
    server.use(
      ...catalogHandlers(createCatalogMockStore()),
      ...priceHandlers(createPriceMockStore(), { forbidden: true })
    )

    renderCatalog("assets")
    await screen.findByText("BTC")

    await user.click(
      screen.getByRole("button", { name: "Actualizar precios" })
    )

    expect(
      await screen.findByText(
        "No tienes permiso para realizar esta acción."
      )
    ).toBeInTheDocument()
    expect(screen.getByText("BTC")).toBeInTheDocument()
  })
})

describe("given a non-asset catalog", () => {
  it("when categories render then price actions are not mounted", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("categories")
    await screen.findByText("Necesario")

    expect(
      screen.queryByRole("button", { name: "Actualizar precios" })
    ).not.toBeInTheDocument()
  })

  it("when custodians render then price actions are not mounted", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("custodians")
    await screen.findByText("Revolut")

    expect(
      screen.queryByRole("button", { name: "Actualizar precios" })
    ).not.toBeInTheDocument()
  })
})

describe("given the catalog API denies access", () => {
  it("when assets are forbidden then the price actions are hidden", async () => {
    server.use(
      ...catalogHandlers(createCatalogMockStore(), { forbidden: true })
    )

    renderCatalog("assets")

    expect(
      await screen.findByText(
        "No tienes permiso para administrar los catálogos"
      )
    ).toBeInTheDocument()
    expect(
      screen.queryByRole("button", { name: "Actualizar precios" })
    ).not.toBeInTheDocument()
  })
})
