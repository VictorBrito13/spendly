# `/` — Panel

| | |
|---|---|
| Route | `/` |
| File | `app/(app)/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DashboardTemplate` |

## Purpose

Answer "how am I doing this month?" in one screen, and offer the fastest way to record something.

## Wireframe

**Mobile**

```text
┌────────────────────────────┐
│ Tally        ◀ Dic 2026 ▶  │  TopBar + MonthSelector
├────────────────────────────┤
│ Ahorro del mes             │
│ +$7,042.00        ▲ 12%    │  StatCard (hero)
├──────────────┬─────────────┤
│ Ingresos     │ Gastos      │  KpiGrid, 2 columns
│ $13,000.00   │ $5,958.00   │
├──────────────┼─────────────┤
│ Tasa ahorro  │ Líquido     │
│ 54.2%        │ $3,500.00   │
├──────────────┴─────────────┤
│ Ingresos vs gastos, 6 m    │  CashflowChart
│ ▇ ▅ ▇ ▃ ▇ ▅      [Tabla]   │
├────────────────────────────┤
│ Últimos movimientos        │  RecentMovements
│ Comida            −$145.00 │
│ Pasajes ida y v.   −$24.00 │
│ Ver todos                  │
├────────────────────────────┤
│ Panel Mov Inv Aná Más  (+) │  BottomTabBar + FAB
└────────────────────────────┘
```

**Desktop (≥ `lg`)**

```text
┌───────┬──────────────────────────────────────────────┐
│       │ Panel                      ◀ Dic 2026 ▶  ☺   │
│ Side  ├──────────────────────────────────────────────┤
│ bar   │ [Ahorro] [Ingresos] [Gastos] [Tasa] [Líquido]│  KpiGrid
│       ├───────────────────────────────┬──────────────┤
│       │ CashflowChart (8 cols)        │ Portfolio    │
│       │                               │ Summary (4)  │
│       ├───────────────────────────────┼──────────────┤
│       │ RecentMovements (6)           │ NetWorth (6) │
└───────┴───────────────────────────────┴──────────────┘
```

## Layout

- Header with `MonthSelector`.
- KPI grid (hero figure: savings of the month).
- Cashflow chart and portfolio summary.
- Recent movements and net worth.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DashboardTemplate` | template | Grid frame. |
| `PageHeader` | molecule | Title "Panel". |
| `KpiGrid` | organism | Ahorro, Ingresos, Gastos, Tasa de ahorro, Saldo líquido. |
| `StatCard` | molecule | Each figure; the savings card is larger. |
| `MoneyText` | atom | All amounts. |
| `TrendIndicator` | atom | Delta against the previous month. |
| `CashflowChart` | organism | Last 6 months, income vs real spending, surplus line. |
| `PortfolioSummary` | organism | Total value and asset-class split. |
| `NetWorthChart` | organism | Cumulative net worth. |
| `RecentMovements` | organism | Last 5 movements. |
| `TransactionRow` | molecule | Each row. |
| `Card` | primitive | Surface for chart and list blocks. |
| `Chart` | primitive | Chart container. |
| `Skeleton` | primitive | Per-card loading. |
| `EmptyState` | molecule | Month without data. |
| `ErrorState` | molecule | Failed load. |
| `Button` | primitive | "Ver todos", "Registrar movimiento". |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `bg-background` page, `bg-card` cards, `border-border` card edge (no shadow)
- `text-money-in`, `text-money-out`, `text-money-deficit` for amounts; `text-muted-foreground` for labels
- `--chart-1` income, `--chart-2` spending, `--foreground` surplus line
- `bg-fab text-fab-foreground` only on the shell's "+"

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET /api/v1/dashboard?month=YYYY-MM`

## States

| State | Behavior |
|---|---|
| Loading | Skeletons shaped like each card; never a blank screen. |
| Empty month | Cards show `—`; a single `EmptyState` below the KPIs: "Sin movimientos en este mes" + "Registrar movimiento". |
| Error | `ErrorState` replaces only the failed block; the rest renders. |
| Offline | Banner from the shell; last cached payload is not guaranteed in Phase 1. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Panel |
| Savings | Ahorro del mes |
| Income | Ingresos |
| Spending | Gastos |
| Rate | Tasa de ahorro |
| Liquid | Saldo líquido |
| Recent | Últimos movimientos |
| See all | Ver todos |
| Empty | Sin movimientos en este mes |
| Empty action | Registrar movimiento |

## Notes

- A negative savings figure uses `text-money-deficit`, a minus sign and a down icon (never color alone).
- Transfers are excluded from every figure on this page.
- Charts expose a "Tabla" toggle; the chart is never the only way to read the numbers.
