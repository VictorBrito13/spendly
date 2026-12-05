import { http, HttpResponse } from "msw"

import type { AdminUser } from "@/features/admin/api/types"

export const superAdmin: AdminUser = {
  id: "11111111-1111-1111-1111-111111111111",
  email: "admin@spendly.mx",
  role: "super_admin",
  active: true,
}

export const regularUser: AdminUser = {
  id: "22222222-2222-2222-2222-222222222222",
  email: "marina@spendly.mx",
  role: "user",
  active: true,
}

export function sessionFor(user: AdminUser) {
  return {
    access_token: "test-access-token",
    token_type: "Bearer" as const,
    expires_in: 900,
    csrf_token: "test-csrf-token",
    user: {
      id: user.id,
      email: user.email,
      role: user.role,
      active: user.active,
    },
  }
}

export function refreshHandler(user: AdminUser) {
  return http.post("*/api/v1/auth/refresh", () =>
    HttpResponse.json(sessionFor(user))
  )
}

export function usersHandler(users: AdminUser[]) {
  return http.get("*/api/v1/admin/users", () => HttpResponse.json(users))
}
