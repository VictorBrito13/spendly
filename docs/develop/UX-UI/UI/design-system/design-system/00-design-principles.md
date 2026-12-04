# 00 · Design principles and shell

Status: **proposed** (2026-12-03). Visual rules for the app. Information architecture lives in
`docs/navigation-map.md`; tokens in [01](./01-color-palette.md) and [02](./02-tailwind-tokens.md).

## 1. The product in one line

A personal ledger a young saver opens daily on a phone: log something in seconds, then see how the
month is going. Everything else supports those two jobs.

## 2. Principles

1. **Fast to log, calm to read.** Recording a movement is the most frequent action, so it gets the one
   bold element (the marigold "+"). Everything else stays quiet.
2. **Numbers are the interface.** Amounts are large, tabular and aligned. Color supports them but is
   never the only signal.
3. **Spending is normal, deficits are news.** Red appears only for negative results.
4. **Every number is explainable.** Indicators carry their definition; charts have a table view.
5. **Mobile first, desktop richer.** Same content; desktop adds a sidebar, tables and side-by-side cards.
6. **Flat and bordered.** Cards sit on the page with a hairline border, no shadows. Only floating
   layers cast a shadow.
7. **Words are interface.** Spanish (Mexico), sentence case, active verbs, one name per action across a
   flow ("Guardar" produces "Movimiento guardado"). Errors say what happened and how to fix it. Empty
   states invite the next action.
8. **Accessible by default.** 4.5:1 text, 3:1 controls, visible focus, 44 px touch targets on mobile,
   reduced motion respected, keyboard reachable.

## 3. App shell

**Mobile (< `lg`)**

```text
┌────────────────────────────┐
│ Tally        ◀ Dic 2026 ▶  │  TopBar (h-header) + MonthSelector
├────────────────────────────┤
│                            │
│  page content (p-page)     │
│                            │
│                       (+)  │  QuickAddMenu, bg-fab
├────────────────────────────┤
│ Panel Mov Inv Aná  Más     │  BottomTabBar (h-tabbar + safe area)
└────────────────────────────┘
```

**Desktop (≥ `lg`)**

```text
┌───────────────┬──────────────────────────────────────────┐
│ Tally         │ Breadcrumb / title        ◀ Dic 2026 ▶  ☺│  TopBar
│               ├──────────────────────────────────────────┤
│ Finanzas      │                                          │
│  Panel        │   page content, max 80rem                │
│  Movimientos  │                                          │
│  Inversiones  │                                      (+) │
│  Análisis     │                                          │
│ Datos         │                                          │
│  Importar     │                                          │
│  …            │                                          │
│ Administración│  (super_admin only)                      │
│ Ajustes       │                                          │
└───────────────┴──────────────────────────────────────────┘
```

Shell components, present on every `(app)` route: `AppShellTemplate`, `AppSidebar`, `TopBar`,
`BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `SplashGate`,
`MonthSelector`, `UserMenu`, `ThemeToggle`. Route documents do not repeat them.

## 4. Layout patterns

| Pattern | Rule |
|---|---|
| Page gutter | `p-page` on mobile, `lg:p-6` on desktop |
| Section gap | `gap-6` |
| Card padding | `p-4` mobile, `p-6` desktop |
| Form width | single column, max `40rem` |
| Tables | `DataTable` at `lg` and above; cards (`TransactionRow`) below |
| Dashboards | 12-column grid at `lg`; 2-column KPI grid on mobile |
| Sticky actions | `FormActions` sticks above the tab bar on mobile |

## 5. State patterns (every page)

| State | Pattern |
|---|---|
| Loading | `Skeleton` shaped like the final content; never a blank screen |
| Empty | `EmptyState` with the primary action |
| Filtered empty | "Sin resultados" with "Limpiar filtros" |
| Error | `ErrorState` for the failed block only; the rest renders |
| Offline | Shell `OfflineBanner`; actions that need the network are disabled with a reason |
| Saving | Button shows `Spinner`; fields read-only |
| 403 / 404 | Dedicated pages, never a silent redirect |

## 6. Voice

- Sentence case, plain verbs: "Guardar", "Eliminar", "Confirmar importación".
- Errors: what happened and what to do. No apologies, no vague "Algo salió mal".
- Destructive confirmations restate what is affected ("¿Eliminar este movimiento?" with amount and date).
- Numbers and dates use `es-MX`; negative amounts use a true minus sign (−).

## 7. Open design questions

1. Date display: `dd/MM/yyyy` (proposed) vs the workbook's `m/d/yyyy`.
2. Whether `text-display` is used only on the Panel savings figure (proposed) or also on Inversiones.
3. Illustration: none proposed. Empty states use an icon and text.
