# `/admin/catalogs` — Catálogos

| | |
|---|---|
| Route | `/admin/catalogs` |
| File | `app/(app)/admin/catalogs/page.tsx` |
| Group | `(app)/admin` |
| Access | `super_admin` only |
| Phase | Phase 1 (MVP) |
| Template | `AdminTemplate` |

## Purpose

Manage the global catalogs that feed the rest of the app: categories, custodians and assets.

## Layout

- Tabs: Categorías / Custodios / Activos.
- Table per tab with an "Agregar" action.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AdminTemplate` | template | Frame and guard. |
| `PageHeader` | molecule | Title and "Agregar". |
| `Tabs` | primitive | Three catalogs. |
| `CatalogTable` | organism | Entries. |
| `DataTable` | primitive | Table. |
| `DropdownMenu` | primitive | Row actions: Editar, Eliminar. |
| `CatalogForm` | organism | Create and edit. |
| `Dialog` | primitive | Form container on desktop. |
| `Drawer` | primitive | Form container on mobile. |
| `ConfirmDialog` | molecule | Delete with impact count. |
| `AlertDialog` | primitive | Primitive. |
| `Button` | primitive | Actions. |
| `Toast` | primitive | Saved / deleted. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | Empty catalog. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../../components.md).

## Tokens used

- Standard surfaces and destructive tokens for delete.

Palette: [01](../../../01-color-palette.md) · Tailwind: [02](../../../02-tailwind-tokens.md).

## Data

- `GET`/`POST /api/v1/admin/catalogs/{kind}`
- `PATCH`/`DELETE /api/v1/admin/catalogs/{kind}/{id}`

## States

| State | Behavior |
|---|---|
| Delete in use | Server returns 409 with a usage count; dialog says "Está en uso en {n} registros" and offers no delete, or asks for confirmation if the server allows it. |
| Active tab | Mirrors the route: the tab links to `/admin/catalogs/[kind]`. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Catálogos |
| Tabs | Categorías · Custodios · Activos |
| Add | Agregar |
| In use | Está en uso en {n} registros. |

## Notes

- Decision pending: tabs on one page vs separate routes (map open question 4). Default here: tabs that deep-link to `[kind]`.
