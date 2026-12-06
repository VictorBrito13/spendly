# `/recurring` — Recurrentes

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/recurring` |
| File | `app/(app)/recurring/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V2 |
| Template | `ListPageTemplate` |

## Purpose

Recurring expenses and subscriptions with reminders.

## Layout

- List with next due date.
- Create/edit dialog.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title and "Agregar". |
| `RecurringList` | organism | List. |
| `DataTable` | primitive | Table. |
| `Switch` | primitive | Reminder on/off. |
| `RecurringForm` | organism | Create/edit. |
| `Dialog` | primitive | Desktop container. |
| `Drawer` | primitive | Mobile container. |
| `MoneyText` | atom | Amounts. |
| `Button` | primitive | Actions. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | None yet. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- Standard surfaces.

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET`/`POST /api/v1/recurring`
- `PATCH`/`DELETE /api/v1/recurring/{id}`

## States

| State | Behavior |
|---|---|
| Due soon | Badge "Vence en {n} días". |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Recurrentes |
| Empty | Aún no tienes gastos recurrentes. |

## Notes

- Reminders use Web Push; on iOS this needs the app installed to the home screen.
