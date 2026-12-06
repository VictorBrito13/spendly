import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"

import ForbiddenPage from "@/app/403/page"
import NotFoundPage from "@/app/not-found"
import OfflinePage from "@/app/offline/page"

describe("given the 403 page", () => {
  it("when it renders then it explains the denied access", () => {
    render(<ForbiddenPage />)

    expect(
      screen.getByRole("heading", { name: "Acceso denegado" })
    ).toBeInTheDocument()
    expect(
      screen.getByText("No tienes permiso para ver esta sección.")
    ).toBeInTheDocument()
    expect(screen.getByRole("link", { name: "Ir al panel" })).toHaveAttribute(
      "href",
      "/"
    )
  })
})

describe("given the 404 page", () => {
  it("when it renders then it offers a way back to the panel", () => {
    render(<NotFoundPage />)

    expect(
      screen.getByRole("heading", { name: "No encontramos esta página" })
    ).toBeInTheDocument()
    expect(screen.getByRole("link", { name: "Ir al panel" })).toHaveAttribute(
      "href",
      "/"
    )
  })
})

describe("given the offline page", () => {
  it("when it renders then it offers a retry action", () => {
    render(<OfflinePage />)

    expect(
      screen.getByRole("heading", { name: "Sin conexión" })
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        "No pudimos cargar esta página. Revisa tu conexión e inténtalo de nuevo."
      )
    ).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Reintentar" })
    ).toBeInTheDocument()
  })
})
