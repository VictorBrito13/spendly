import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import SettingsPage from "@/app/(app)/settings/page"
import SecurityPage from "@/app/(app)/settings/security/page"

const mocks = vi.hoisted(() => ({
  user: {
    id: "11111111-1111-1111-1111-111111111111",
    email: "admin@spendly.mx",
    role: "super_admin" as const,
    active: true,
  },
  replace: vi.fn(),
  logout: vi.fn(),
  changePassword: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ replace: mocks.replace }),
}))

vi.mock("@/features/auth/auth-provider", () => ({
  useAuth: () => ({
    user: mocks.user,
    logout: mocks.logout,
    changePassword: mocks.changePassword,
  }),
}))

describe("given the settings page", () => {
  it("when it renders then it shows the profile, preferences and sign out", async () => {
    const user = userEvent.setup()
    mocks.logout.mockResolvedValueOnce(undefined)

    render(<SettingsPage />)

    expect(
      screen.getByRole("heading", { name: "Ajustes" })
    ).toBeInTheDocument()
    expect(screen.getAllByText("admin@spendly.mx").length).toBeGreaterThan(0)
    expect(
      screen.getByRole("link", { name: "Abrir" })
    ).toHaveAttribute("href", "/settings/security")
    expect(screen.getByLabelText("Moneda base")).toHaveValue("MXN")
    expect(screen.getByLabelText("Inicio del mes")).toHaveValue("1")

    await user.click(screen.getByRole("button", { name: "Cerrar sesión" }))

    await waitFor(() => expect(mocks.logout).toHaveBeenCalled())
    expect(mocks.replace).toHaveBeenCalledWith("/login")
  })
})

describe("given the security page", () => {
  it("when it renders then it shows the password form and revocation notice", () => {
    render(<SecurityPage />)

    expect(
      screen.getByRole("heading", { name: "Seguridad" })
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        "Al cambiar tu contraseña se cerrarán todas tus sesiones."
      )
    ).toBeInTheDocument()
    expect(screen.getByLabelText("Contraseña actual")).toBeInTheDocument()
    expect(screen.getByLabelText("Contraseña nueva")).toBeInTheDocument()
    expect(
      screen.getByLabelText("Repite la contraseña nueva")
    ).toBeInTheDocument()
    expect(screen.getByRole("link", { name: "Ajustes" })).toHaveAttribute(
      "href",
      "/settings"
    )
  })

  it("when the form is valid then it changes the password and returns to login", async () => {
    const user = userEvent.setup()
    mocks.changePassword.mockResolvedValueOnce(undefined)

    render(<SecurityPage />)

    await user.type(
      screen.getByLabelText("Contraseña actual"),
      "current-password-123"
    )
    await user.type(
      screen.getByLabelText("Contraseña nueva"),
      "new-password-1234"
    )
    await user.type(
      screen.getByLabelText("Repite la contraseña nueva"),
      "new-password-1234"
    )
    await user.click(
      screen.getByRole("button", { name: "Cambiar contraseña" })
    )

    await waitFor(() => {
      expect(mocks.changePassword).toHaveBeenCalledWith(
        "current-password-123",
        "new-password-1234"
      )
    })
    expect(mocks.replace).toHaveBeenCalledWith("/login")
  })
})
