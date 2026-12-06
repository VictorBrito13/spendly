import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import AdminCatalogsPage from "@/app/(app)/admin/catalogs/page"
import AdminCatalogKindPage from "@/app/(app)/admin/catalogs/[kind]/page"
import {
  catalogHandlers,
  createCatalogMockStore,
} from "@/features/catalogs/api/msw"
import { CatalogPage } from "@/features/catalogs/ui/catalog-page"

import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({
  push: vi.fn(),
  notFound: vi.fn(() => {
    throw new Error("NEXT_NOT_FOUND")
  }),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: navigation.push }),
  notFound: navigation.notFound,
}))

function renderCatalog(kind: "categories" | "custodians" | "assets") {
  return render(<CatalogPage kind={kind} />)
}

describe("given the catalogs list", () => {
  it("when the landing renders then categories is the default tab", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    render(<AdminCatalogsPage />)

    expect(
      screen.getByRole("heading", { name: "Catálogos" })
    ).toBeInTheDocument()
    expect(
      screen.getByRole("tab", { name: "Categorías" })
    ).toHaveAttribute("aria-selected", "true")
    expect(await screen.findByText("Necesario")).toBeInTheDocument()
  })

  it("when categories render then they show usage counts", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("categories")

    expect(await screen.findByText("Necesario")).toBeInTheDocument()
    expect(
      screen.getByRole("heading", { name: "Categorías" })
    ).toBeInTheDocument()
    expect(screen.getByText("12")).toBeInTheDocument()
  })

  it("when custodians render then they show the custodian type", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("custodians")

    expect(await screen.findByText("Revolut")).toBeInTheDocument()
    expect(screen.getByText("Banco")).toBeInTheDocument()
    expect(
      screen.getByRole("heading", { name: "Custodios" })
    ).toBeInTheDocument()
  })

  it("when assets render then they show class, kind and decimals", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("assets")

    expect(await screen.findByText("BTC")).toBeInTheDocument()
    expect(screen.getByText("Stablecoin")).toBeInTheDocument()
    expect(
      screen.getByRole("heading", { name: "Activos" })
    ).toBeInTheDocument()
  })

  it("when a tab is activated with the keyboard then it deep-links to that catalog", async () => {
    const user = userEvent.setup()
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("categories")
    await screen.findByText("Necesario")

    const custodiansTab = screen.getByRole("tab", { name: "Custodios" })
    custodiansTab.focus()
    await user.keyboard("{ArrowRight}")

    await waitFor(() => {
      expect(navigation.push).toHaveBeenCalledWith(
        "/admin/catalogs/custodians"
      )
    })
  })
})

describe("given the asset create form", () => {
  it("when the class changes then the kind follows and the normalized asset is submitted", async () => {
    const user = userEvent.setup()
    const store = createCatalogMockStore()
    server.use(...catalogHandlers(store))

    renderCatalog("assets")
    await screen.findByText("MXN")

    await user.click(screen.getByRole("button", { name: "Agregar" }))
    const dialog = await screen.findByRole("dialog")

    await user.type(within(dialog).getByLabelText("Símbolo"), " sol ")

    await user.click(
      within(dialog).getByRole("combobox", { name: "Clase" })
    )
    await user.click(await screen.findByRole("option", { name: "Cripto" }))

    await user.click(
      within(dialog).getByRole("combobox", { name: "Tipo" })
    )
    await user.click(
      await screen.findByRole("option", { name: "Stablecoin" })
    )

    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(store.assets.find((asset) => asset.symbol === "SOL")).toMatchObject(
        {
          class: "crypto",
          kind: "stablecoin",
          decimals: 8,
        }
      )
    })
  })
})

describe("given an existing catalog entry", () => {
  it("when its name is edited then the update is sent and reflected", async () => {
    const user = userEvent.setup()
    const store = createCatalogMockStore()
    server.use(...catalogHandlers(store))

    renderCatalog("custodians")
    await screen.findByText("Revolut")

    await user.click(
      screen.getByRole("button", { name: "Acciones para Revolut" })
    )
    await user.click(await screen.findByRole("menuitem", { name: "Editar" }))

    const dialog = await screen.findByRole("dialog")
    const nameInput = within(dialog).getByLabelText("Nombre")
    await user.clear(nameInput)
    await user.type(nameInput, "Revolut MX")
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    await waitFor(() => {
      expect(
        store.custodians.find((custodian) => custodian.id === "custodian-1")
          ?.name
      ).toBe("Revolut MX")
    })
  })
})

describe("given an entry that is in use", () => {
  it("when delete is requested then the impact is shown and deletion is blocked", async () => {
    const user = userEvent.setup()
    server.use(...catalogHandlers(createCatalogMockStore()))

    renderCatalog("categories")
    await screen.findByText("Necesario")

    await user.click(
      screen.getByRole("button", { name: "Acciones para Necesario" })
    )
    await user.click(await screen.findByRole("menuitem", { name: "Eliminar" }))

    expect(
      await screen.findByText("Está en uso en 12 registros.")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Eliminar" })
    ).toBeDisabled()
  })

  it("when the server rejects the delete then the 409 reason is shown", async () => {
    const user = userEvent.setup()
    server.use(...catalogHandlers(createCatalogMockStore()))
    server.use(
      http.delete("*/api/v1/admin/catalogs/categories/:id", () =>
        HttpResponse.json(
          {
            code: "catalog_in_use",
            detail: "catalog entry is in use in 3 records",
          },
          { status: 409 }
        )
      )
    )

    renderCatalog("categories")
    await screen.findByText("Cultura")

    await user.click(
      screen.getByRole("button", { name: "Acciones para Cultura" })
    )
    await user.click(await screen.findByRole("menuitem", { name: "Eliminar" }))
    await user.click(
      await screen.findByRole("button", { name: "Eliminar" })
    )

    expect(
      await screen.findByText("Está en uso en 3 registros.")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Eliminar" })
    ).toBeDisabled()
  })
})

describe("given the route kind", () => {
  it("when the kind is unknown then it renders the app 404", async () => {
    await expect(
      AdminCatalogKindPage({
        params: Promise.resolve({ kind: "unknown" }),
      })
    ).rejects.toThrow("NEXT_NOT_FOUND")
    expect(navigation.notFound).toHaveBeenCalledTimes(1)
  })

  it("when the kind is assets then it renders that catalog", async () => {
    server.use(...catalogHandlers(createCatalogMockStore()))

    const element = await AdminCatalogKindPage({
      params: Promise.resolve({ kind: "assets" }),
    })
    render(element)

    expect(await screen.findByText("BTC")).toBeInTheDocument()
    expect(screen.getByText("Catálogos")).toBeInTheDocument()
  })
})

describe("given the API denies access", () => {
  it("when the list is forbidden then it explains the permission issue", async () => {
    server.use(
      ...catalogHandlers(createCatalogMockStore(), { forbidden: true })
    )

    renderCatalog("categories")

    expect(
      await screen.findByText(
        "No tienes permiso para administrar los catálogos"
      )
    ).toBeInTheDocument()
    expect(screen.getByRole("button", { name: "Agregar" })).toBeDisabled()
  })

  it("when a create is forbidden then the form surfaces the 403 reason", async () => {
    const user = userEvent.setup()
    server.use(...catalogHandlers(createCatalogMockStore()))
    server.use(
      http.post("*/api/v1/admin/catalogs/categories", () =>
        HttpResponse.json(
          { code: "forbidden", detail: "super_admin role required" },
          { status: 403 }
        )
      )
    )

    renderCatalog("categories")
    await screen.findByText("Necesario")

    await user.click(screen.getByRole("button", { name: "Agregar" }))
    const dialog = await screen.findByRole("dialog")
    await user.type(within(dialog).getByLabelText("Nombre"), "Nueva")
    await user.click(within(dialog).getByRole("button", { name: "Guardar" }))

    expect(
      await screen.findByText("No tienes permiso para realizar esta acción.")
    ).toBeInTheDocument()
    expect(screen.getByRole("dialog")).toBeInTheDocument()
  })
})
