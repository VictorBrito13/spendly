# `/admin` — Administración

| | |
|---|---|
| Route | `/admin` |
| File | `app/(app)/admin/page.tsx` |
| Group | `(app)/admin` |
| Access | `super_admin` only |
| Phase | Phase 1 (MVP) |
| Template | `AdminTemplate` |

## Purpose

Landing for administrators with shortcuts and counts.

## Layout

- Two shortcut cards: Usuarios, Catálogos.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AdminTemplate` | template | Frame and role guard. |
| `PageHeader` | molecule | Title. |
| `KpiGrid` | organism | Counts. |
| `StatCard` | molecule | Usuarios, Catálogos. |
| `Card` | primitive | Shortcut surfaces. |
| `Button` | primitive | Links to sections. |
| `Skeleton` | primitive | Loading. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- Standard surfaces; no admin-specific color (the area is identified by its sidebar group, not by a theme).

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/admin/users` (count)
- `GET /api/v1/admin/catalogs/{kind}` (counts)

## States

| State | Behavior |
|---|---|
| Not super_admin | `AdminTemplate` renders the 403 page; no redirect. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Administración |
| Users | Usuarios |
| Catalogs | Catálogos |

## Notes

- Guard is also enforced by the API; the UI guard is for clarity, not security.
