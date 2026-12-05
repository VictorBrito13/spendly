import { render, screen, waitFor } from "@testing-library/react"
import { describe, expect, it, vi } from "vitest"

import { AuthProvider } from "@/features/auth/auth-provider"
import { AdminGuard } from "@/features/admin/ui/admin-guard"

import { refreshHandler, regularUser, superAdmin } from "../../../common/fixtures"
import { server } from "../../../mocks/server"

const navigation = vi.hoisted(() => ({ replace: vi.fn() }))

vi.mock("next/navigation", () => ({
  useRouter: () => ({ replace: navigation.replace }),
}))

describe("given the administration guard", () => {
  it("when the signed-in user is a super_admin then it renders the area", async () => {
    window.sessionStorage.setItem("spendly.csrf", "test-csrf-token")
    server.use(refreshHandler(superAdmin))

    render(
      <AuthProvider>
        <AdminGuard>
          <p>Área de administración</p>
        </AdminGuard>
      </AuthProvider>
    )

    expect(
      await screen.findByText("Área de administración")
    ).toBeInTheDocument()
    expect(navigation.replace).not.toHaveBeenCalled()
  })

  it("when the signed-in user is not a super_admin then it sends them to 403", async () => {
    window.sessionStorage.setItem("spendly.csrf", "test-csrf-token")
    server.use(refreshHandler(regularUser))

    render(
      <AuthProvider>
        <AdminGuard>
          <p>Área de administración</p>
        </AdminGuard>
      </AuthProvider>
    )

    await waitFor(() => {
      expect(navigation.replace).toHaveBeenCalledWith("/403")
    })
    expect(screen.queryByText("Área de administración")).not.toBeInTheDocument()
  })
})
