# 06. Dashboards — Plan

Status: **done** (2026-12-04)
Roadmap ref: `m1.6` — `docs/develop/project/roadmap.md`
Sources: `docs/use-cases-and-research.md` (UC-30/31/32, §1 sheet semantics,
Topic 9), `docs/develop/database/erd.md` (`forecast_params`, ownership),
`docs/auth.md` (roles/ownership), `docs/development-standard.md` (§§1–8, especially
§5 money/rounding and §7 numeric tests), `docs/develop/UX-UI/UI/navigation-map.md`
(`/`, `/insights`, §4.2, §6), and the design-system route docs
`routes/index.md` and `routes/insights.md`.

## Goal

Deliver the read-only analysis layer that replaces the workbook dashboards:
a monthly savings summary (Panel), the Insights KPIs, and the three-scenario
12-month savings forecast (Plan / Histórico / Conservador) with editable,
per-owner parameters. Dashboards **own no raw financial data**; they read
owner-scoped aggregates from transactions, investments and prices through explicit
ports, compute every indicator in the domain with `rust_decimal`, and expose the
results through a stable `/api/v1` contract plus the `/` and `/insights` frontend
slices. Every indicator is explainable: the UI renders its formula through
`FormulaHelp`, and every formula has a numeric test traced to
`docs/examples/Gastos.xlsx`.

## Scope

- Use cases: **UC-30** (monthly savings summary), **UC-31** (Insights KPIs),
  **UC-32** (three-scenario savings projection with editable parameters).
- In scope:
  - Monthly summary: income, real spending, surplus, surplus rate, amount
    contributed to savings/investment, cumulative savings/net-worth basis.
  - Insights: **every KPI that exists in the workbook sheet is required in MVP**
    (locked), using the formula catalog below with period and lifetime variants,
    category spending, positive-month counts, best/worst month, **plus
    `fees_paid`** (F26: fees are excluded from PNL but must be visible).
    Additional exploratory KPIs are optional and may be deferred to m2.9/m3.x.
  - Forecast: Plan / Histórico / Conservador, 6- and 12-month points and summary,
    using the workbook's simple pro-rated growth formula.
  - Forecast parameters: read/save one row per owner; defaults when absent.
  - Panel (`/`) and Análisis (`/insights`) frontend slices, contract-first with
    MSW mocks until Wave 4.
- Transfer semantics (locked by m1.3): transfers are internal and contribute to
  **neither** income nor spending. Investments and transfers are not spending.
- Savings = income − real spending, where real spending uses
  `categories.counts_as_real_spending = 1` (NULL category counts as real spending
  per m1.3). A non-real-spending expense still reduces cash savings/net worth, but
  is not part of "real spending" (see formula catalog).
- Out of scope / deferred:
  - True net-worth projection with asset-class returns and emergency fund →
    **m2.9** (UC-33/34).
  - Reconciliation adjustments (`adjustments`) and real cash balances → **m2.6**.
  - Budgets → **m3.2**; savings goals → **m3.3**; comparison → **m3.4**.
  - Import/sync (`m1.7`, `m2.1`–`m2.5`), recurring (`m2.8`), exports (`m2.10`).
  - Portfolio valuation, PNL and liquidity formulas themselves → **m1.4**; price
    ingestion/automation → **m1.5**/`m2.7`.
  - Historical sheet-specific note filters (`Venta de activo`, `Inver*`,
    `Ahorro*`, `Balanceo de cuenta`) → **m1.7** import mapping. m1.6 consumes the
    m1.3/m1.4 semantics, not raw note matching.
  - Offline caching of dashboard payloads (Phase 1 shows the global offline
    banner; no cache guarantee).

## Dependencies

- Requires: `m1.3` transactions (classification predicate, transfer exclusion,
  `Money`, `Clock`), `m1.4` investments (portfolio snapshot, net invested, PNL /
  liquidity as read through a port), `m1.5` prices (the existing shared
  `PriceReader` port used by the portfolio reader).
- Enables: `m2.9` net-worth projection/emergency fund, `m3.2` budgets, `m3.3`
  goals, `m3.4` comparison. These later modules should consume dashboard/portfolio
  read ports, not new copies of the formulas.

## Design

### Domain (`apps/backend/src/features/dashboards/domain/`)

The domain is pure: no `axum`, no `sqlx`, no `serde`, no I/O.

- `Month` value object: year/month, `parse("YYYY-MM")`, `to_string()`,
  `start()` / `end_exclusive()` as `NaiveDate`, `next()`, `previous()`,
  `contains(date)`, `range(from, to)`, `last_complete(today: NaiveDate)`,
  `is_future(relative_to)`. Month boundaries are user-local calendar dates; no
  UTC shifting of `DATE` values.
- `MonthSummary { month, income: Money, real_spending: Money, surplus: Money,
  savings_rate_pct: Decimal, non_real_spending: Money, net_savings: Money,
  contributed_to_savings: Money, cumulative_net_worth: Money, has_data: bool }`.
  `cumulative_net_worth` is the workbook-basis accumulation (opening + cumulative
  net savings − reconciliation adjustments). Because m1.6 has no opening/adjustment
  entity, it is computed with `opening_balance = 0` and
  `adjustments = 0` and tagged `net_worth_basis = cumulative_net_savings`; m2.6
  replaces the basis. See Open questions.
- `KpiId` (stable English identifier) and `Kpi { id, value: Option<Decimal>,
  unit: KpiUnit, available: bool, reason: Option<KpiUnavailableReason>,
  period: Option<MonthRange> }`, with
  `KpiUnit = MoneyMxn | Percent | Count | Months`. Spanish labels/definitions are
  frontend copy, not domain data.
- `ForecastScenario = Plan | Historical | Conservative` (`plan | historical |
  conservative`), mirroring the design copy Plan / Histórico / Conservador.
- `ForecastParams { planned_monthly_savings: Money, conservative_haircut: Decimal,
  annual_change_volatiles: Decimal, annual_yield_stables: Decimal }` with
  validation: planned ≥ 0; haircut `0..=1`; annual rates `-1..=1` (fractions).
  Money fields are MXN with at most 2 dp; rates are fractions with up to 8 dp.
- `ForecastPoint { month, index: u32, cumulative_savings: Money,
  net_worth: Money }`.
- `ScenarioProjection { scenario, monthly_savings: Money, available: bool,
  months_used: u32, points: Vec<ForecastPoint>, summary_6m, summary_12m }`.
- `ForecastResult { as_of: Month, start_month: Month, months: u32,
  params: ForecastParams, scenarios: Vec<ScenarioProjection>,
  insufficient_history: bool }`.
- `DashboardsError` (`thiserror`, no transport deps): `InvalidPeriod`,
  `InvalidForecastParams(String)`, `InsufficientHistory`,
  `UpstreamUnavailable(String)`, `Forbidden`, `Internal`.

Pure calculation functions (unit-tested, no I/O):

- `summarize_month(totals: MonthTotals, prior_cumulative: Money) -> MonthSummary`
- `savings_rate_pct(income: Money, surplus: Money) -> Decimal` (0 when income = 0)
- `summarize_window(months: &[MonthSummary], window: u32) -> WindowSummary`
  (income, real spending, contributed, averages, rates, positive months,
  best/worst)
- `historical_monthly_savings(window: &WindowSummary) -> ScenarioValue`
  (average surplus of the last 6 complete months)
- `conservative_monthly_savings(window12: &WindowSummary, haircut: Decimal) ->
  ScenarioValue` (average surplus of the last 12 complete months × (1 − haircut))
- `compute_forecast(base: ForecastBase, params: &ForecastParams,
  scenarios: &[ForecastScenario], months: u32) -> ForecastResult`
- `build_kpis(history: &[MonthSummary], lifetime: LifetimeTotals,
  portfolio: PortfolioSnapshot, params: &ForecastParams) -> Vec<Kpi>`

Rounding (mirrors m1.4, per standard §5): compute with full `Decimal` precision;
round only when producing indicator/DTO values, using
`round_dp_with_strategy(d, 2, MidpointAwayFromZero)` for MXN money and percentage
points. Counts stay integers. No rounding in adapters, and no `f64`/`f32`. See the
formula catalog for each indicator.

### Formula catalog

Workbook anchors are cells in `docs/examples/Gastos.xlsx`; fixtures are the cached
values read from the workbook on 2026-12-04. "Full precision" means the domain
keeps the unrounded `Decimal`; only the wire/DTO value is rounded.

| # | Formula (domain) | Rounding | Workbook anchor | Fixture / notes |
| --- | --- | --- | --- | --- |
| F0 | `income(month) = Σ transaction.amount WHERE type = 'income' AND date ∈ [month.start, month.next.start)` | MXN 2 dp | `Dash-Ahorro!B9:B23`, total `B24` | Aug 2026 `B20 = 24831`; workbook excludes `Venta de activo` (asset sales are `investment_ops` in Spendly, not income transactions). |
| F1 | `real_spending(month) = Σ expense.amount WHERE (category_id IS NULL OR category.counts_as_real_spending = 1) AND type = 'expense'` | MXN 2 dp | `Dash-Ahorro!C9:C23`, total `C24` | Aug 2026 `C20 = 6950.90`; transfers excluded by type. |
| F2 | `surplus = income − real_spending` | MXN 2 dp | `Dash-Ahorro!D9:D23`, total `D24` | Aug 2026 `D20 = 17880.10`; 6m sum `49080.34` spending, 12m `92954.12`. |
| F3 | `savings_rate_pct = income = 0 ? 0 : surplus / income × 100` | percent 2 dp | `Dash-Ahorro!E9:E23`, `B37`, `B38` | Aug 2026 `E20 = 0.7200716846 → 72.01%`; 6m `44.44%`; 12m `39.92%`. |
| F4 | `non_real_spending(month) = Σ expense.amount WHERE category.counts_as_real_spending = 0` | MXN 2 dp | `Dash-Ahorro!H9:H23`, total `H24` | Represents workbook "Balanceo de cuenta" adjustments (6m/12m fixture `5355.00` / `6970.53`). It is not real spending but reduces cash net savings. |
| F5 | `net_savings = income − real_spending − non_real_spending` | MXN 2 dp | `Dash-Ahorro!I` accumulation; `Data!L` sum | Through Aug 2026 = `51285.52 − 5355.00 = 45930.52`; through Nov 2026 = `65012.62 − 6970.53 = 58042.09`; workbook `I20 = 45922.52`, `I23 = 58034.09` differ by the `-8` opening balance (`B5`). |
| F6 | `cumulative_net_worth = opening_balance + Σ net_savings − Σ adjustments` (m1.6: opening 0, adjustments 0) | MXN 2 dp | `Dash-Ahorro!I9:I23`, `B48`; `Insights!A44` | App basis through Nov 2026 = `58042.09` vs workbook `58034.09` (`−8` opening). True basis with `adjustments` waits for m2.6; `net_worth_basis` is exposed. |
| F7 | `contributed_to_savings(month) = Σ investment_ops.fiat_amount WHERE type = 'buy' − Σ type = 'sell'` (transfers, bonus, yield, adjustment, conversion_in/out = 0) | MXN 2 dp | `Dash-Ahorro!F9:F23`, total `F24` | Aug 2026 `F20 = 20052.12`; 6m `60202.62`; 12m `79848.30`. Savings-only transfers ("Ahorro*") need a semantic in Spendly; see Open questions. |
| F8 | `window_avg_surplus(n) = (Σ income over last n complete months − Σ real_spending over same window) / n` | Full precision internally; MXN 2 dp for display | `Dash-Ahorro!B34` (6m), `B31:B32`/12 (12m) | 6m `6542.776667 → 6542.78`; 12m `(154705 − 92954.12)/12 = 5145.906667`. Use full precision in forecasts, not the rounded display value. |
| F9 | `window_avg_spending(n) = Σ real_spending / n`; `window_avg_income(n) = Σ income / n` | Full precision; MXN 2 dp display | `Dash-Ahorro!B35`, `B36` | 6m: `8180.056667 → 8180.06`, `14722.83333 → 14722.83`. |
| F10 | `window_savings_rate = income = 0 ? 0 : (income − real_spending) / income × 100` | percent 2 dp | `Dash-Ahorro!B37`, `B38` | 6m `44.44%`; 12m `39.92%`. |
| F11 | `contribution_rate = income = 0 ? 0 : contributed / income × 100` | percent 2 dp | `Dash-Ahorro!B39`; `Insights!A39` | 12m `79848.30 / 154705 = 51.61326395% → 51.61%`. |
| F12 | `positive_months = COUNT(month.surplus > 0)` over the last 12 complete months; `positive_months_pct = positive_months / months_used × 100` | Count exact; percent 2 dp | `Dash-Ahorro!B40`, `B41`; `Insights!A38` | `8` months; `8 / 12 = 66.66666667% → 66.67%`. If fewer than 12 months exist, use the available months and expose `months_used` (open question). |
| F13 | `best_month = MAX(surplus)` / `worst_month = MIN(surplus)` plus the month | MXN 2 dp | `Dash-Ahorro!B43/B44`, `C43/C44`; `Insights!A32/A35` | Best Aug 2026 `17880.10`; worst Jun 2026 `−2614.10`. |
| F14 | `total_income_all_time = Σ income since first transaction` | MXN 2 dp | `Insights!A2` (salary-only `147780`) vs `Dash-Ahorro!B24` (all income `177565`) | Locked: expose **both** an all-income KPI and a salary-basis KPI using the `SUMIF`-equivalent heuristic (`note` contains `Salario`, case-insensitive) to reproduce `Insights!A2 = 147780`. |
| F15 | `total_saved_all_time = Σ net_savings since first transaction` | MXN 2 dp | `Insights!A5`; `Data!L` sum | `58034.09` including the `−8` opening and adjustments; app transaction-only basis `58042.09`. Use explicit-input unit test with `58034.09`. |
| F16 | `savings_rate_all_time = total_saved / total_income × 100` | percent 2 dp | `Insights!A8` | Workbook: `58034.09 / 147780 × 100 = 39.27059819% → 39.27%` (salary denominator). Locked: return salary-basis parity plus an all-income variant. |
| F17 | `spending_by_category(period) = Σ real_spending GROUP BY category` | MXN 2 dp | `Dash-Ahorro!B53:B56` (6m), `Insights!A11/A14/A17/A20` (all-time) | 6m: Necesario `17380.78`, Opcional `17080.46`, Cultura `2252.84`, Extraordinario `12366.26`, Sin categoría `0` (sum `49080.34`). All-time: Opcional `43033.25`, Extraordinario `28656.37`, Cultura `90268.86`, Necesario `36342.92`. |
| F18 | `money_into_crypto = net invested MXN in volatile assets` (`class` = `crypto` with `kind = coin`, or `class = commodity`) over the period | MXN 2 dp | `Insights!A23` | Workbook is a hard-coded `1090.65 + 3000 = 4090.65`; exact definition (gross vs net, period) is an open question. Stablecoins count as liquid, not volatile. Needs a per-class contribution read from m1.4. |
| F19 | `portfolio_liquid_pct` / `portfolio_volatile_pct` = class value / portfolio total × 100 | percent 2 dp | `Insights!A50/A53`; `Dash-Portafolio!C39:C47` | `52.87141007% → 52.87%` (pesos + liquid) and `45.34279431% → 45.34%` (volatile: crypto/coin + commodity/metal). These are **portfolio** shares (`B44 = 54156.94697`), not shares of cumulative net worth. Inherited from m1.4. |
| F20 | `emergency_coverage_months = liquid_savings / avg_6m_real_spending` | months 2 dp | `Dash-Ahorro!B47`, `Insights!A41` | Workbook `3.500408514 → 3.50`; uses cash/liquid data (`B45+B46`) not present in m1.4. UC-34 is V2/m2.9; expose as unavailable until then. |
| F21 | Plan monthly savings = `params.planned_monthly_savings` | MXN 2 dp | `Dash-Forecast!B4`, `B11` | `7500.00`. |
| F22 | Histórico monthly savings = 6m average surplus (F8) | Full precision; MXN 2 dp display | `Dash-Forecast!B12`; `Dash-Ahorro!B34` | `6542.776667 → 6542.78`; forecast uses full precision. |
| F23 | Conservador monthly savings = 12m average surplus × `(1 − params.conservative_haircut)` | Full precision; MXN 2 dp display | `Dash-Forecast!B13`; `Dash-Ahorro!B31/B32` | `(154705 − 92954.12)/12 × 0.9 = 4631.316 → 4631.32`. |
| F24 | `scenario_savings(n) = monthly_savings × n` | Full precision; MXN 2 dp output | `Dash-Forecast!C21:E33` | At n=6: Plan `45000.00`, Hist `39256.66`, Cons `27787.896 → 27787.90`. At n=12: `90000.00`, `78513.32`, `55575.792 → 55575.79`. |
| F25 | `projected_net_worth(n) = base + scenario_savings(n) + (volatile_value × annual_change_volatiles + stable_value × annual_yield_stables) × n / 12`, where `stable_value = base − volatile_value` | Full precision; MXN 2 dp output | `Dash-Forecast!F21:H33`; base `B15`, volatile `B16`, rest `B17` | Zero-rate fixtures: base `58034.09`, volatile `24556.27307`, rest `33477.81693`. n=6 Plan `103034.09`, Hist `97290.75`, Cons `85821.986 → 85821.99`; n=12 `148034.09`, `136547.41`, `113609.882 → 113609.88`. |
| F26 | `fees_paid(period) = Σ investment_op.fee_usd × FX at period end`; lifetime = `PortfolioReader.snapshot().fees_mxn_total` | MXN 2 dp (USD secondary) | not in workbook — new indicator | Fees are **not** part of PNL/WAC (m1.4); shown as a separate KPI so cost drag is visible. Period + lifetime variants; MXN primary, USD secondary. Implementation uses the FX rate on/before the period end (documented deviation from per-op-date FX). |

The forecast formula is intentionally simple/pro-rated (no monthly compounding),
matching the workbook exactly. `base` is the cumulative net savings/net-worth base;
`volatile_value` comes from the portfolio read port; `stable_value` is the
remaining base. If `volatile_value > base` (possible before true net worth is
modeled), `stable_value` is negative; this is allowed by the formula and flagged
in the response.

### Workbook fixtures (acceptance anchors)

| Fixture | Values |
| --- | --- |
| Aug 2026 month (`Dash-Ahorro` row 20 / `A20=46235`) | income `24831.00`; real spending `6950.90`; surplus `17880.10`; rate `72.01%`; contributed `20052.12`; non-real spending `0`; net savings `17880.10`. |
| 6 complete months to Nov 2026 (`B28:B37`) | income `88337.00`; real spending `49080.34`; contributed `60202.62`; avg surplus `6542.78`; avg spending `8180.06`; avg income `14722.83`; rate `44.44%`; contribution rate `68.15%` (`60202.62/88337`). The positive-month KPI is defined over 12 months (`B40`), not this window. |
| 12 complete months to Nov 2026 (`B31:B41`, best/worst `B43:B44`) | income `154705.00`; real spending `92954.12`; contributed `79848.30`; rate `39.92%`; contribution rate `51.61%`; positive months `8`; positive pct `66.67%`; best Aug `17880.10`; worst Jun `−2614.10`. |
| Adjustment total (`H9:H23`) | non-real spending `6970.53`; cumulative net savings through Nov = `65012.62 − 6970.53 = 58042.09`; workbook net worth `58034.09` (difference `−8` opening `B5`). |
| Insight all-time KPIs | total income (salary basis) `147780.00`; total saved `58034.09`; savings rate `39.27%`; category totals as F17; money into crypto `4090.65` (definition open). |
| Forecast, zero rates (`Dash-Forecast` B38:E40) | Plan 6m savings `45000.00`, net worth `103034.09`; 12m `90000.00`, `148034.09`. Hist 6m `39256.66`, `97290.75`; 12m `78513.32`, `136547.41`. Cons 6m `27787.90`, `85821.99`; 12m `55575.79`, `113609.88`. |

Tolerances are stated in Acceptance criteria. Unit tests should pass the exact
workbook base (`58034.09`) into the pure forecast function so the F21–F25 fixtures
are exact; integration tests assemble the base from seeded rows and allow for the
unmodeled opening balance/reconciliation until m2.6.

### Application (`apps/backend/src/features/dashboards/application/`)

Files: `ports.rs`, `service.rs`, `mod.rs`.

Use cases (function-level, explicit errors):

- `get_month_summary(actor, month: Month) -> MonthSummary` — Panel
  (`GET /dashboard`). Returns zeros + `has_data = false` for an empty month; the
  cumulative figure still carries the prior balance.
- `get_insights_savings(actor, from: Month, to: Month) -> SavingsReport` —
  monthly rows plus the last 6/12 complete-month summaries
  (`GET /insights/savings`).
- `get_kpis(actor, period: MonthRange) -> Vec<Kpi>` — Insights KPIs
  (`GET /insights/kpis`), mixing lifetime and period KPIs. Unavailable metrics are
  returned with `available = false` and a stable `reason`, never a 500.
- `compute_forecast(actor, scenario, params, as_of, months) ->
  ScenarioProjection` — the per-scenario calculation (Plan / Historical /
  Conservative) over the stored base and portfolio values.
- `get_forecast(actor, as_of: Option<Month>, months: u32) -> ForecastResult` —
  loads params (or defaults), calls `compute_forecast` for all three scenarios and
  assembles the result (`GET /insights/forecast`).
- `get_forecast_params(actor) -> ForecastParamsView` — returns the stored row or
  defaults with `is_default = true`.
- `save_forecast_params(actor, ForecastParams) -> ForecastParamsView` — validates,
  upserts the owner's single row, audits field names (not values), returns the
  saved view.

Outbound ports (`ports.rs`):

- `TransactionTotalsReader` (dashboards-owned read port):
  - `monthly_totals(owner_id, from, to) -> Vec<MonthTotals>` where
    `MonthTotals { month, income, real_spending, non_real_spending, has_data }`.
    Contributions are **not** read here; they come from `PortfolioReader`, so the
    transaction reader never has to know about investments.
  - `spending_by_category(owner_id, from, to) -> Vec<CategorySpending>`.
  - `lifetime_totals(owner_id, until) -> LifetimeTotals`.
  - `first_transaction_date(owner_id) -> Option<NaiveDate>`.
  - `has_any_data(owner_id) -> bool`.
- `PortfolioReader` (**shared port addition**, see Merge-agent additions):
  - `snapshot(owner_id, as_of) -> PortfolioSnapshot` with
    `{ total_value_mxn, liquid_value_mxn, volatile_value_mxn,
    net_invested_mxn, realized_pnl_mxn, unrealized_pnl_mxn, return_pct,
    fees_usd_total, fees_mxn_total, priced_at, stale_prices, unpriced_assets }`
    (both PNL figures are MXN per m1.4).
  - `net_invested_by_month(owner_id, from, to) -> Vec<MonthInvestment>` where
    `MonthInvestment { month, contributed: Money }` — **buy +, sell − only**;
    transfers, bonus, yield, adjustments and conversions are 0. This feeds the
    "contributed to savings" column without duplicating m1.4's valuation logic.
  - `fees_paid(owner_id, from, to) -> Money` (MXN) — sum of op fees in the
    period converted at the FX rate on/before `to`; feeds the `fees_paid` KPI.
    Lifetime fees come from `snapshot().fees_mxn_total`.
  - `net_invested_volatile(owner_id, from, to) -> Money` — net invested
    (buy−sell) in volatile assets (`crypto/coin` + `commodity`) over the period;
    feeds the `money_into_crypto` KPI.
- `ForecastParamsRepository`:
  - `find_by_owner(owner_id) -> Option<ForecastParams>`
  - `upsert(owner_id, &ForecastParams) -> ForecastParams`
- `Clock`: `today() -> NaiveDate` (injectable; tests use a fixed date).
- `AuditSink`: structured audit events for parameter changes (Phase 1 emits
  `tracing`; no persistent `audit_log` table yet).

`DashboardsService` wires the ports. It never imports another feature's
`application` or `adapters`; all cross-feature data arrives through ports.

### Read ports and wiring (no raw-data ownership)

- **Transactions**: `TransactionTotalsReader` is implemented by
  `features/dashboards/adapters/persistence/transaction_totals_reader.rs` with
  **read-only** owner-scoped SQL over `transactions` + `categories`. It does not
  import the transactions feature; the SQL reproduces the m1.3 classification
  predicate. This keeps m1.3 untouched and makes the aggregate contract explicit.
  (A future refactor may move this port to `shared/`; not needed for m1.6.)
- **Investments / prices**: dashboards must not duplicate WAC/valuation/liquidity
  logic. `PortfolioReader` is added to `shared/application/ports/` and implemented
  by the investments feature (it may internally use the existing shared
  `PriceReader` from m1.4/m1.5). Dashboards consumes only `PortfolioReader`; it
  never queries `investment_ops`/`price_snapshots` for valuation and never imports
  the investments/prices features. The service merges `monthly_totals` from
  `TransactionTotalsReader` with `net_invested_by_month` from `PortfolioReader` to
  build each `MonthSummary`. Wiring happens in `main.rs`.
- **Prices**: `PriceReader` remains the m1.4/m1.5 shared contract. Dashboards does
  not call it directly for valuation; the `PortfolioReader` implementation does.
  If a forecast display needs an explicit FX rate, it may use
  `PriceReader::usd_mxn_rate(as_of)`, but no new price semantics are introduced.
- `ForecastParamsRepository` is dashboard-owned persistence; `forecast_params` is
  the only table this module writes.
- **Merge-agent additions** are flagged below (shared port, state/router/main,
  exports, investment-side implementation).

### Adapters

**HTTP (`adapters/http/`):** `dto.rs`, `handlers.rs`, `mod.rs` (router +
`From<DashboardsError> for AppError`). Every request DTO uses
`#[serde(deny_unknown_fields)]`; every query is parsed into an explicit query DTO.
Handlers are thin: `AuthUser` → service → response DTO. No owner id is ever read
from the body/query. Money/percent values are decimal **strings** on the wire.

- `MonthlySummaryResponse`: `month`, `has_data`, `income`, `real_spending`,
  `surplus`, `savings_rate_pct`, `contributed_to_savings`,
  `cumulative_net_worth`, `net_worth_basis`, `liquid_balance` (nullable until
  m2.6), `portfolio` (small brief: total value, PNL, return, liquid/volatile %).
- `SavingsResponse`: `from`, `to`, `months: [MonthlySummaryResponse]`,
  `summary: { last_6_months, last_12_months, positive_months,
  positive_months_pct, best_month, worst_month }`.
- `KpiResponse`: `id`, `value` (string or null), `unit`, `available`, `reason`,
  `formula_key`, `period`.
- `ForecastResponse`: `as_of`, `start_month`, `months`, `params`,
  `insufficient_history`, `scenarios: [ScenarioProjectionResponse]` (monthly
  savings, available, months_used, points, 6/12 summaries).
- `ForecastParamsResponse`: four decimal strings, `is_default`, `updated_at`.

**Persistence (`adapters/persistence/`):**
- `MySqlForecastParamsRepository` with compile-time checked `query!`/`query_as!`.
  Upsert is owner-scoped (`INSERT ... ON DUPLICATE KEY UPDATE`) and maps row →
  domain. Unknown owner → get returns `None`; save creates.
- `SqlTransactionTotalsReader` with static `query_as!` aggregates and bound
  parameters. All queries include `owner_id = ?`; date ranges use
  `[from.start, to.next.start)` (half-open, inclusive month ends). Enum/`CHECK`
  strings map to domain values; unknown values → `Internal` (never silently
  treated as a known class).
- No writes to `transactions`, `investment_ops` or `price_snapshots`.

## Data model

This module owns **exactly one** migration:
`apps/backend/migrations/0007_dashboards.sql` (0003–0006 belong to
catalogs/transactions/investments/prices). It creates `forecast_params` per the
ERD. No production data exists, so no backfill; forward-only.

Intent (not the final DDL):

```sql
create table forecast_params (
    id                       binary(16) primary key,
    owner_id                 binary(16) not null,
    planned_monthly_savings  decimal(24, 8) not null default 0,
    conservative_haircut     decimal(24, 8) not null default 0.10000000,
    annual_change_volatiles  decimal(24, 8) not null default 0,
    annual_yield_stables     decimal(24, 8) not null default 0,
    created_at               timestamp not null default current_timestamp,
    updated_at               timestamp not null default current_timestamp
                             on update current_timestamp,
    constraint forecast_params_owner_uq unique (owner_id),
    constraint forecast_params_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    constraint forecast_params_planned_check
        check (planned_monthly_savings >= 0),
    constraint forecast_params_haircut_check
        check (conservative_haircut >= 0 and conservative_haircut <= 1),
    constraint forecast_params_volatiles_check
        check (annual_change_volatiles >= -1 and annual_change_volatiles <= 1),
    constraint forecast_params_stables_check
        check (annual_yield_stables >= -1 and annual_yield_stables <= 1)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
```

Decisions:

- **One row per owner.** `owner_id` is `UNIQUE`, keyed by the owner, with `id`
  retained as the primary key for consistency with the ERD/other tables and for
  future audit references. The upsert conflict key is `owner_id`. Justification:
  the workbook has one parameter block per person; versioning is not a Phase-1
  requirement. If per-period parameter history is ever needed, add an
  `effective_from` column and change the unique key to
  `(owner_id, effective_from)` in a later migration.
- All four amounts/rates are `DECIMAL(24,8)`; no floats. Check constraints mirror
  the Rust validation. `owner_id` is `NOT NULL`; every query is owner-scoped.
- Timestamps are UTC `TIMESTAMP`; `DATE`/month values are user-local calendar
  dates. UUIDs are `BINARY(16)` generated in the application.
- Defaults (`0`, `10%`, `0`, `0`) let the form render before the first save; the
  service also returns them when no row exists.

## API

Base: `/api/v1`. JSON, `snake_case`, RFC 3339 UTC timestamps, months as
`YYYY-MM`, money/rates as decimal strings. Role for every row: authenticated
**owner** (`user` or `super_admin`, own data only).

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| GET | `/api/v1/dashboard?month=YYYY-MM` | auth (owner) | Panel summary for one month; default is the Clock's current month. Empty month → `200` with zeros and `has_data=false`. |
| GET | `/api/v1/insights/savings?from=YYYY-MM&to=YYYY-MM` | auth (owner) | Monthly rows + 6/12-month summaries; default last 12 complete months. `from <= to`; max range 24 months. |
| GET | `/api/v1/insights/kpis?from=YYYY-MM&to=YYYY-MM` | auth (owner) | KPI list; period KPIs use the range, lifetime KPIs ignore it. Unavailable values → `value=null`, `available=false`, stable `reason`. |
| GET | `/api/v1/insights/forecast?months=6\|12&as_of=YYYY-MM` | auth (owner) | Returns all three scenarios with points and 6/12 summaries. Default `months=12`, `as_of` = last complete month. `as_of` must not be in the future. |
| GET | `/api/v1/insights/forecast-params` | auth (owner) | Returns the owner's params, or defaults with `is_default=true`. |
| PUT | `/api/v1/insights/forecast-params` | auth (owner) | Upserts the owner's params; `200` + view. Body: exactly four fields, `deny_unknown_fields`. |

Errors: RFC 9457 problem+json via `AppError`, stable codes:

| Code | Status | When |
| --- | --- | --- |
| `invalid_period` | 422 | Bad month format, `from > to`, range > 24 months, future `as_of`. |
| `invalid_forecast_params` | 422 | Planned < 0, haircut outside `0..=1`, annual rate outside `-1..=1`, over-precision, missing/extra fields. |
| `validation_error` | 422 | Malformed query/DTO (bad UUID, unknown enum, empty body). |
| `forbidden` | 403 | Defense in depth; role/owner check failure. |
| `internal_error` | 500 | Opaque; cause logged with `trace_id`. |
| `token_invalid` / `token_expired` | 401 | From the auth extractor. |

**No-data decision:** `no_data_for_period` is **not** a 404. A month with no
transactions is a valid state, not an error: the API returns `200` with zeros,
`has_data=false`, and the frontend renders the designed empty state. Likewise,
insufficient history for a KPI/forecast is `200` with `available=false` (or
`insufficient_history=true`), never a 500/404. Real 404s are reserved for missing
resources with ids; this module exposes none.

Query rules: `month`/`from`/`to`/`as_of` accept only `YYYY-MM`; `months ∈ {6,12}`
(the service may support `1..=12`, but the UI exposes 6/12); percentages are
percentage points (e.g. `"39.92"`) while stored/computed rates remain fractions;
money is a decimal string with 2 dp. The response includes `formula_key` for each
KPI so the frontend can render the Spanish definition via `FormulaHelp`.

## Security

- **Authentication required** on every route (`AuthUser`); no public dashboard
  route.
- **Owner scoping:** `owner_id` comes only from `AuthUser`; every read and the
  params upsert include `owner_id = ?`. `super_admin` cannot read another owner's
  dashboards/params (`docs/auth.md` §2–3). Since endpoints have no resource ids,
  there is no existence oracle.
- **No mass assignment:** explicit DTOs, `deny_unknown_fields`, no `owner_id` in
  request bodies. Params are validated in the domain and mirrored by DB `CHECK`s.
- **No raw-data writes:** this module never writes transactions, investments or
  prices. `forecast_params` is the only mutable state.
- **Audit (§8.4):** on a successful `PUT`, emit
  `tracing::info!(target: "audit", actor_id, action = "forecast_params.updated",
  result = "success", changed_fields = [...], trace_id)`. Log field names, not
  values. A persistent `audit_log` table does not exist yet (open question).
- **Errors:** no SQL/stack leaks; cause logged with `trace_id`; stable codes per
  the table above.
- **Secrets/env:** none new. No new external service. Prices/FX credentials stay
  in m1.5.
- **Rate limiting:** inherits `shared/rate_limit.rs`; no per-route limiter.
- **SQL:** parameterized, read-only aggregates; no string-built SQL; no
  cross-owner joins.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/dashboards/{unit,integration,e2e}`, wired from
`tests/features.rs` via `#[path]` like auth/catalogs. Unit tests use fake readers
and a fixed `Clock`; integration tests use `#[sqlx::test]` against real MySQL, no
network.

### Unit (domain/application, no I/O)

- given `Month("2026-08")`, when computing boundaries, then start is `2026-08-01`
  and end-exclusive is `2026-09-01`; December rolls to January of the next year;
  leap February is handled.
- given the Aug 2026 fixture (income `24831.00`, real spending `6950.90`), when
  summarizing, then surplus is `17880.10` and savings rate is `72.01%` (UC-30).
- given income `0`, when computing the savings rate, then the result is `0`, not
  NaN/divide-by-zero.
- given an expense in a `counts_as_real_spending = 0` category, when summarizing,
  then it is excluded from `real_spending` but included in `net_savings`; given a
  transfer, then it is excluded from both income and spending (UC-30, m1.3).
- given the 6-month fixture (income `88337.00`, real spending `49080.34`), when
  computing averages, then avg surplus `6542.78`, avg spending `8180.06`, avg
  income `14722.83`, rate `44.44%`.
- given the 12-month fixture (income `154705.00`, real spending `92954.12`), then
  rate `39.92%`, contribution rate `51.61%`, positive months `8/12` (`66.67%`),
  best Aug `17880.10`, worst Jun `−2614.10`
  (UC-31).
- given the category fixture, when grouping real spending, then the 6-month
  category totals match F17 and sum to the 6-month real spending.
- given the all-time fixture (`147780.00` salary income, `58034.09` total saved),
  then the all-time savings rate is `39.27%` (must supply salary-basis income; see
  Open questions).
- given forecast params `{7500, 0.10, 0, 0}` and explicit base `58034.09`,
  volatile `24556.27307`, stable `33477.81693`, when projecting 6/12 months, then
  the Plan/Histórico/Conservador monthly, savings and net-worth values match the
  F21–F25 fixtures exactly (UC-32).
- given `annual_change_volatiles = 0.12`, `annual_yield_stables = 0.05`, when
  projecting 12 months with Plan `7500`, then growth is
  `(24556.27307×0.12 + 33477.81693×0.05) = 4620.6436149` and net worth is
  `152654.73` (derived fixture; not a workbook cell — documented).
- given the Conservador full-precision monthly `4631.316`, when projecting 6
  months, then cumulative savings is `27787.90` (rounding the result, not the
  monthly value; this guards the 2-cent trap).
- given fewer than 3 complete months of history, when computing Histórico /
  Conservador, then `available=false` with `insufficient_history`; no panic and no
  divide-by-zero.
- given invalid params (negative planned, haircut `1.1`, annual rate `2`), when
  validating, then `invalid_forecast_params`.
- given unknown fields in the params DTO, when deserializing, then rejected
  (`invalid_body`/`validation_error`).
- given a `Clock` fixed at a known date, when computing "last complete month" and
  default ranges, then the boundaries are deterministic.

### Integration (`#[sqlx::test]`)

- given owner A with income, a real expense, a flag-false expense and a transfer
  across month boundaries, when `GET /dashboard` and `/insights/savings` run, then
  income/spending/surplus/rate match the fixture, transfers are excluded, the
  flag-false expense is excluded from real spending but reduces net savings, and
  first/last-day rows are included while the next month start is excluded (UC-30).
- given owner A with months of transactions, when `GET /insights/kpis`, then
  category totals, 6/12 rates, positive months, best/worst month and lifetime
  totals match the fixtures; KPIs with insufficient history are `available=false`
  (UC-31).
- given owner B with different data, when B calls the same endpoints, then B sees
  only B's figures; A's data never leaks (cross-owner isolation).
- given an owner with no transactions, when `GET /dashboard`, then `200`,
  `has_data=false`, zero/series behavior as documented, and no 404.
- given no `forecast_params` row, when `GET /forecast-params`, then defaults with
  `is_default=true`; when `PUT` then `GET`, then the saved values round-trip and
  only one row exists for the owner.
- given two consecutive `PUT`s, when saving, then the row is updated (not
  duplicated) and the unique owner key holds; owner B's params are independent.
- given invalid params, when `PUT`, then `422 invalid_forecast_params` and the
  stored row is unchanged.
- given seeded `investment_ops`/`price_snapshots` with the m1.4 fixtures, when
  `GET /insights/forecast`, then the portfolio base/volatile value is assembled
  through `PortfolioReader`, and the forecast matches the workbook within the
  stated tolerance (unit tests cover the exact formula with the workbook base).
- given no bearer token, when calling any dashboard route, then `401`
  problem+json.
- given seeded params and transactions, when a parameter changes, then the audit
  sink receives `forecast_params.updated` with actor/trace id and no values.

### E2E (Playwright)

Deferred to Wave 4, when the frontend slice and test stack land. Flows to add:
Panel renders KPIs/month selector/empty state; `/insights` tabs render and keep
`?tab`/`?range` in the URL; `FormulaHelp` opens for each indicator; editing params
debounces a `PUT`, updates the chart optimistically and restores on failure;
chart/table toggles work; 401 refresh and 403 states follow the shell contract.
The API contract above is the stable target; until then the frontend uses MSW.

## Tasks

- [ ] Write failing BDD unit + integration tests for the scenarios above.
- [ ] `0007_dashboards.sql`: `forecast_params` (owner unique, FK, checks,
      timestamps); no other table changes.
- [ ] Domain: `Month`, `MonthSummary`, `Kpi`, `ForecastParams`,
      `ForecastScenario`, `ForecastPoint`, calculation functions, `DashboardsError`.
- [ ] Ports: `TransactionTotalsReader`, `ForecastParamsRepository`, `Clock`,
      `AuditSink`; add/consume `PortfolioReader` via the merge agent.
- [ ] Application: `DashboardsService` use cases + defaults/insufficient-history
      behavior.
- [ ] Persistence: `MySqlForecastParamsRepository` and
      `SqlTransactionTotalsReader` (owner-scoped, static checked queries).
- [ ] Investments side: implement `PortfolioReader` behind the shared port using
      m1.4 valuation + m1.5 `PriceReader` (merge-agent coordinated).
- [ ] HTTP: DTOs (`deny_unknown_fields`, decimal strings), handlers, router,
      `From<DashboardsError> for AppError`, stable codes.
- [ ] Wire `AppState.dashboards`, `features/mod.rs`, `shared/router.rs`,
      `main.rs`, and the shared port exports (merge agent).
- [ ] `cargo sqlx prepare --workspace`; commit `.sqlx/`; verify
      `SQLX_OFFLINE=true cargo check`.
- [ ] Green unit + integration tests against real MySQL.
- [ ] Frontend slice: route `/(app)/page.tsx` (replace/extend Panel) and
      `/(app)/insights/page.tsx`; feature module, typed API adapter, MSW mocks,
      components, states, FormulaHelp content, Spanish copy.
- [ ] Update roadmap `m1.6` status after review/ship (owner action; this plan does
      not edit `roadmap.md`).
- [ ] (Deferred) Playwright e2e in Wave 4.

## Acceptance criteria

- Numeric parity:
  - Monthly income/real spending/surplus/savings rate match `Dash-Ahorro` within
    **±0.01 MXN** per amount and **±0.01 percentage point** per rate (fixture:
    Aug 2026).
  - 6- and 12-month income, real spending, contributed, averages, rates, positive
    months, best/worst match within **±0.01** / **±0.01 pp**.
  - Forecast Plan/Histórico/Conservador 6/12-month savings and net worth match
    `Dash-Forecast` within **±0.01 MXN** when the pure function is given the
    workbook base `58034.09` and zero rates. Integration assembly may differ by
    the unmodeled `−8` opening / `adjustments`; document that delta and keep it
    within **±10.00 MXN** until m2.6.
  - UC-22 PNL/return/liquidity displayed on the Panel are the m1.4 values; they
    inherit the m1.4 tolerance (**±0.01 MXN / ±0.01 pp**) and are not recomputed
    here.
- Transfers are never income/spending; flag-false expenses are not real spending
  but reduce net savings; investments are not spending.
- All reads and the params upsert are owner-scoped; owner B never sees owner A's
  figures; `super_admin` has no cross-owner access.
- `0007_dashboards.sql` applies cleanly after 0006, creates only
  `forecast_params`, enforces one row per owner, FK to `users`, and the four
  `DECIMAL(24,8)` fields with checks; no production data/backfill.
- `GET` params returns defaults when absent; `PUT` upserts; invalid params return
  `422 invalid_forecast_params`; no-data periods return `200` (not 404/500).
- All money/rate values cross boundaries as `Money`/`Decimal` strings; no
  `f64`/`f32`; rounding is in the domain and documented per indicator.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` green; `.sqlx/` committed and offline check passes.
- Frontend: Panel and `/insights` render with the design-system components,
  loading/empty/error/insufficient-history/saving states, FormulaHelp for every
  indicator, `?tab`/`?range` URL state, Spanish copy, and MSW-backed Vitest tests.
- No new secrets/env vars.

## Frontend slice

Routes: `apps/frontend/src/app/(app)/page.tsx` (Panel `/`, already exists and is
**replaced/extended**) and `apps/frontend/src/app/(app)/insights/page.tsx`
(Análisis). Feature module
`apps/frontend/src/features/dashboards/{domain,api,ui}`. Contracts are defined by
the API table; the adapter is typed from it and uses MSW mocks until Wave 4.

### `domain/`

- `month.ts`: parse/format `YYYY-MM`, month labels in es-MX, last-complete-month
  helpers matching the backend contract.
- `schemas.ts`: Zod mirrors for the four params (planned ≥ 0, haircut 0–100 %,
  annual rates −100–100 %), month/range parsing, decimal-string handling.
- `formulas.ts`: stable `formula_key` → Spanish definition for `FormulaHelp`
  (sourced from the formula catalog; no numbers hard-coded in UI copy).
- `format.ts`: es-MX money/percent formatting; keep values as strings end-to-end.

### `api/`

- `types.ts`: DTOs mirroring the API (`MonthlySummary`, `SavingsReport`, `Kpi`,
  `Forecast`, `ForecastParams`).
- `client.ts`: `getMonthlySummary(month)`, `getSavings(from, to)`,
  `getKpis(period)`, `getForecast(months, asOf)`, `getForecastParams()`,
  `updateForecastParams(params)`. Uses the shared authenticated fetch/`ApiError`
  helper (merge-agent extraction from the auth client); no other feature imports.
- `errors.ts`: `invalid_period`, `invalid_forecast_params`, `validation_error`,
  `forbidden`, `internal_error` → Spanish copy/toasts.
- `msw.ts`: fixtures from the workbook (Aug 2026, 6/12 summaries, forecast 6/12,
  KPI set), defaults/empty/insufficient-history, 401/403/422, optimistic-save
  success/failure. No production env flag.

### `ui/` and components

Reuse `DashboardTemplate`, `PageHeader`, `Tabs`, `ToggleGroup`, `Card`, `Chart`,
`DataTable`, `Table`, `Button`, `MoneyText`, `TrendIndicator`, `Skeleton`,
`EmptyState`, `ErrorState`, `Toast`, `Slider`, `Field`, `Input` from
`components/ui`/`{atoms,molecules,organisms,templates}` (shadcn/ui + `tokens.css`).
Required custom components from the design routes:

- Panel: `KpiGrid`, `StatCard`, `CashflowChart`, `PortfolioSummary`,
  `NetWorthChart`, `RecentMovements`/`TransactionRow` (composed from the
  transactions UI), `MonthSelector` (shell).
- Análisis: `SavingsTable`, `CashflowChart`, `NetWorthChart`, `KpiGrid`,
  `StatCard`, `FormulaHelp`, `ForecastParamsForm`, `ParameterField`, `Slider`,
  `ForecastChart`, `ScenarioTable`.

Implementation notes:

- `Panel`: header with `MonthSelector`; hero "Ahorro del mes"; KPI grid (Ingresos,
  Gastos, Tasa de ahorro, Saldo líquido); 6-month cashflow chart; portfolio brief;
  net-worth/cumulative chart; recent movements. Empty month: KPI cards show `—`
  and a single `EmptyState` ("Sin movimientos en este mes" + "Registrar
  movimiento"). Negative savings uses the deficit token + minus sign + down icon
  (never color alone).
- Análisis: tabs in one route (`?tab=savings|kpis|forecast`); Ahorro = table +
  cashflow/net-worth charts; Indicadores = `KpiGrid` with `FormulaHelp` on every
  card; Pronóstico = `ForecastParamsForm` (four `ParameterField`s + reset) beside
  `ForecastChart` (chart/table toggle, direct end labels + legend, distinct dash
  patterns) and `ScenarioTable` (6/12 summary).
- Views: `?tab`, `?range=6|12`, chart/table toggle and selected month live in the
  URL. Parameter saves are debounced `PUT`s with optimistic chart updates; on
  failure show a toast and restore the previous value. "Restablecer" restores the
  defaults (or the last saved values, decide in UI copy).
- States: per-block skeletons; empty month; "Necesitas al menos 3 meses de datos
  para este indicador." for insufficient history; `ErrorState` replaces only the
  failed block; 403 page copy "No tienes permiso para ver esta sección."; 401
  falls back to the shell's refresh flow; offline banner inherited (no cached
  payload guarantee in Phase 1).
- FormulaHelp: every KPI and the forecast scenarios show the Spanish definition
  (popover on desktop, sheet on mobile) driven by `formula_key`; the text maps to
  the formula catalog, including the "sin ajustes de conciliación" caveat for the
  cumulative/net-worth figure until m2.6.
- Tests: Vitest unit (month/format/schemas/formula copy) and integration (API
  adapter against MSW; loading/empty/error/saving/insufficient-history states).
  Playwright e2e deferred to Wave 4.

## Merge-agent additions (parallel agents must not edit these)

- `apps/backend/src/features/mod.rs`: `pub mod dashboards;`.
- `apps/backend/src/shared/state.rs`: add
  `pub dashboards: Arc<DashboardsService>`.
- `apps/backend/src/shared/router.rs`: merge
  `features::dashboards::adapters::http::router()` into `api_v1()`.
- `apps/backend/src/main.rs`: build `features::dashboards::build(pool, portfolio,
  clock)` and add it to `AppState`; wire the investments-backed `PortfolioReader`
  and the shared `PriceReader`/`Clock`.
- `apps/backend/src/shared/application/ports/portfolio_reader.rs` +
  `shared/application/mod.rs`/`shared/mod.rs` exports (new shared port). The
  concrete implementation lives in the investments feature (or a shared adapter
  that delegates to investments) and is injected from `main.rs`. This is the only
  addition to m1.4's public surface; flag it in that module's review.
- `apps/backend/src/shared/clock.rs` (or the existing `Clock` from m1.3/m1.4):
  ensure one injectable clock type is shared; do not create a second clock.
- `apps/backend/src/features/dashboards/mod.rs`:
  `pub fn build(pool, portfolio: Arc<dyn PortfolioReader>, clock: Arc<dyn Clock>)
  -> Arc<DashboardsService>` (feature-owned).
- `apps/backend/Cargo.toml`: **no new runtime deps expected** (`chrono`, `uuid`,
  `serde`, `sqlx`, `rust_decimal`, `thiserror`, `async-trait` are present). Any new
  dep goes through the merge agent.
- `apps/backend/tests/features.rs`: add the dashboards unit/integration `#[path]`
  modules.
- `apps/backend/.sqlx/`: regenerate and commit the offline cache.
- Frontend shared surface: `apps/frontend/src/lib/api/client.ts` (extract the
  typed fetch + `ApiError` from the auth client if m1.3/m1.4 did not already);
  `apps/frontend/src/app/(app)/page.tsx` (replace/extend the existing Panel);
  `apps/frontend/src/app/(app)/insights/page.tsx`; shell/nav wiring for Panel and
  Análisis (sidebar + bottom bar), `MonthSelector` in the shell, and any new
  custom components promoted to `components/organisms`; MSW/Vitest dev deps and
  test script in `apps/frontend/package.json`. No auth behaviour changes.

## Deviations

- Windows with fewer than 6/12 complete months divide by the **available**
  months (minimum 3 for availability), per the resolved open question.
- `emergency_coverage_months` is returned unavailable (`not_modeled`) and
  `liquid_balance` is null until m2.6/m2.9 (no cash source yet).
- `fees_paid` converts period fees at the FX rate on/before the period end, not
  per operation date; the lifetime figure comes from the portfolio snapshot.
- Category KPIs use stable slug ids (`spending_by_category_<slug>`, `_all_time`);
  6m/12m window KPIs share ids and are disambiguated by their `period`.
- Frontend: recent movements on Panel is a placeholder linking to Movimientos;
  forecast params save explicitly (no autosave); the chart renders all three
  scenarios with the tab selecting the detail card. Playwright remains deferred.

## Open questions

1. ~~Exact KPI set~~ **Resolved (locked):** all KPIs present in the workbook
   sheet are required for MVP — total income, total saved, savings rate, category
   spending (all-time and 6-month), 6/12-month surplus rate, 6-month average
   surplus, best/worst month, positive months, contribution rate, portfolio
   liquid/volatile shares, money into crypto, and the forecast historical KPIs.
   The formula catalog F0–F20 is the contract. Extras (top concept, diagnostic
   strong/weak points, emergency coverage) wait for m2.9/m3.x.
2. ~~Salary income vs all income~~ **Resolved (locked):** to reproduce the sheet
   KPI, salary-basis income is derived with a `SUMIF`-equivalent heuristic —
   `note` contains `Salario` (case-insensitive) — and surfaced alongside an
   all-income variant (`Dash-Ahorro!B24` parity). A first-class salary flag can
   replace the heuristic later; no schema change in m1.6.
3. **How plans differ / forecast horizons.** Proposed: Plan = editable monthly
   amount; Histórico = average surplus of the last 6 complete months; Conservador =
   average surplus of the last 12 complete months × (1 − haircut). Confirm the
   windows, and whether to divide by the available months when fewer than 6/12
   exist (design requires ≥3 months for an indicator).
4. **Month-start preference and timezone.** Settings mentions base currency and
   "month start". Phase 1 proposes calendar months and the injected `Clock`'s local
   date; confirm no payday/custom month boundary is needed and how the user's
   timezone is determined.
5. **Contributed to savings.** The workbook's `F` column includes `Inver*` and
   `Ahorro*` concepts. Spendly has `investment_ops` (buy/sell) but no savings
   product. Proposed: contributed = net invested from m1.4; treat savings
   transfers as transfers and do not count them until a savings/goal semantic
   exists. Confirm whether a `savings` flag/account is needed in m1.6 or m3.3.
6. **Cumulative net worth.** The workbook includes an opening balance (`B5 = −8`)
   and `adjustments` (`Balanceo de cuenta`, `H`). m1.6 has neither, so it returns
   `cumulative_net_worth` computed from `net_savings` with
   `net_worth_basis = cumulative_net_savings`. Confirm this is acceptable until
   m2.6 (reconciliation) / m2.9 (advanced net worth), and how the UI should label
   the chart.
7. **Liquid balance.** The workbook's "Dinero líquido" is cash (`Data!N`); m1.4
   exposes liquid portfolio value (`class = fiat` + `kind = stablecoin`), not cash. Use the portfolio
   proxy, return `null` until m2.6, or add a cash balance source?
8. ~~Money into crypto~~ **Resolved (locked):** `money_into_crypto` = **net
   invested** (buys − sells) in volatile assets (`crypto/coin` +
   `commodity/metal`) over the selected period (F18); gross buys are not shown.
9. **Pending transactions.** Should dashboards include `status = 'pending'` rows
   or only `confirmed`? Proposed: confirmed only; pending imports do not affect
   figures until approved.
10. **Legacy note filters.** `Venta de activo`, `Inver*`, `Ahorro*` and
    `Balanceo de cuenta` are workbook note conventions. m1.6 relies on
    transaction types/categories; m1.7 must map these correctly (asset sales to
    investment sells, savings/investment to contributions, balance adjustments to
    a flag-false category or later `adjustments`). Confirm the mapping.
11. **Forecast params defaults.** Proposed `{planned 0, haircut 10 %, annual
    rates 0}`. Should the first `GET` prefill `planned_monthly_savings` with the
    historical 6-month average instead? Should a row be created lazily or only on
    first `PUT`?
12. **Percentage wire format.** Proposed: rates stored as fractions, API exposes
    percentage points as decimal strings (`"39.92"`). Confirm the frontend prefers
    points rather than fractions, and that `FormulaHelp` shows the same.
13. **Portfolio share denominator.** The workbook's "pesos % / crypto %" use the
    portfolio total (`54156.94697`), not cumulative net worth (`58034.09`).
    Confirm the UI label ("del portafolio" vs "del patrimonio").
14. **No-data policy.** Confirmed in this plan as `200` empty (not 404). Confirm
    this matches the frontend's empty-state expectations for Panel and each
    Análisis tab.
15. ~~Audit persistence~~ **Resolved (locked, consistent with m1.2):** Phase 1
    emits structured `tracing` audit events; no `audit_log` table.
