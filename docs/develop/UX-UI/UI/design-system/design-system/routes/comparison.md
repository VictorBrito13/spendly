# `/comparison` — Comparativa

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/comparison` |
| File | `app/(app)/comparison/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V3 |
| Template | `DashboardTemplate` |

## Purpose

Your figures against your age group and the Mexican average, with source and confidence.

## Layout

- Two tables: vs your age, vs national average.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DashboardTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `ComparisonTable` | organism | Rows with source and confidence. |
| `Table` | primitive | Markup. |
| `Badge` | primitive | Confidence: Alta / Media / Baja. |
| `Tooltip` | primitive | Source detail. |
| `TrendIndicator` | atom | Difference. |
| `Select` | primitive | Age range. |
| `Alert` | primitive | Household-vs-person caveat. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- Confidence badges are neutral (`bg-secondary`), not green/red, to avoid implying quality judgments.

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET /api/v1/comparison`

## States

| State | Behavior |
|---|---|
| Low confidence | Row shows a muted note. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Comparativa |
| Caveat | Muchas cifras miden hogares, no personas. La comparación es aproximada. |

## Notes

- Reference figures and sources come from the workbook's Dash-Comparativa tab.
