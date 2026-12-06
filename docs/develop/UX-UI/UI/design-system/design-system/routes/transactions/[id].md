# `/transactions/[id]` — Detalle de movimiento

| | |
|---|---|
| Route | `/transactions/[id]` |
| File | `app/(app)/transactions/[id]/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DetailPageTemplate` |

## Purpose

View, edit or delete one movement.

## Layout

- Breadcrumb "Movimientos / Detalle".
- Edit form.
- Danger zone with delete.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DetailPageTemplate` | template | Frame. |
| `Breadcrumb` | primitive | Trail back to the list. |
| `PageHeader` | molecule | Title and delete action. |
| `TransactionForm` | organism | Edit mode. |
| `SourceBadge` | atom | Origin. |
| `StatusBadge` | atom | Pending / confirmed. |
| `FormActions` | molecule | Guardar cambios / Cancelar. |
| `ConfirmDialog` | molecule | Delete confirmation. |
| `AlertDialog` | primitive | Underlying primitive. |
| `Button` | primitive | Destructive "Eliminar". |
| `Skeleton` | primitive | Loading. |
| `Alert` | primitive | Server error. |
| `Toast` | primitive | Saved / deleted. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-destructive text-destructive-foreground` only on the final delete button inside the dialog
- `text-destructive-text` for the "Eliminar" trigger

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/transactions/{id}`
- `PATCH /api/v1/transactions/{id}`
- `DELETE /api/v1/transactions/{id}`

## States

| State | Behavior |
|---|---|
| Loading | Form-shaped skeleton. |
| Not found | Render `/404`. |
| Imported record | Amount and date are read-only; category and note stay editable, with a hint explaining why. |
| Deleting | Dialog button shows `Spinner`; on success navigate to the list with a toast. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Detalle de movimiento |
| Save | Guardar cambios |
| Delete | Eliminar |
| Dialog title | ¿Eliminar este movimiento? |
| Dialog body | Esta acción no se puede deshacer. |
| Deleted | Movimiento eliminado |
| Locked hint | Este movimiento viene de una importación. Solo puedes cambiar la categoría y la nota. |

## Notes

- Confirm dialog restates what will be deleted (amount, date) so it is not a blind confirmation.
