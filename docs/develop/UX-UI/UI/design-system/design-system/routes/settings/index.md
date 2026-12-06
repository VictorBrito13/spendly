# `/settings` — Ajustes

| | |
|---|---|
| Route | `/settings` |
| File | `app/(app)/settings/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `SettingsTemplate` |

## Purpose

Profile, security entry point, preferences and sign out.

## Layout

- Profile card.
- Settings list.
- Preferences.
- Sign out.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `SettingsTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `SettingsList` | organism | Perfil, Seguridad, Preferencias. |
| `Avatar` | primitive | Initials. |
| `Card` | primitive | Groups. |
| `Field` | primitive | Preference controls. |
| `Select` | primitive | Month start. |
| `ToggleGroup` | primitive | Theme. |
| `Button` | primitive | Cerrar sesión. |
| `Toast` | primitive | Saved. |
| `Skeleton` | primitive | Loading. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-card` groups, `text-muted-foreground` values, `text-destructive-text` for sign out

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET`/`PATCH /api/v1/me/preferences`
- `POST /api/v1/auth/logout`

## States

| State | Behavior |
|---|---|
| Saving | Each preference saves on change with a toast. |
| Sign out | Clears memory token and IndexedDB, then `/login`. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Ajustes |
| Profile | Perfil |
| Security | Seguridad |
| Preferences | Preferencias |
| Base currency | Moneda base |
| Month start | Inicio del mes |
| Theme | Tema: Claro · Oscuro · Sistema |
| Sign out | Cerrar sesión |

## Notes

- Base currency is shown as MXN and read-only in Phase 1.
