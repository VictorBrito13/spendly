# `/transactions` — Movimientos

| | |
|---|---|
| Route | `/transactions` |
| File | `app/(app)/transactions/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `ListPageTemplate` |

## Purpose

Find, filter and review every income, expense and transfer.

## Wireframe

```text
Movimientos                                    [ Nuevo movimiento ]
[ Buscar…        ] [ 1–31 dic ▾ ] [ Categoría ▾ ] [ Fuente ▾ ]
┌──────────┬────────────────┬─────────────┬──────────┬────────────┐
│ Fecha    │ Nota           │ Categoría   │ Fuente   │      Monto │
├──────────┼────────────────┼─────────────┼──────────┼────────────┤
│ 05/12    │ Comida         │ ● Necesario │ Manual   │   −$145.00 │
│ 05/12    │ Retiro Bitso   │ Transfer.   │ Bitso    │  $1,000.00 │
│ 03/12    │ Pago nómina    │ —           │ Manual   │ +$13,000.00│
└──────────┴────────────────┴─────────────┴──────────┴────────────┘
                          [ Cargar más ]
```

## Layout

- Header with the primary action.
- Filter bar.
- Results: table at `lg`, cards below.
- Cursor "Cargar más".

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title and "Nuevo movimiento". |
| `Button` | primitive | Primary action, "Cargar más". |
| `FilterBar` | molecule | Search, date range, category, source. |
| `InputGroup` | primitive | Search field with icon. |
| `DatePicker` | primitive | Range filter. |
| `Select` | primitive | Category and source. |
| `Sheet` | primitive | Mobile filters panel. |
| `TransactionList` | organism | Responsive results. |
| `DataTable` | primitive | Desktop table. |
| `Table` | primitive | Markup for the table. |
| `TransactionRow` | molecule | Mobile card. |
| `MoneyText` | atom | Amount. |
| `CategoryBadge` | atom | Category. |
| `SourceBadge` | atom | Origin. |
| `StatusBadge` | atom | Pending vs confirmed. |
| `Badge` | primitive | "Transferencia" marker. |
| `Skeleton` | primitive | Loading rows. |
| `EmptyState` | molecule | No data yet. |
| `ErrorState` | molecule | Failed load. |
| `Toast` | primitive | Feedback after create/delete coming from other pages. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-card` table surface, `border-border` row dividers
- `text-money-in` / `text-money-out` / `text-money-transfer` amounts
- `text-muted-foreground` secondary columns, `bg-accent` row hover

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/transactions?from&to&category&source&q&cursor`
- `GET /api/v1/catalogs/categories`

## States

| State | Behavior |
|---|---|
| Loading | 8 skeleton rows. |
| Empty (no data) | `EmptyState` with "Registrar movimiento". |
| Empty (filtered) | "Sin resultados" with "Limpiar filtros". |
| Error | `ErrorState` with retry. |
| Pending rows | `StatusBadge` "Pendiente" and a quiet banner "Hay {n} movimientos por categorizar". |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Movimientos |
| Primary action | Nuevo movimiento |
| Search | Buscar por nota |
| Load more | Cargar más |
| No results | Sin resultados |
| Clear | Limpiar filtros |
| Transfer | Transferencia |

## Notes

- Filters live in the URL so a filtered view can be shared and survives reload.
- Transfers are visually distinct and never counted as spending.
- Row (or card) is a single tap target to `/transactions/[id]`; no nested buttons inside it.
