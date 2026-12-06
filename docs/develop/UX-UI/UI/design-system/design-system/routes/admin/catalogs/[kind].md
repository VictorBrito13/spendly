# `/admin/catalogs/[kind]` — Catálogo

| | |
|---|---|
| Route | `/admin/catalogs/[kind]` |
| File | `app/(app)/admin/catalogs/[kind]/page.tsx` |
| Group | `(app)/admin` |
| Access | `super_admin` only |
| Phase | Phase 1 (MVP) |
| Template | `AdminTemplate` |

## Purpose

One catalog (`categories`, `custodians` or `assets`) with full CRUD. Deep-link target of the tabs.

## Layout

- Same table and form as `/admin/catalogs`, scoped to one kind.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AdminTemplate` | template | Frame and guard. |
| `PageHeader` | molecule | Title per kind and "Agregar". |
| `Breadcrumb` | primitive | Catálogos / {kind}. |
| `CatalogTable` | organism | Entries. |
| `DataTable` | primitive | Table. |
| `DropdownMenu` | primitive | Row actions. |
| `CatalogForm` | organism | Fields per kind. |
| `Dialog` | primitive | Desktop form. |
| `Drawer` | primitive | Mobile form. |
| `Field` | primitive | Controls. |
| `Input` | primitive | Name, symbol, decimals. |
| `Select` | primitive | Type. |
| `ConfirmDialog` | molecule | Delete with impact count. |
| `AlertDialog` | primitive | Primitive. |
| `Button` | primitive | Actions. |
| `Toast` | primitive | Feedback. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | Empty. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../../components.md).

## Tokens used

- Standard surfaces and destructive tokens.

Palette: [01](../../../01-color-palette.md) · Tailwind: [02](../../../02-tailwind-tokens.md).

## Data

- `GET`/`POST /api/v1/admin/catalogs/{kind}`
- `PATCH`/`DELETE …/{id}`

## States

| State | Behavior |
|---|---|
| Unknown kind | Render `/404`. |

## Copy (es-MX)

| Key | Text |
|---|---|
| categories | Categorías |
| custodians | Custodios |
| assets | Activos |

## Notes

- Fields per kind: categories → name, counts as real spending; custodians → name, type; assets → symbol, type, decimals.
