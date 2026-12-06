# `/investments/[id]` — Detalle de operación

| | |
|---|---|
| Route | `/investments/[id]` |
| File | `app/(app)/investments/[id]/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DetailPageTemplate` |

## Purpose

View or edit one investment operation.

## Layout

- Breadcrumb "Inversiones / Detalle".
- Edit form.
- Delete action.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DetailPageTemplate` | template | Frame. |
| `Breadcrumb` | primitive | Trail. |
| `PageHeader` | molecule | Title. |
| `InvestmentOpForm` | organism | Edit mode. |
| `SourceBadge` | atom | Origin. |
| `FormActions` | molecule | Guardar cambios / Cancelar. |
| `ConfirmDialog` | molecule | Delete confirmation. |
| `AlertDialog` | primitive | Primitive. |
| `Button` | primitive | Destructive "Eliminar". |
| `Skeleton` | primitive | Loading. |
| `Alert` | primitive | Server error. |
| `Toast` | primitive | Saved / deleted. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- Same as `/transactions/[id]`.

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/investments/operations/{id}`
- `PATCH …/{id}`
- `DELETE …/{id}`

## States

| State | Behavior |
|---|---|
| Not found | Render `/404`. |
| Imported | Same read-only rule as movements. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Detalle de operación |
| Delete title | ¿Eliminar esta operación? |
| Delete body | Se recalcularán tus posiciones y tu ganancia o pérdida. |

## Notes

- The delete dialog states the consequence (recalculation), not only "are you sure".
