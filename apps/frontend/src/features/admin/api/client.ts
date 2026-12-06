import { request } from "@/lib/api-client"

import type { AdminUser, UpdateAdminUserInput } from "./types"

export function listUsers(signal?: AbortSignal) {
  return request<AdminUser[]>("/admin/users", { auth: true, signal })
}

export function updateUser(
  id: string,
  input: UpdateAdminUserInput,
  signal?: AbortSignal
) {
  return request<AdminUser>(`/admin/users/${encodeURIComponent(id)}`, {
    method: "PATCH",
    auth: true,
    body: input,
    signal,
  })
}
