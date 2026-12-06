import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import { ApiError } from "@/lib/api-client"
import { PasswordForm } from "@/features/auth/ui/password-form"

const mocks = vi.hoisted(() => ({
  replace: vi.fn(),
  changePassword: vi.fn(),
}))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ replace: mocks.replace }),
}))

vi.mock("@/features/auth/auth-provider", () => ({
  useAuth: () => ({ changePassword: mocks.changePassword }),
}))

describe("given the change password form", () => {
  it("when submitted empty then it shows the required and length errors", async () => {
    const user = userEvent.setup()
    render(<PasswordForm />)

    await user.click(
      screen.getByRole("button", { name: "Cambiar contraseña" })
    )

    expect(
      await screen.findByText("Ingresa tu contraseña actual.")
    ).toBeInTheDocument()
    expect(screen.getByText("Mínimo 12 caracteres.")).toBeInTheDocument()
    expect(screen.getByText("Repite la contraseña nueva.")).toBeInTheDocument()
    expect(mocks.changePassword).not.toHaveBeenCalled()
  })

  it("when the repeat does not match then it does not submit", async () => {
    const user = userEvent.setup()
    render(<PasswordForm />)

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
      "new-password-4321"
    )
    await user.click(
      screen.getByRole("button", { name: "Cambiar contraseña" })
    )

    expect(
      await screen.findByText("Las contraseñas no coinciden.")
    ).toBeInTheDocument()
    expect(mocks.changePassword).not.toHaveBeenCalled()
  })

  it("when valid then it changes the password and redirects to login", async () => {
    const user = userEvent.setup()
    mocks.changePassword.mockResolvedValueOnce(undefined)
    render(<PasswordForm />)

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
    expect(window.sessionStorage.getItem("spendly.password_changed")).toBe("1")
  })

  it("when the current password is wrong then it marks that field", async () => {
    const user = userEvent.setup()
    mocks.changePassword.mockRejectedValueOnce(
      new ApiError(401, "invalid_credentials")
    )
    render(<PasswordForm />)

    await user.type(
      screen.getByLabelText("Contraseña actual"),
      "wrong-password-123"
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

    expect(
      await screen.findByText("La contraseña actual no es correcta.")
    ).toBeInTheDocument()
    expect(mocks.replace).not.toHaveBeenCalled()
  })

  it("when a password is revealed then every password field follows", async () => {
    const user = userEvent.setup()
    render(<PasswordForm />)

    const current = screen.getByLabelText("Contraseña actual")
    const next = screen.getByLabelText("Contraseña nueva")
    const repeat = screen.getByLabelText("Repite la contraseña nueva")

    expect(current).toHaveAttribute("type", "password")
    expect(next).toHaveAttribute("type", "password")
    expect(repeat).toHaveAttribute("type", "password")

    const revealButtons = screen.getAllByRole("button", {
      name: "Mostrar contraseña",
    })
    await user.click(revealButtons[1])

    expect(current).toHaveAttribute("type", "text")
    expect(next).toHaveAttribute("type", "text")
    expect(repeat).toHaveAttribute("type", "text")

    await user.click(
      screen.getAllByRole("button", { name: "Ocultar contraseña" })[0]
    )

    expect(current).toHaveAttribute("type", "password")
    expect(next).toHaveAttribute("type", "password")
    expect(repeat).toHaveAttribute("type", "password")
  })
})
