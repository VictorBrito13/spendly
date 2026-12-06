# `/integrations/[source]` — Conexión

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/integrations/[source]` |
| File | `app/(app)/integrations/[source]/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V2 |
| Template | `DetailPageTemplate` |

## Purpose

Configure one source: credentials (write-only) or public addresses, and see its sync history.

## Layout

- Credentials or addresses form.
- Sync history.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DetailPageTemplate` | template | Frame. |
| `Breadcrumb` | primitive | Conexiones / {source}. |
| `PageHeader` | molecule | Title. |
| `SecretField` | molecule | API key or token; never shown again. |
| `Field` | primitive | Controls. |
| `Input` | primitive | Public addresses (wallets). |
| `Switch` | primitive | Enable scheduled sync. |
| `SyncStatus` | molecule | Status. |
| `SyncRunList` | organism | History. |
| `DataTable` | primitive | Table. |
| `StatusBadge` | atom | Run result. |
| `FormActions` | molecule | Guardar. |
| `ConfirmDialog` | molecule | Disconnect. |
| `AlertDialog` | primitive | Primitive. |
| `Alert` | primitive | Key-permission warning (for example Bitso "Place orders"). |
| `Button` | primitive | Actions. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-warning-subtle text-warning-text` for permission warnings

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET`/`PUT`/`DELETE /api/v1/integrations/{source}`
- `GET …/runs`

## States

| State | Behavior |
|---|---|
| Unknown source | Render `/404`. |
| Credential saved | Field shows "Guardada" with a replace action, never the value. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Saved secret | Guardada. Pega una nueva para reemplazarla. |
| Disconnect | Desconectar |

## Notes

- Never log or echo secrets; the field has `autocomplete="off"`.
