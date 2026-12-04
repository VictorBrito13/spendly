# Tally design system

Status: **proposed** (2026-12-03). Visual layer for the app described in `docs/navigation-map.md`
and `docs/use-cases-and-research.md`. The navigation map deferred visual design until a design
system exists; this is that system.

## What is here

```text
design-system/
  README.md                  this index, route table, open questions
  architecture.md            backend, API, data, sync, security, deployment (separate from the visual system)
  00-design-principles.md    direction, principles, app shell, state patterns, voice
  01-color-palette.md        palette, semantic roles, light/dark, charts, contrast audit
  02-tailwind-tokens.md      Tailwind v4 tokens, typography, spacing, shape, motion, recipes
  tokens.css                 the implementation of 01 and 02 (compiles with Tailwind v4)
  components.md              component catalog: shadcn primitives + custom atoms/molecules/organisms/templates
  routes/                    one document per route (the path is the document)
    login.md  register.md  index.md  offline.md  403.md  404.md  insights.md  ...
    transactions/{index,new,[id]}.md
    investments/{index,new,[id]}.md
    imports/{index,[id]}.md
    settings/{index,security}.md
    admin/{index,users}.md  admin/catalogs/{index,[kind]}.md
    integrations/…  reconciliation.md  recurring.md  exports.md  budgets.md  goals.md  comparison.md  capture.md
```

The route files mirror the Next.js route tree. `/` is `routes/index.md`. Each one lists
**which components the page needs** (with their layer and role), the tokens it relies on, the data
it loads, its states, its Spanish copy, and notes. The same components are defined once in
[components.md](./components.md).

## Route index (30 routes)

| Route | Page | Document | Access | Phase | Template | Components |
|---|---|---|---|---|---|---|
| `/login` | Iniciar sesión | [routes/login.md](./routes/login.md) | public | 1 | `AuthTemplate` | 9 |
| `/register` | Crear cuenta | [routes/register.md](./routes/register.md) | public | 1 | `AuthTemplate` | 9 |
| `/` | Panel | [routes/index.md](./routes/index.md) | user | 1 | `DashboardTemplate` | 17 |
| `/transactions` | Movimientos | [routes/transactions/index.md](./routes/transactions/index.md) | user | 1 | `ListPageTemplate` | 21 |
| `/transactions/new` | Nuevo movimiento | [routes/transactions/new.md](./routes/transactions/new.md) | user | 1 | `FormPageTemplate` | 14 |
| `/transactions/[id]` | Detalle de movimiento | [routes/transactions/[id].md](./routes/transactions/%5Bid%5D.md) | user | 1 | `DetailPageTemplate` | 13 |
| `/investments` | Inversiones | [routes/investments/index.md](./routes/investments/index.md) | user | 1 | `DashboardTemplate` | 21 |
| `/investments/new` | Nueva operación | [routes/investments/new.md](./routes/investments/new.md) | user | 1 | `FormPageTemplate` | 14 |
| `/investments/[id]` | Detalle de operación | [routes/investments/[id].md](./routes/investments/%5Bid%5D.md) | user | 1 | `DetailPageTemplate` | 12 |
| `/insights` | Análisis | [routes/insights.md](./routes/insights.md) | user | 1 | `DashboardTemplate` | 24 |
| `/imports` | Importar | [routes/imports/index.md](./routes/imports/index.md) | user | 1 | `ListPageTemplate` | 14 |
| `/imports/[id]` | Revisar importación | [routes/imports/[id].md](./routes/imports/%5Bid%5D.md) | user | 1 | `DetailPageTemplate` | 18 |
| `/settings` | Ajustes | [routes/settings/index.md](./routes/settings/index.md) | user | 1 | `SettingsTemplate` | 11 |
| `/settings/security` | Seguridad | [routes/settings/security.md](./routes/settings/security.md) | user | 1 | `SettingsTemplate` | 8 |
| `/admin` | Administración | [routes/admin/index.md](./routes/admin/index.md) | super_admin | 1 | `AdminTemplate` | 8 |
| `/admin/users` | Usuarios | [routes/admin/users.md](./routes/admin/users.md) | super_admin | 1 | `AdminTemplate` | 14 |
| `/admin/catalogs` | Catálogos | [routes/admin/catalogs/index.md](./routes/admin/catalogs/index.md) | super_admin | 1 | `AdminTemplate` | 16 |
| `/admin/catalogs/[kind]` | Catálogo | [routes/admin/catalogs/[kind].md](./routes/admin/catalogs/%5Bkind%5D.md) | super_admin | 1 | `AdminTemplate` | 19 |
| `/offline` | Sin conexión | [routes/offline.md](./routes/offline.md) | public | 1 | `ErrorPageTemplate` | 4 |
| `/403` | Acceso denegado | [routes/403.md](./routes/403.md) | public | 1 | `ErrorPageTemplate` | 3 |
| `/404` | No encontrado | [routes/404.md](./routes/404.md) | public | 1 | `ErrorPageTemplate` | 3 |
| `/integrations` | Conexiones | [routes/integrations/index.md](./routes/integrations/index.md) | user | 2 | `ListPageTemplate` | 10 |
| `/integrations/[source]` | Conexión | [routes/integrations/[source].md](./routes/integrations/%5Bsource%5D.md) | user | 2 | `DetailPageTemplate` | 16 |
| `/reconciliation` | Conciliación | [routes/reconciliation.md](./routes/reconciliation.md) | user | 2 | `ListPageTemplate` | 13 |
| `/recurring` | Recurrentes | [routes/recurring.md](./routes/recurring.md) | user | 2 | `ListPageTemplate` | 12 |
| `/exports` | Exportar | [routes/exports.md](./routes/exports.md) | user | 2 | `FormPageTemplate` | 10 |
| `/budgets` | Presupuestos | [routes/budgets.md](./routes/budgets.md) | user | 3 | `ListPageTemplate` | 11 |
| `/goals` | Metas | [routes/goals.md](./routes/goals.md) | user | 3 | `ListPageTemplate` | 12 |
| `/comparison` | Comparativa | [routes/comparison.md](./routes/comparison.md) | user | 3 | `DashboardTemplate` | 9 |
| `/capture` | Captura | [routes/capture.md](./routes/capture.md) | user | 3 | `FormPageTemplate` | 10 |

## Components needed by each page

Shell components (on every app route) are omitted here; see [00](./00-design-principles.md#3-app-shell).

- **`/login`** (Iniciar sesión): `AuthTemplate`, `Logo`, `LoginForm`, `Field`, `Input`, `PasswordField`, `Button`, `Spinner`, `Alert`
- **`/register`** (Crear cuenta): `AuthTemplate`, `Logo`, `RegisterForm`, `Field`, `Input`, `PasswordField`, `Button`, `Spinner`, `Alert`
- **`/`** (Panel): `DashboardTemplate`, `PageHeader`, `KpiGrid`, `StatCard`, `MoneyText`, `TrendIndicator`, `CashflowChart`, `PortfolioSummary`, `NetWorthChart`, `RecentMovements`, `TransactionRow`, `Card`, `Chart`, `Skeleton`, `EmptyState`, `ErrorState`, `Button`
- **`/transactions`** (Movimientos): `ListPageTemplate`, `PageHeader`, `Button`, `FilterBar`, `InputGroup`, `DatePicker`, `Select`, `Sheet`, `TransactionList`, `DataTable`, `Table`, `TransactionRow`, `MoneyText`, `CategoryBadge`, `SourceBadge`, `StatusBadge`, `Badge`, `Skeleton`, `EmptyState`, `ErrorState`, `Toast`
- **`/transactions/new`** (Nuevo movimiento): `FormPageTemplate`, `PageHeader`, `TransactionForm`, `ToggleGroup`, `Field`, `Label`, `AmountInput`, `DatePicker`, `Select`, `Textarea`, `SourceBadge`, `FormActions`, `Alert`, `Toast`
- **`/transactions/[id]`** (Detalle de movimiento): `DetailPageTemplate`, `Breadcrumb`, `PageHeader`, `TransactionForm`, `SourceBadge`, `StatusBadge`, `FormActions`, `ConfirmDialog`, `AlertDialog`, `Button`, `Skeleton`, `Alert`, `Toast`
- **`/investments`** (Inversiones): `DashboardTemplate`, `PageHeader`, `Button`, `PortfolioSummary`, `KpiGrid`, `StatCard`, `TrendIndicator`, `MoneyText`, `AllocationBar`, `AllocationChart`, `Chart`, `Tabs`, `ToggleGroup`, `HoldingsTable`, `AssetSymbol`, `OperationsList`, `DataTable`, `Badge`, `Skeleton`, `EmptyState`, `ErrorState`
- **`/investments/new`** (Nueva operación): `FormPageTemplate`, `PageHeader`, `InvestmentOpForm`, `ToggleGroup`, `Field`, `Combobox`, `Input`, `AmountInput`, `DatePicker`, `Select`, `Textarea`, `FormActions`, `Alert`, `Toast`
- **`/investments/[id]`** (Detalle de operación): `DetailPageTemplate`, `Breadcrumb`, `PageHeader`, `InvestmentOpForm`, `SourceBadge`, `FormActions`, `ConfirmDialog`, `AlertDialog`, `Button`, `Skeleton`, `Alert`, `Toast`
- **`/insights`** (Análisis): `DashboardTemplate`, `PageHeader`, `Tabs`, `ToggleGroup`, `SavingsTable`, `DataTable`, `CashflowChart`, `NetWorthChart`, `Chart`, `KpiGrid`, `StatCard`, `FormulaHelp`, `ForecastParamsForm`, `ParameterField`, `Slider`, `ForecastChart`, `ScenarioTable`, `Button`, `Card`, `MoneyText`, `TrendIndicator`, `Skeleton`, `EmptyState`, `ErrorState`
- **`/imports`** (Importar): `ListPageTemplate`, `PageHeader`, `ImportUploader`, `FileDropzone`, `Card`, `ImportHistoryList`, `DataTable`, `StatusBadge`, `Button`, `Spinner`, `Alert`, `Skeleton`, `EmptyState`, `ErrorState`
- **`/imports/[id]`** (Revisar importación): `DetailPageTemplate`, `Breadcrumb`, `PageHeader`, `ImportSummary`, `KpiGrid`, `StatCard`, `ImportReviewTable`, `DataTable`, `Checkbox`, `Select`, `StatusBadge`, `Button`, `ConfirmDialog`, `AlertDialog`, `Progress`, `Alert`, `Skeleton`, `Toast`
- **`/settings`** (Ajustes): `SettingsTemplate`, `PageHeader`, `SettingsList`, `Avatar`, `Card`, `Field`, `Select`, `ToggleGroup`, `Button`, `Toast`, `Skeleton`
- **`/settings/security`** (Seguridad): `SettingsTemplate`, `Breadcrumb`, `PageHeader`, `PasswordForm`, `PasswordField`, `FormActions`, `Alert`, `Spinner`
- **`/admin`** (Administración): `AdminTemplate`, `PageHeader`, `KpiGrid`, `StatCard`, `Card`, `Button`, `Skeleton`, `ErrorState`
- **`/admin/users`** (Usuarios): `AdminTemplate`, `PageHeader`, `UsersTable`, `DataTable`, `Badge`, `Select`, `Switch`, `ConfirmDialog`, `AlertDialog`, `Tooltip`, `Alert`, `Toast`, `Skeleton`, `ErrorState`
- **`/admin/catalogs`** (Catálogos): `AdminTemplate`, `PageHeader`, `Tabs`, `CatalogTable`, `DataTable`, `DropdownMenu`, `CatalogForm`, `Dialog`, `Drawer`, `ConfirmDialog`, `AlertDialog`, `Button`, `Toast`, `Skeleton`, `EmptyState`, `ErrorState`
- **`/admin/catalogs/[kind]`** (Catálogo): `AdminTemplate`, `PageHeader`, `Breadcrumb`, `CatalogTable`, `DataTable`, `DropdownMenu`, `CatalogForm`, `Dialog`, `Drawer`, `Field`, `Input`, `Select`, `ConfirmDialog`, `AlertDialog`, `Button`, `Toast`, `Skeleton`, `EmptyState`, `ErrorState`
- **`/offline`** (Sin conexión): `ErrorPageTemplate`, `Empty`, `Button`, `Logo`
- **`/403`** (Acceso denegado): `ErrorPageTemplate`, `Empty`, `Button`
- **`/404`** (No encontrado): `ErrorPageTemplate`, `Empty`, `Button`
- **`/integrations`** (Conexiones): `ListPageTemplate`, `PageHeader`, `SourceCard`, `SyncStatus`, `StatusBadge`, `Button`, `Skeleton`, `EmptyState`, `Alert`, `Toast`
- **`/integrations/[source]`** (Conexión): `DetailPageTemplate`, `Breadcrumb`, `PageHeader`, `SecretField`, `Field`, `Input`, `Switch`, `SyncStatus`, `SyncRunList`, `DataTable`, `StatusBadge`, `FormActions`, `ConfirmDialog`, `AlertDialog`, `Alert`, `Button`
- **`/reconciliation`** (Conciliación): `ListPageTemplate`, `PageHeader`, `ReconciliationTable`, `DataTable`, `MoneyText`, `TrendIndicator`, `AmountInput`, `AdjustmentForm`, `Dialog`, `Drawer`, `Button`, `Skeleton`, `EmptyState`
- **`/recurring`** (Recurrentes): `ListPageTemplate`, `PageHeader`, `RecurringList`, `DataTable`, `Switch`, `RecurringForm`, `Dialog`, `Drawer`, `MoneyText`, `Button`, `Skeleton`, `EmptyState`
- **`/exports`** (Exportar): `FormPageTemplate`, `PageHeader`, `ExportForm`, `Select`, `DatePicker`, `PasswordField`, `FormActions`, `Progress`, `Alert`, `Toast`
- **`/budgets`** (Presupuestos): `ListPageTemplate`, `PageHeader`, `BudgetCard`, `Progress`, `MoneyText`, `Dialog`, `Drawer`, `Field`, `AmountInput`, `Button`, `EmptyState`
- **`/goals`** (Metas): `ListPageTemplate`, `PageHeader`, `GoalCard`, `Progress`, `MoneyText`, `Dialog`, `Drawer`, `Field`, `AmountInput`, `DatePicker`, `Button`, `EmptyState`
- **`/comparison`** (Comparativa): `DashboardTemplate`, `PageHeader`, `ComparisonTable`, `Table`, `Badge`, `Tooltip`, `TrendIndicator`, `Select`, `Alert`
- **`/capture`** (Captura): `FormPageTemplate`, `PageHeader`, `CaptureUploader`, `FileDropzone`, `Spinner`, `CaptureReview`, `Field`, `FormActions`, `Alert`, `Toast`

## Build order (vertical slices, Phase 1)

1. **Foundation:** `tokens.css`, fonts, shadcn primitives, `MoneyText`, `Field`/form kit, `AppShellTemplate`, `AuthTemplate`.
2. **Auth:** `/login`, `/register`, `SplashGate`, session expiry, `/403`, `/404`, `/offline`.
3. **Movimientos:** list, new, detail (`TransactionList`, `TransactionForm`, `ConfirmDialog`).
4. **Panel:** `KpiGrid`, `CashflowChart`, `RecentMovements`.
5. **Inversiones:** `PortfolioSummary`, `HoldingsTable`, `InvestmentOpForm`.
6. **Análisis:** `SavingsTable`, `KpiGrid` + `FormulaHelp`, `ForecastParamsForm`, `ForecastChart`.
7. **Importar:** `ImportUploader`, `ImportReviewTable`.
8. **Ajustes and Administración:** `SettingsList`, `PasswordForm`, `UsersTable`, `CatalogTable`.

## Open questions

1. **Palette:** none was provided, so "Libreta" (ink, cobalt, marigold) is a proposal. Replacing it is a one-file change ([01](./01-color-palette.md#swapping-the-palette)).
2. **Transfers:** a transfer needs two custodians (from, to) but the draft data model has one `custodian_id`. Choose one row with a counterpart custodian, or two linked rows. Affects `TransactionForm`, `/transactions` and reconciliation.
3. **Fiat currency of investment amounts:** `/investments/new` assumes the "Monto Fiat" column is MXN. Confirm.
4. **`/offline` location:** the navigation map's route table says public; the suggested tree puts it under `(app)` (behind the auth guard). These docs place it at the top level.
5. **403 route name:** `/403` (route table) vs `forbidden/page.tsx` (tree).
6. **Offline writes:** Phase 1 shows the offline banner and fallback only (as in the map); the use-case doc listed offline entry as MVP. Reconcile.
7. **Month selector scope:** global in the shell (map default). Pages list it as inherited.
8. **Date format:** `dd/MM/yyyy` proposed.
9. **Typeface:** IBM Plex Sans proposed; confirm or replace.
10. **Dark mode in Phase 1:** specified here; it can be deferred without changing any component.

## Assumptions and what was not checked

- `docs/develop/project/roadmap.md`, `docs/auth.md` and `docs/development-standard.md` were not available. The folder layout and Atomic Design mapping follow what the navigation map says about them.
- Tailwind v4 and the current shadcn/ui component list were checked against their public docs on 2026-12-03. The repo's installed versions were not.
- Nothing was rendered in a browser. Contrast and token generation were verified by code (see [02 §12](./02-tailwind-tokens.md#12-verification-performed)).

## Verification of this document set

- Every component named in a route document exists in the catalog: **yes**.
- Every catalog component is used by at least one route, directly or through another component: **yes**.
- `tokens.css` compiled with Tailwind CSS 4.3.5; all documented utilities were generated.
- 0 contrast failures across the documented pairs in light and dark.
