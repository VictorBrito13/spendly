# `/reconciliation` — Conciliación

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/reconciliation` |
| File | `app/(app)/reconciliation/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V2 |
| Template | `ListPageTemplate` |

## Purpose

Compare calculated vs real balances per custodian and create explicit adjustments.

## Layout

- Table by custodian and asset.
- Adjustment dialog.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `ReconciliationTable` | organism | Calculated vs real. |
| `DataTable` | primitive | Table. |
| `MoneyText` | atom | Amounts. |
| `TrendIndicator` | atom | Difference. |
| `AmountInput` | atom | Real balance. |
| `AdjustmentForm` | organism | Create adjustment. |
| `Dialog` | primitive | Desktop container. |
| `Drawer` | primitive | Mobile container. |
| `Button` | primitive | Ajustar. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | Everything matches. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `text-money-deficit` for negative differences with sign and icon
- `bg-warning-subtle` for unassigned rows

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET /api/v1/reconciliation`
- `POST /api/v1/reconciliation/adjustments`

## States

| State | Behavior |
|---|---|
| All matched | "Todo cuadra" with the date of the last check. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Conciliación |
| Matched | Todo cuadra |
| Adjust | Ajustar |

## Notes

- Replaces the workbook's "Ajuste de conciliación" and "Sin asignar" columns.
