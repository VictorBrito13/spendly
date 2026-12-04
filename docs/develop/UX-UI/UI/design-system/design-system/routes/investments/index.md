# `/investments` — Inversiones

| | |
|---|---|
| Route | `/investments` |
| File | `app/(app)/investments/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DashboardTemplate` |

## Purpose

Show where the money is, how it performs and the recent operations.

## Wireframe

```text
Inversiones                                  [ Nueva operación ]
┌ Valor total ┐ ┌ PNL ───────┐ ┌ Rendimiento ┐ ┌ Líquido / volátil ┐
│ $50,744.39  │ │ −$3,239.52 │ │ −6.0 %      │ │ 51 % / 49 %       │
└─────────────┘ └────────────┘ └─────────────┘ └───────────────────┘
[ Pesos ████████ Stablecoins ███ Cripto █████ Oro ██ ]   AllocationBar
[ Posiciones | Operaciones ]            [ Por activo | Por custodio ]
┌────────┬───────────────┬────────────┬──────┐
│ Activo │ Cantidad      │ Valor MXN  │ %    │
│ MXN    │ 25,133.54     │ $25,133.54 │ 49.5 │
│ BTC    │ 0.00643065    │  $7,552.84 │ 14.9 │
└────────┴───────────────┴────────────┴──────┘
```

## Layout

- Header with "Nueva operación".
- Portfolio summary and allocation bar.
- Tabs: Posiciones / Operaciones.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DashboardTemplate` | template | Frame. |
| `PageHeader` | molecule | Title and primary action. |
| `Button` | primitive | Nueva operación. |
| `PortfolioSummary` | organism | KPIs + allocation. |
| `KpiGrid` | organism | Valor total, PNL, Rendimiento, Líquido vs volátil. |
| `StatCard` | molecule | Each KPI. |
| `TrendIndicator` | atom | PNL and return. |
| `MoneyText` | atom | Amounts. |
| `AllocationBar` | molecule | Split by Pesos, Stablecoins, Cripto, Oro. |
| `AllocationChart` | organism | Allocation over time (table view available). |
| `Chart` | primitive | Chart container. |
| `Tabs` | primitive | Posiciones / Operaciones. |
| `ToggleGroup` | primitive | Por activo / Por custodio. |
| `HoldingsTable` | organism | Positions. |
| `AssetSymbol` | atom | Ticker chips. |
| `OperationsList` | organism | Operations. |
| `DataTable` | primitive | Desktop tables. |
| `Badge` | primitive | "Sin asignar" warning marker. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | No operations yet. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `--chart-1` Pesos, `--chart-2` Stablecoins, `--chart-3` Cripto, `--chart-4` Oro (fixed by entity)
- `text-money-in` / `text-money-deficit` for PNL with sign and icon
- `bg-warning-subtle text-warning-text` for "Sin asignar"

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `GET /api/v1/investments/portfolio`
- `GET /api/v1/investments/operations?cursor`

## States

| State | Behavior |
|---|---|
| Loading | Skeleton KPIs and table. |
| Empty | "Aún no registras inversiones" + "Nueva operación". |
| Stale prices | Muted line "Precios de hace {n} min" next to the total. |
| Unassigned balance | Row "Sin asignar" with a warning badge; links to `/reconciliation` once it exists (V2). |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Inversiones |
| Total | Valor total |
| PNL | Ganancia o pérdida |
| Return | Rendimiento |
| Ratio | Líquido frente a volátil |
| Tabs | Posiciones · Operaciones |
| By | Por activo · Por custodio |
| Unassigned | Sin asignar |
| Empty | Aún no registras inversiones |

## Notes

- Asset-class colors are slots 1–4 in fixed order; individual assets are never colored.
- The table view toggle on charts is mandatory because several light slots are below 3:1 on white.
