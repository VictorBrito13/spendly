import type { Role } from "@/features/auth/api/types"

export const ROLE_LABELS: Record<Role, string> = {
  user: "Usuario",
  super_admin: "Super administrador",
}

export function roleLabel(role: Role) {
  return ROLE_LABELS[role]
}

export function formatCreatedAt(value?: string) {
  if (!value) return "—"
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return "—"
  return new Intl.DateTimeFormat("es-MX", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  }).format(date)
}
