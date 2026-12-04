# `/budgets` — Presupuestos

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/budgets` |
| File | `app/(app)/budgets/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V3 |
| Template | `ListPageTemplate` |

## Purpose

Per-category limits with progress through the month.

## Layout

- Grid of budget cards.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `BudgetCard` | organism | One per category. |
| `Progress` | primitive | Spent vs limit. |
| `MoneyText` | atom | Amounts. |
| `Dialog` | primitive | Edit limit (desktop). |
| `Drawer` | primitive | Edit limit (mobile). |
| `Field` | primitive | Limit field. |
| `AmountInput` | atom | Limit. |
| `Button` | primitive | Actions. |
| `EmptyState` | molecule | None yet. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `--status-warning` / `--status-critical` for progress thresholds, always with an icon and label

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET`/`POST /api/v1/budgets`

## States

| State | Behavior |
|---|---|
| Over limit | Progress turns critical with text "Te pasaste por {monto}". |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Presupuestos |
| Over | Te pasaste por {monto} |

## Notes

- Progress bars use text values next to the bar so state is never color alone.
