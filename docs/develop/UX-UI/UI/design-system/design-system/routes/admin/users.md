# `/admin/users` — Usuarios

| | |
|---|---|
| Route | `/admin/users` |
| File | `app/(app)/admin/users/page.tsx` |
| Group | `(app)/admin` |
| Access | `super_admin` only |
| Phase | Phase 1 (MVP) |
| Template | `AdminTemplate` |

## Purpose

List users and change role or active status.

## Layout

- Table at `lg`, cards below.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AdminTemplate` | template | Frame and guard. |
| `PageHeader` | molecule | Title. |
| `UsersTable` | organism | The list. |
| `DataTable` | primitive | Table. |
| `Badge` | primitive | Role label. |
| `Select` | primitive | Change role. |
| `Switch` | primitive | Activate / deactivate. |
| `ConfirmDialog` | molecule | Confirm role change and deactivation. |
| `AlertDialog` | primitive | Primitive. |
| `Tooltip` | primitive | Explains why own-row controls are disabled. |
| `Alert` | primitive | 409 `last_super_admin` reason. |
| `Toast` | primitive | Saved. |
| `Skeleton` | primitive | Loading. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-secondary text-secondary-foreground` role badge for `user`, `bg-primary text-primary-foreground` for `super_admin`

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/admin/users`
- `PATCH /api/v1/admin/users/{id}`

## States

| State | Behavior |
|---|---|
| 409 last_super_admin | Control reverts and an alert shows "Debe quedar al menos un super administrador activo." |
| Own row | Role and active controls disabled for the signed-in admin with a tooltip explaining why. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Usuarios |
| Columns | Correo · Rol · Activo · Creado |
| 409 | Debe quedar al menos un super administrador activo. |
| Confirm role | ¿Cambiar el rol de {email} a {rol}? |
| Confirm deactivate | ¿Desactivar a {email}? Se cerrarán sus sesiones. |

## Notes

- Optimistic update is not used for role or active changes; the server decides.
