# `/imports/[id]` — Revisar importación

| | |
|---|---|
| Route | `/imports/[id]` |
| File | `app/(app)/imports/[id]/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DetailPageTemplate` |

## Purpose

Preview parsed rows, spot duplicates and invalid rows, set categories in bulk, then confirm.

## Wireframe

```text
◀ Importaciones / Revisar                [ Descartar ] [ Confirmar ]
 Nuevas 128 · Duplicadas 6 · Inválidas 2
 [ Categoría ▾ ] [ Aplicar a las seleccionadas ]
 ☐  Estado     Fecha    Nota           Monto      Categoría
 ☐  ● Nueva    05/08    Comida         −$145.00   [ Necesario ▾ ]
 ☐  ○ Duplicada 05/08   Pasajes        −$24.00    —
 ☐  ✕ Inválida  —       (monto vacío)  —          —
```

## Layout

- Breadcrumb "Importaciones / Revisar".
- Summary counts.
- Bulk toolbar.
- Review table.
- Sticky confirm bar on mobile.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DetailPageTemplate` | template | Frame. |
| `Breadcrumb` | primitive | Trail. |
| `PageHeader` | molecule | Title and primary actions. |
| `ImportSummary` | organism | Counts and totals. |
| `KpiGrid` | organism | Nuevas, Duplicadas, Inválidas. |
| `StatCard` | molecule | Each count. |
| `ImportReviewTable` | organism | Rows. |
| `DataTable` | primitive | Table. |
| `Checkbox` | primitive | Row selection. |
| `Select` | primitive | Per-row and bulk category. |
| `StatusBadge` | atom | Nueva / Duplicada / Inválida. |
| `Button` | primitive | Aplicar, Confirmar, Descartar. |
| `ConfirmDialog` | molecule | Confirm and discard. |
| `AlertDialog` | primitive | Primitive. |
| `Progress` | primitive | Confirming. |
| `Alert` | primitive | Rejected rows after confirm. |
| `Skeleton` | primitive | Loading. |
| `Toast` | primitive | Result. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-success-subtle text-success-text` for "Nueva", `bg-warning-subtle text-warning-text` for "Duplicada", `bg-destructive-subtle text-destructive-text` for "Inválida"
- Rows are never tinted; only the badge carries state

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/imports/{id}`
- `PATCH /api/v1/imports/{id}/rows`
- `POST /api/v1/imports/{id}/confirm`
- `DELETE /api/v1/imports/{id}`

## States

| State | Behavior |
|---|---|
| Loading | Table skeleton. |
| No valid rows | Confirm disabled; explanatory alert. |
| Confirming | `Progress`; actions disabled. |
| Confirmed | Totals screen with rejected rows listed; link to `/transactions`. |
| Already confirmed | Read-only; actions hidden (confirm is idempotent). |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Revisar importación |
| New | Nuevas |
| Duplicate | Duplicadas |
| Invalid | Inválidas |
| Apply | Aplicar a las seleccionadas |
| Confirm | Confirmar importación |
| Discard | Descartar |
| Confirm dialog | Se agregarán {n} movimientos. Las filas duplicadas e inválidas no se importan. |

## Notes

- Duplicates are excluded by default but can be forced in with a per-row checkbox.
- Confirm button shows the exact number of rows to be added.
