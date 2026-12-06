import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"

import AdminPage from "@/app/(app)/admin/page"

import {
  regularUser,
  superAdmin,
  usersHandler,
} from "../../../common/fixtures"
import { server } from "../../../mocks/server"

describe("given the administration landing page", () => {
  it("when it renders then it shows the section shortcuts and user count", async () => {
    server.use(usersHandler([superAdmin, regularUser]))

    render(<AdminPage />)

    expect(
      screen.getByRole("heading", { name: "Administración" })
    ).toBeInTheDocument()
    expect(await screen.findByText("2")).toBeInTheDocument()
    expect(
      screen.getByRole("link", { name: "Ver usuarios" })
    ).toHaveAttribute("href", "/admin/users")
    expect(
      screen.getByRole("link", { name: "Ver catálogos" })
    ).toHaveAttribute("href", "/admin/catalogs")
  })
})
