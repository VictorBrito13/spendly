# `/settings/security` — Seguridad

| | |
|---|---|
| Route | `/settings/security` |
| File | `app/(app)/settings/security/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `SettingsTemplate` |

## Purpose

Change the password. All sessions are revoked on success.

## Layout

- Single form, max width `32rem`.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `SettingsTemplate` | template | Frame. |
| `Breadcrumb` | primitive | Ajustes / Seguridad. |
| `PageHeader` | molecule | Title. |
| `PasswordForm` | organism | Form. |
| `PasswordField` | molecule | Actual, nueva, repetir. |
| `FormActions` | molecule | Cambiar contraseña / Cancelar. |
| `Alert` | primitive | Info about session revocation; errors. |
| `Spinner` | primitive | Submitting. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-info-subtle text-info-text` for the revocation notice

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `POST /api/v1/auth/password`

## States

| State | Behavior |
|---|---|
| Wrong current password | Inline error on the current-password field. |
| Success | Redirect to `/login` with notice "Contraseña actualizada. Inicia sesión de nuevo." |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Seguridad |
| Notice | Al cambiar tu contraseña se cerrarán todas tus sesiones. |
| Current | Contraseña actual |
| New | Contraseña nueva |
| Repeat | Repite la contraseña nueva |
| Submit | Cambiar contraseña |

## Notes

- Autocomplete: `current-password`, `new-password`.
