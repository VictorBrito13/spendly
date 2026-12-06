import type { Role } from "@/features/auth/api/types"

export type AdminUser = {
  id: string
  email: string
  role: Role
  active: boolean
  created_at?: string
}

export type UpdateAdminUserInput = {
  role?: Role
  active?: boolean
}
