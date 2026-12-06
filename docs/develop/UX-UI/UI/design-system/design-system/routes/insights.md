# `/insights` — Análisis

| | |
|---|---|
| Route | `/insights` |
| File | `app/(app)/insights/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `DashboardTemplate` |

## Purpose

Savings history, the workbook's indicators and the forecast, with every number explainable.

## Wireframe

```text
Análisis
[ Ahorro | Indicadores | Pronóstico ]            ← Tabs, ?tab=forecast

Pronóstico
┌ Parámetros ───────────────┐ ┌ Proyección a 12 meses ─────────────┐
│ Ahorro mensual    [7,500] │ │ Plan ───────────────╱              │
│ Recorte conserv.  [10 %]  │ │ Histórico ────────╱                │
│ Cambio anual vol. [0 %]   │ │ Conservador ────╱      [Gráfica|Tabla]
│ Rend. pesos y est.[0 %]   │ └────────────────────────────────────┘
│ [ Restablecer ]           │ ┌ Resumen ───────────────────────────┐
└───────────────────────────┘ │ Escenario │ 6 meses │ 12 meses     │
                              └────────────────────────────────────┘
```

## Layout

- Tabs in one route (`?tab=savings|kpis|forecast`).
- Ahorro: table + chart. Indicadores: KPI grid with definitions. Pronóstico: parameters + chart + summary.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `DashboardTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `Tabs` | primitive | Ahorro / Indicadores / Pronóstico. |
| `ToggleGroup` | primitive | Range 6 / 12 months; chart vs table view. |
| `SavingsTable` | organism | Monthly table (Ahorro). |
| `DataTable` | primitive | Underlying table. |
| `CashflowChart` | organism | Income vs spending with surplus (Ahorro). |
| `NetWorthChart` | organism | Net worth line (Ahorro). |
| `Chart` | primitive | Container. |
| `KpiGrid` | organism | Indicators (Indicadores). |
| `StatCard` | molecule | One indicator. |
| `FormulaHelp` | molecule | Definition next to each indicator. |
| `ForecastParamsForm` | organism | Four parameters (Pronóstico). |
| `ParameterField` | molecule | Slider + number. |
| `Slider` | primitive | Inside `ParameterField`. |
| `ForecastChart` | organism | Plan / Histórico / Conservador. |
| `ScenarioTable` | organism | Summary at 6 and 12 months. |
| `Button` | primitive | "Restablecer". |
| `Card` | primitive | Surfaces. |
| `MoneyText` | atom | Amounts. |
| `TrendIndicator` | atom | Deltas. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | Not enough history. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `--chart-1/2/3` scenarios (with distinct dash patterns), `--foreground` for surplus line
- `text-primary` for editable parameter values (the workbook's "blue text = editable" convention, kept)
- `bg-card` surfaces, `border-border` edges

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `GET /api/v1/insights/savings?from&to`
- `GET /api/v1/insights/kpis`
- `GET /api/v1/insights/forecast`
- `GET`/`PUT /api/v1/insights/forecast-params`

## States

| State | Behavior |
|---|---|
| Loading | Per-tab skeletons. |
| Not enough history | "Necesitas al menos 3 meses de datos para este indicador." |
| Saving parameters | Debounced `PUT`; chart updates optimistically; failure shows a toast and restores the previous value. |
| Error | `ErrorState` per block. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Análisis |
| Tabs | Ahorro · Indicadores · Pronóstico |
| Range | 6 meses · 12 meses |
| View | Gráfica · Tabla |
| Reset | Restablecer |
| Scenarios | Plan · Histórico · Conservador |
| Not enough | Necesitas al menos 3 meses de datos para este indicador. |

## Notes

- Each indicator shows its definition in `FormulaHelp` (popover on desktop, sheet on mobile).
- Active tab and range live in the URL.
- Scenario lines are labeled directly at their end points, plus a legend.
