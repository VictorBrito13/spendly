import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"

import type { AdminUser } from "@/features/admin/api/types"
import AdminUsersPage from "@/app/(app)/admin/users/page"

import {
  regularUser,
  superAdmin,
  usersHandler,
} from "../../../common/fixtures"
import { server } from "../../../mocks/server"

const auth = vi.hoisted(() => ({
  current: { user: null as AdminUser | null },
}))

vi.mock("@/features/auth/auth-provider", () => ({
  useAuth: () => auth.current,
}))

function patchHandler(users: AdminUser[], received: unknown[]) {
  return http.patch("*/api/v1/admin/users/:id", async ({ params, request }) => {
    const body = (await request.json()) as Record<string, unknown>
    received.push({ id: params.id, body })

    const target = users.find((user) => user.id === params.id)
    if (!target) {
      return HttpResponse.json(
        { code: "user_not_found" },
        { status: 404 }
      )
    }

    if (target.role === "super_admin" && body.role === "user") {
      return HttpResponse.json(
        {
          code: "last_super_admin",
          title: "Conflict",
          detail: "cannot remove the last super admin",
        },
        { status: 409 }
      )
    }

    const updated = {
      ...target,
      role: (body.role as AdminUser["role"]) ?? target.role,
      active: (body.active as boolean) ?? target.active,
    }
    users.splice(
      users.findIndex((user) => user.id === target.id),
      1,
      updated
    )
    return HttpResponse.json(updated)
  })
}

describe("given the admin users page", () => {
  it("when a role changes then it asks for confirmation and applies the server result", async () => {
    const user = userEvent.setup()
    const users: AdminUser[] = [superAdmin, { ...regularUser }]
    const received: unknown[] = []
    auth.current = { user: superAdmin }

    server.use(usersHandler(users), patchHandler(users, received))

    render(<AdminUsersPage />)

    const roleControl = await screen.findByRole("combobox", {
      name: `Cambiar rol de ${regularUser.email}`,
    })
    await user.click(roleControl)
    await user.click(
      await screen.findByRole("option", { name: "Super administrador" })
    )

    expect(
      await screen.findByText(
        `¿Cambiar el rol de ${regularUser.email} a Super administrador?`
      )
    ).toBeInTheDocument()

    await user.click(screen.getByRole("button", { name: "Cambiar rol" }))

    await waitFor(() => {
      expect(received).toEqual([
        {
          id: regularUser.id,
          body: { role: "super_admin" },
        },
      ])
    })
    await waitFor(() => {
      expect(
        screen.getByRole("combobox", {
          name: `Cambiar rol de ${regularUser.email}`,
        })
      ).toHaveTextContent("Super administrador")
    })
  })

  it("when a user is deactivated then it confirms and applies the server result", async () => {
    const user = userEvent.setup()
    const users: AdminUser[] = [superAdmin, { ...regularUser }]
    const received: unknown[] = []
    auth.current = { user: superAdmin }

    server.use(usersHandler(users), patchHandler(users, received))

    render(<AdminUsersPage />)

    await user.click(
      await screen.findByRole("switch", {
        name: `Desactivar a ${regularUser.email}`,
      })
    )

    expect(
      await screen.findByText(
        `¿Desactivar a ${regularUser.email}? Se cerrarán sus sesiones.`
      )
    ).toBeInTheDocument()

    await user.click(screen.getByRole("button", { name: "Desactivar" }))

    await waitFor(() => {
      expect(received).toEqual([
        {
          id: regularUser.id,
          body: { active: false },
        },
      ])
    })
    expect(
      await screen.findByRole("switch", {
        name: `Activar a ${regularUser.email}`,
      })
    ).not.toBeChecked()
  })

  it("when the last super_admin cannot be demoted then it surfaces the 409 reason", async () => {
    const user = userEvent.setup()
    const otherSuperAdmin: AdminUser = {
      id: "33333333-3333-3333-3333-333333333333",
      email: "otra-admin@spendly.mx",
      role: "super_admin",
      active: true,
    }
    const users: AdminUser[] = [superAdmin, otherSuperAdmin]
    const received: unknown[] = []
    auth.current = { user: superAdmin }

    server.use(usersHandler(users), patchHandler(users, received))

    render(<AdminUsersPage />)

    await user.click(
      await screen.findByRole("combobox", {
        name: `Cambiar rol de ${otherSuperAdmin.email}`,
      })
    )
    await user.click(await screen.findByRole("option", { name: "Usuario" }))
    await user.click(
      await screen.findByRole("button", { name: "Cambiar rol" })
    )

    expect(
      await screen.findByText(
        "Debe quedar al menos un super administrador activo."
      )
    ).toBeInTheDocument()
    expect(
      screen.getByRole("combobox", {
        name: `Cambiar rol de ${otherSuperAdmin.email}`,
      })
    ).toHaveTextContent("Super administrador")
  })
})
