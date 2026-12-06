# `/integrations` — Conexiones

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/integrations` |
| File | `app/(app)/integrations/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V2 |
| Template | `ListPageTemplate` |

## Purpose

See every connectable source (Mercado Pago, Bitso, wallets) with its status and sync-now.

## Layout

- Grid of source cards.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `SourceCard` | organism | One per source. |
| `SyncStatus` | molecule | Last sync and result. |
| `StatusBadge` | atom | Connected / error / not connected. |
| `Button` | primitive | Conectar, Sincronizar ahora. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | Nothing connected. |
| `Alert` | primitive | Source error. |
| `Toast` | primitive | Sync result. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-card`; status via `bg-success-subtle`, `bg-warning-subtle`, `bg-destructive-subtle` badges

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/integrations`
- `POST /api/v1/integrations/{source}/sync`

## States

| State | Behavior |
|---|---|
| Syncing | Card shows `Spinner`; button disabled. |
| Failed | Destructive alert with last error and "Reintentar". |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Conexiones |
| Sync | Sincronizar ahora |
| Connect | Conectar |

## Notes

- Only read-only scopes are ever requested; the UI states this on each card.
