# Component catalog

Status: **proposed** (2026-12-03). The single registry every route document points to. Each component is defined once here; route documents say where it is used.

Layers follow Atomic Design as in `docs/development-standard.md` **(assumption: not read)**. shadcn/ui output is the **primitive** layer beneath atoms.

## Directory layout (proposal)

```text
apps/frontend/src/
  components/
    ui/          # shadcn output (primitives). Edited only to apply tokens.
    atoms/
    molecules/
    organisms/
    templates/
  features/<feature>/{domain,api,ui}/   # compose the layers above
  styles/tokens.css
  app/                                  # route files, see routes/
```

## Install every primitive in one command

```bash
npx shadcn@latest add alert alert-dialog avatar badge breadcrumb button calendar card chart checkbox combobox dialog drawer dropdown-menu empty field input input-group label popover progress select separator sheet sidebar skeleton slider sonner spinner switch table tabs textarea toggle-group tooltip
```

Names follow the shadcn docs (73 components listed on 2026-12-03). The docs list "Toast"; the CLI package for it is Sonner. A field-level form layout is `Field` (there is no separate `Form` page in the list); pair it with `react-hook-form` and `zod`. `Chart` is Recharts-based; confirm at install.

## shadcn/ui primitives

| Component | Origin | Built from / install | Purpose | Used by |
|---|---|---|---|---|
| `Alert` | shadcn | `npx shadcn@latest add alert` | Inline notice. Variants map to `info`, `success`, `warning`, `destructive` tokens. | 27 routes |
| `AlertDialog` | shadcn | `npx shadcn@latest add alert-dialog` | Blocking confirmation (delete, role change, deactivate). | 24 routes |
| `Avatar` | shadcn | `npx shadcn@latest add avatar` | User initials in the user menu and settings. | 21 routes |
| `Badge` | shadcn | `npx shadcn@latest add badge` | Small status or type label. | 12 routes |
| `Breadcrumb` | shadcn | `npx shadcn@latest add breadcrumb` | Trail on detail pages ("Movimientos / Detalle"). | 22 routes |
| `Button` | shadcn | `npx shadcn@latest add button` | All actions. Variants: default, secondary, outline, ghost, link, destructive. | 30 routes |
| `Calendar` | shadcn | `npx shadcn@latest add calendar` | Date grid used inside date pickers. | 21 routes |
| `Card` | shadcn | `npx shadcn@latest add card` | Grouping surface. Flat, with a border; no shadow. | 11 routes |
| `Chart` | shadcn | `npx shadcn@latest add chart` | Chart container and tooltip theming (Recharts-based; confirm at install). | `/`, `/investments`, `/insights` |
| `Checkbox` | shadcn | `npx shadcn@latest add checkbox` | Row selection in the import review. | `/imports/[id]` |
| `Combobox` | shadcn | `npx shadcn@latest add combobox` | Searchable select for assets. | `/investments/new`, `/investments/[id]` |
| `DatePicker` | pattern | `Popover` + `Calendar` | Single date and date-range selection. | 13 routes |
| `DataTable` | pattern | `Table` + TanStack Table | Sortable, filterable table (≥ `lg`). Below `lg` it renders as cards. | 11 routes |
| `Dialog` | shadcn | `npx shadcn@latest add dialog` | Modal forms on desktop (catalog entries, adjustments). | `/admin/catalogs`, `/admin/catalogs/[kind]`, `/reconciliation`, `/recurring`, `/budgets`, `/goals` |
| `Drawer` | shadcn | `npx shadcn@latest add drawer` | Bottom sheet for the same forms on mobile. | 23 routes |
| `DropdownMenu` | shadcn | `npx shadcn@latest add dropdown-menu` | User menu, row actions, desktop quick-add. | 23 routes |
| `Empty` | shadcn | `npx shadcn@latest add empty` | Empty-state layout (icon, title, description, action). | 15 routes |
| `Field` | shadcn | `npx shadcn@latest add field` | Label + control + hint + error layout for every form field. | 18 routes |
| `Input` | shadcn | `npx shadcn@latest add input` | Text, email and numeric inputs. 16 px text on mobile to avoid iOS zoom. | 15 routes |
| `InputGroup` | shadcn | `npx shadcn@latest add input-group` | Input with prefix or suffix (currency, search icon). | 16 routes |
| `Label` | shadcn | `npx shadcn@latest add label` | Accessible field label. | `/transactions/new` |
| `Popover` | shadcn | `npx shadcn@latest add popover` | Floating panels: date pickers, filters, formula help. | 21 routes |
| `Progress` | shadcn | `npx shadcn@latest add progress` | Budget and goal progress; import confirmation progress. | `/imports/[id]`, `/exports`, `/budgets`, `/goals` |
| `Select` | shadcn | `npx shadcn@latest add select` | Closed-list choice (category, custodian, role, source). | 19 routes |
| `Separator` | shadcn | `npx shadcn@latest add separator` | Hairline divider. | `/settings` |
| `Sheet` | shadcn | `npx shadcn@latest add sheet` | Side or bottom panel: "Más" menu, mobile filters. | 8 routes |
| `Sidebar` | shadcn | `npx shadcn@latest add sidebar` | Desktop navigation container with groups and collapse. | 21 routes |
| `Skeleton` | shadcn | `npx shadcn@latest add skeleton` | Loading placeholder shaped like the final content. | 16 routes |
| `Slider` | shadcn | `npx shadcn@latest add slider` | Forecast parameters. | `/insights` |
| `Spinner` | shadcn | `npx shadcn@latest add spinner` | Inline busy indicator inside buttons. | 23 routes |
| `Switch` | shadcn | `npx shadcn@latest add switch` | On/off settings (active user, reminders). | `/admin/users`, `/integrations/[source]`, `/recurring` |
| `Table` | shadcn | `npx shadcn@latest add table` | Semantic table markup used by `DataTable`. | 12 routes |
| `Tabs` | shadcn | `npx shadcn@latest add tabs` | Same-route sections (Análisis, Catálogos, Inversiones). | `/investments`, `/insights`, `/admin/catalogs` |
| `Textarea` | shadcn | `npx shadcn@latest add textarea` | Notes. | `/transactions/new`, `/transactions/[id]`, `/investments/new`, `/reconciliation`, `/capture` |
| `Toast` | shadcn | `npx shadcn@latest add sonner` | Transient feedback (the shadcn docs list "Toast"; the CLI package is Sonner). | 13 routes |
| `ToggleGroup` | shadcn | `npx shadcn@latest add toggle-group` | Segmented controls (movement type, range, view mode, theme). | 21 routes |
| `Tooltip` | shadcn | `npx shadcn@latest add tooltip` | Short hints on icon buttons and chart marks. | `/admin/users`, `/comparison` |

## Atoms

| Component | Origin | Built from / install | Purpose | Used by |
|---|---|---|---|---|
| `Logo` | custom | SVG wordmark | Spendly wordmark; ink on light, paper on dark. | `/login`, `/register`, `/offline` |
| `MoneyText` | custom | `<span>` + `Intl.NumberFormat("es-MX")` | The only way to render an amount. Applies sign, tabular figures and the money color role. | 11 routes |
| `AmountInput` | custom | `InputGroup` + `Input` | Decimal input with currency suffix, `inputmode="decimal"`, es-MX parsing. | 9 routes |
| `CategoryBadge` | custom | `Badge` | Category label with its chart slot as a dot (never a full colored fill). | `/`, `/transactions`, `/investments` |
| `StatusBadge` | custom | `Badge` | Pending, confirmed, new, duplicate, invalid, ok, failed. Always icon + label. | `/transactions`, `/transactions/[id]`, `/imports`, `/imports/[id]`, `/integrations`, `/integrations/[source]` |
| `SourceBadge` | custom | `Badge` | Origin of a record: Manual, Importado, Mercado Pago, Bitso, Cadena. | `/`, `/transactions`, `/transactions/new`, `/transactions/[id]`, `/investments`, `/investments/[id]` |
| `TrendIndicator` | custom | icon + `MoneyText` | Up/down/flat delta with sign and icon; color is never the only cue. | 7 routes |
| `AssetSymbol` | custom | text chip | Asset ticker chip (BTC, USDC, MXN). Neutral; no brand logos. | `/investments` |

## Molecules

| Component | Origin | Built from / install | Purpose | Used by |
|---|---|---|---|---|
| `PageHeader` | custom | title + actions slot | Page title, optional description and primary action. | 25 routes |
| `MonthSelector` | custom | `Button` + `Popover` + `Calendar` | Previous / next month and a month picker. State lives in the URL (`?month=YYYY-MM`). | every app route (shell) |
| `FilterBar` | custom | `InputGroup`, `Select`, `DatePicker`, `Sheet` | Search, date range, category and source filters. Inline on desktop, inside a `Sheet` on mobile. | 7 routes |
| `StatCard` | custom | `Card` + `MoneyText` + `TrendIndicator` | One headline figure with label and optional delta. | `/`, `/investments`, `/insights`, `/imports/[id]`, `/admin` |
| `TransactionRow` | custom | `MoneyText`, `CategoryBadge`, `SourceBadge` | Mobile card and recent-movement row. | `/`, `/transactions`, `/investments` |
| `AllocationBar` | custom | stacked bar (SVG) | Portfolio split by asset class with direct labels. | `/`, `/investments` |
| `FormulaHelp` | custom | `Popover` / `Sheet` | Shows the definition of an indicator next to its number. | `/insights` |
| `ConfirmDialog` | custom | `AlertDialog` | Standard confirmation with a specific verb ("Eliminar", not "Aceptar"). | 7 routes |
| `FormActions` | custom | `Button` row | Primary + secondary actions; sticky on mobile above the keyboard and tab bar. | 13 routes |
| `PasswordField` | custom | `Field` + `InputGroup` + `Button` | Password input with a show/hide toggle and a length hint. | `/login`, `/register`, `/settings/security`, `/exports` |
| `EmptyState` | custom | `Empty` + `Button` | Purposeful empty state with the primary action. | 12 routes |
| `ErrorState` | custom | `Alert` + `Button` | Failed load with a retry action. | 9 routes |
| `UserMenu` | custom | `DropdownMenu` + `Avatar` | Profile, security, theme, sign out. | every app route (shell) |
| `ThemeToggle` | custom | `ToggleGroup` | Claro / Oscuro / Sistema. | every app route (shell) |
| `ParameterField` | custom | `Slider` + `Input` + `Field` | A numeric parameter editable by slider or by typing. | `/insights` |
| `FileDropzone` | custom | `Card` + hidden file input | Drag-and-drop or tap-to-choose upload area. | `/imports`, `/capture` |
| `SecretField` | custom | `Field` + `Input` | Write-only credential input; never shows a stored value. | `/integrations/[source]` |
| `SyncStatus` | custom | `StatusBadge` + text | Last sync time and result. | `/integrations`, `/integrations/[source]` |

## Organisms

| Component | Origin | Built from / install | Purpose | Used by |
|---|---|---|---|---|
| `SplashGate` | custom | full-screen `Spinner` | Shown while `/auth/refresh` resolves. | every app route (shell) |
| `AppSidebar` | custom | `Sidebar` | Desktop navigation with groups Finanzas, Datos, Administración, Ajustes. | every app route (shell) |
| `TopBar` | custom | `MonthSelector`, `UserMenu`, `Breadcrumb` | Header with app name, month selector and user menu. | every app route (shell) |
| `BottomTabBar` | custom | nav + `Button` | Mobile tabs: Panel, Movimientos, Inversiones, Análisis, Más. | every app route (shell) |
| `QuickAddMenu` | custom | FAB + `Drawer` / `DropdownMenu` | The floating "+": Gasto, Ingreso, Inversión. The one marigold element. | every app route (shell) |
| `OfflineBanner` | custom | `Alert` | Persistent banner while `navigator.onLine` is false. | every app route (shell) |
| `SessionExpiredDialog` | custom | `AlertDialog` | "Tu sesión expiró, inicia sesión de nuevo." | every app route (shell) |
| `LoginForm` | custom | `Field`, `Input`, `PasswordField`, `Button`, `Alert` | Email + password form. | `/login` |
| `RegisterForm` | custom | `Field`, `Input`, `PasswordField`, `Button`, `Alert` | Email + password + repeat. | `/register` |
| `PasswordForm` | custom | `PasswordField` ×3, `FormActions` | Change password. | `/settings/security` |
| `KpiGrid` | custom | `StatCard` grid | Responsive grid of headline figures (2 columns on mobile). | `/`, `/investments`, `/insights`, `/imports/[id]`, `/admin` |
| `RecentMovements` | custom | `TransactionRow` list | Last movements of the month with a link to the full list. | `/` |
| `PortfolioSummary` | custom | `KpiGrid` + `AllocationBar` | Total value, PNL, return and liquidity ratio. | `/`, `/investments` |
| `CashflowChart` | custom | `Chart` | Income vs real spending per month (bars) with surplus (line). Has a table view. | `/`, `/insights` |
| `NetWorthChart` | custom | `Chart` | Cumulative net worth line. Has a table view. | `/`, `/insights` |
| `AllocationChart` | custom | `Chart` | Value by asset class over time or at a point. Has a table view. | `/investments` |
| `ForecastChart` | custom | `Chart` | Three scenario lines with direct labels. Has a table view. | `/insights` |
| `SavingsTable` | custom | `DataTable` | Monthly savings table from the workbook (Dash-Ahorro). | `/insights` |
| `ScenarioTable` | custom | `Table` | Plan / Histórico / Conservador at 6 and 12 months. | `/insights` |
| `ForecastParamsForm` | custom | `ParameterField` ×4, `FormActions` | Editable forecast parameters. | `/insights` |
| `TransactionList` | custom | `DataTable` + `TransactionRow` | Responsive list: table at `lg`, cards below. | `/transactions` |
| `TransactionForm` | custom | `Field`, `ToggleGroup`, `AmountInput`, `DatePicker`, `Select`, `Textarea`, `FormActions` | Create and edit a movement. | `/transactions/new`, `/transactions/[id]`, `/capture` |
| `InvestmentOpForm` | custom | `Field`, `ToggleGroup`, `Combobox`, `AmountInput`, `DatePicker`, `Select`, `FormActions` | Create and edit an investment operation. | `/investments/new`, `/investments/[id]` |
| `HoldingsTable` | custom | `DataTable` + `AssetSymbol` + `MoneyText` | Positions by asset or by custodian. | `/investments` |
| `OperationsList` | custom | `DataTable` + `TransactionRow`-style cards | Investment operations list. | `/investments` |
| `ImportUploader` | custom | `FileDropzone` + `Card` | Upload area with template guidance. | `/imports` |
| `ImportHistoryList` | custom | `DataTable` + `StatusBadge` | Past imports with status and counts. | `/imports` |
| `ImportReviewTable` | custom | `DataTable`, `Checkbox`, `Select`, `StatusBadge` | Preview rows, flag duplicates, bulk category. | `/imports/[id]` |
| `ImportSummary` | custom | `Card` + `KpiGrid` | Counts of new, duplicate and invalid rows; totals after confirm. | `/imports/[id]` |
| `SettingsList` | custom | `Card` + rows + `Separator` | Grouped settings rows with a chevron to sub-pages. | `/settings` |
| `UsersTable` | custom | `DataTable`, `Select`, `Switch`, `Badge` | Admin user list with role and active controls. | `/admin/users` |
| `CatalogTable` | custom | `DataTable` + row actions | Catalog entries with edit and delete. | `/admin/catalogs`, `/admin/catalogs/[kind]` |
| `CatalogForm` | custom | `Field`, `Input`, `Select`, `FormActions` | Create and edit a catalog entry (fields depend on the kind). | `/admin/catalogs`, `/admin/catalogs/[kind]` |
| `SourceCard` | custom | `Card`, `SyncStatus`, `Button` | One connectable source with status and sync-now. | `/integrations` |
| `SyncRunList` | custom | `DataTable` + `StatusBadge` | Sync history with counts and errors. | `/integrations/[source]` |
| `ReconciliationTable` | custom | `DataTable`, `MoneyText`, `TrendIndicator` | Calculated vs real balance per custodian and asset. | `/reconciliation` |
| `AdjustmentForm` | custom | `Field`, `AmountInput`, `Textarea`, `FormActions` | Create an explicit reconciliation adjustment. | `/reconciliation` |
| `RecurringList` | custom | `DataTable` + `Switch` | Recurring expenses with next due date and reminder toggle. | `/recurring` |
| `RecurringForm` | custom | `Field`, `AmountInput`, `Select`, `DatePicker`, `FormActions` | Create and edit a recurring expense. | `/recurring` |
| `ExportForm` | custom | `Field`, `Select`, `DatePicker`, `PasswordField`, `FormActions` | Choose format and range; passphrase for encrypted backups. | `/exports` |
| `BudgetCard` | custom | `Card` + `Progress` + `MoneyText` | Category limit and progress. | `/budgets` |
| `GoalCard` | custom | `Card` + `Progress` + `MoneyText` | Savings goal and progress. | `/goals` |
| `ComparisonTable` | custom | `Table`, `Badge`, `Tooltip` | Your figure vs reference with source and confidence. | `/comparison` |
| `CaptureUploader` | custom | `FileDropzone` + `Spinner` | Upload a screenshot for extraction. | `/capture` |
| `CaptureReview` | custom | `TransactionForm` fields + confidence hints | Confirm or correct extracted values. | `/capture` |

## Templates

| Component | Origin | Built from / install | Purpose | Used by |
|---|---|---|---|---|
| `AuthTemplate` | custom | centered column | Public pages without the shell. | `/login`, `/register` |
| `AppShellTemplate` | custom | `Sidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu` | Shell for every `(app)` route. | every app route (shell) |
| `DashboardTemplate` | custom | `PageHeader` + responsive grid | Cards and charts in a grid. | 8 routes |
| `ListPageTemplate` | custom | `PageHeader` + `FilterBar` + list slot | Filterable list pages. | 7 routes |
| `FormPageTemplate` | custom | `PageHeader` + single column | Create forms; max width 40rem. | `/transactions/new`, `/investments/new`, `/exports`, `/capture` |
| `DetailPageTemplate` | custom | `Breadcrumb` + `PageHeader` + form/detail slot | View, edit and delete a record. | `/transactions/[id]`, `/investments/[id]`, `/imports/[id]`, `/integrations/[source]` |
| `SettingsTemplate` | custom | `PageHeader` + stacked sections | Settings pages. | `/settings`, `/settings/security` |
| `AdminTemplate` | custom | `DashboardTemplate` + role guard | Wraps `/admin/**`; renders the 403 page for non-admins. | `/admin`, `/admin/users`, `/admin/catalogs`, `/admin/catalogs/[kind]` |
| `ErrorPageTemplate` | custom | `Empty` centered | 403, 404 and offline screens. | `/offline`, `/403`, `/404` |

## Component rules

1. `MoneyText` is the only way to render an amount.
2. Every chart organism ships with direct labels and a table view (see palette §6.1).
3. Every list organism has loading, empty, filtered-empty and error states.
4. Forms use `Field` + `react-hook-form` + `zod`; the zod schema mirrors the server's validation.
5. Destructive actions always go through `ConfirmDialog`.
6. No component imports a feature; features import components.
7. Components read tokens through Tailwind utilities, never literals.
