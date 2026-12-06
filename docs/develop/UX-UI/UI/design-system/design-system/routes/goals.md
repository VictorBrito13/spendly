# `/goals` — Metas

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/goals` |
| File | `app/(app)/goals/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V3 |
| Template | `ListPageTemplate` |

## Purpose

Savings goals with amount, date and progress.

## Layout

- Grid of goal cards.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `GoalCard` | organism | One per goal. |
| `Progress` | primitive | Progress. |
| `MoneyText` | atom | Amounts. |
| `Dialog` | primitive | Create/edit (desktop). |
| `Drawer` | primitive | Create/edit (mobile). |
| `Field` | primitive | Controls. |
| `AmountInput` | atom | Target. |
| `DatePicker` | primitive | Target date. |
| `Button` | primitive | Actions. |
| `EmptyState` | molecule | None yet. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `bg-fab`-family marigold is reserved; goals use `--chart-1` for progress

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET`/`POST /api/v1/goals`

## States

| State | Behavior |
|---|---|
| Reached | Badge "Lograda" with icon. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Metas |
| Reached | Lograda |

## Notes

- The forecast on `/insights` can feed a goal's projected date.
