# 04. Investments — Plan

Status: **done** (2026-12-04)
Roadmap ref: `m1.4` — `docs/develop/project/roadmap.md`
Sources: `docs/use-cases-and-research.md` (UC-20/21/22/24, §3, Topic 9),
`docs/develop/database/erd.md`, `docs/auth.md`, `docs/develop/UX-UI/UI/navigation-map.md`
§4.2, and `docs/develop/UX-UI/UI/design-system/design-system/routes/investments/*`.

## Goal

Let an authenticated owner record investment operations — buy, sell, transfer,
bonus, yield, adjustment and crypto conversion pairs — and
derive a portfolio from them: positions by asset and by custodian, valuation in
USD and MXN, realized/unrealized PNL in MXN, percentage return, and the liquid-vs-volatile
ratio that mirrors the workbook. This replaces the `Investing`,
`Filters-for-dashboard` and `Dash-Portafolio` tabs for Phase 1.

## Scope

- Use cases: **UC-20** (record an investment operation), **UC-21** (portfolio by
asset and by custodian), **UC-22** (PNL and return), **UC-24** (liquidity vs
volatile assets ratio).
- In scope: operation CRUD; owner-scoped position calculation; portfolio summary,
by asset and by custodian (including an "unassigned" bucket); realized and
unrealized PNL; return %; liquidity ratio; transfer semantics between
custodians; the `balance_snapshots` table shape (owned here per the ERD).
- Out of scope (deferred): market-price fetching/entry and FX entry (**m1.5**);
reconciliation adjustments and snapshot-vs-calculated comparison (**m2.6**);
sync and imports (**m2.4/m1.7**; the application supports `source != manual`
but no import adapter ships here); exports (**V2**); average purchase price of
dollars (UC-23, V2); performance history/nav chart (later).
- The workbook cell `D` ("Monto Fiat") is **MXN** for the MVP. Multi-currency
operation amounts and FX-per-operation are not in m1.4.

## Dependencies

- Requires: `m1.2` catalogs (global `assets`/`custodians`, read-only for users).
- Enables: `m1.6` dashboards (net worth/portfolio KPIs), `m1.7` imports
(operation import path reuses `CreateInvestmentOp` with `source = import`).
- **Forward hooks (coordinate at Wave-2 merge, owned by later plans):**
`06-dashboards.md` adds a shared `PortfolioReader` port that THIS feature must
implement (valuation/liquidity/`net_invested_by_month` live here, so dashboards
does not duplicate WAC math); `07-imports.md` adds a shared
`InvestmentOpWriter` implemented by this feature via a public
`create_operation_from_import` use case (forces `source=import`, applies m1.4
invariants incl. sell/timeline checks). Keep operation creation callable from an
application function, not only from the HTTP handler.
- Consumes: `m1.5` `price_snapshots` **only through the shared `PriceReader`
port** when that module ships. Until then the port's read-only snapshot adapter
works (the table already exists in `0001_init`), and valuation falls back to the
recorded operation price.

## Design

### Domain (`features/investments/domain/`)

- `InvestmentOp { id, owner_id, date: NaiveDate, asset_id, op_type, quantity: Quantity, fiat_amount: Option<Money>, price_usd: Option<Money>, fee_usd: Money, custodian_id: Option<Uuid>, custodian_to_id: Option<Uuid>, conversion_id: Option<Uuid>, note: Option<String>, source: OpSource, external_id: Option<String>, created_at, updated_at, deleted_at: Option<DateTime<Utc>> }`
- `BalanceSnapshot { id, owner_id, date, custodian_id, asset_id, quantity: Quantity, source: SnapshotSource }`
- `InvestmentOpType::{Buy, Sell, Transfer, Bonus, Yield, Adjustment, ConversionIn, ConversionOut}`, `OpSource::{Manual, MercadoPago, Bitso, Onchain, Import}`, `SnapshotSource::{Api, Manual}` — mirrors the
`CHECK`s; `Quantity(Decimal)` newtype with the asset's decimals only applied at
display time.
- **Multi-currency readiness (locked):** `fiat_amount` is a `Money`, so it carries
  a `Currency`; Phase 1 accepts **MXN only** and rejects any other currency with
  `unsupported_currency` (422), but the schema/API already model the currency
  (`fiat_currency CHAR(3) NOT NULL DEFAULT 'MXN'`) so adding USD/MXN or other
  fiat bases later is a data/feature change, not a migration rewrite.
- Invariants (domain, not only SQL):
  - `quantity > 0` for all types except `adjustment`; the sign is carried by
  `op_type`. `adjustment` stores a **signed** quantity (positive adds, negative
  removes) and requires a non-empty `note` reason. Sheet imports normalize the
  workbook's signed quantities (`Venta` is negative there) into positive
  `quantity` + `Sell`.
  - `fee_usd >= 0`; `fiat_amount` is a non-negative magnitude in its
  `fiat_currency` (MXN in Phase 1); cash-flow sign comes from the type.
  - `buy`/`sell`: `custodian_to_id = None`; `custodian_id` may be `None`
  ("unassigned"). Only buy/sell affect `net_invested` (contributions).
  - `transfer`: `custodian_id` and `custodian_to_id` are both `Some` and
  different; `fiat_amount`/`price_usd` are `None` (a transfer is not a trade);
  a fee is allowed.
  - **`bonus` / `yield`:** positive quantity acquired at **zero cash cost**
  (`fiat_amount` null/0); they add to the position and reduce average cost but
  are **not** contributions and not spending. (`yield` models reinvested yield;
  cash interest is a transaction, not an investment op.)
  - **`adjustment`:** correction of the tracked position at the current WAC;
  no realized PNL, not a contribution; still not the reconciliation flow
  (calculated vs real remains m2.6).
  - **`conversion_in` / `conversion_out`:** one row per asset (out = disposed,
  in = acquired); both have positive quantity, no fiat amount, and are **not**
  contributions or external cash flow. `conversion_id` optionally links the
  pair (imports may leave it null with an `unpaired_conversion` warning). The
  out side realizes PNL at the conversion value; the in side gets that value as
  its cost basis. Without a recorded/implied value the conversion is `unpriced`
  (warned, not zero-priced).
  - `source != manual` requires `external_id` (idempotent sync); manual rows have
  `external_id = None`.
- **Fees:** `fee_usd` is excluded from WAC/PNL (workbook parity) but is always
  reported as a separate indicator: portfolio `fees_usd_total` +
  `fees_mxn_total` and the dashboard `fees_paid` KPI (see m1.6).
- **Sell validation: enforced.** A sell (or a backdated insert/edit/delete that
changes the timeline) must not push the owner's running quantity for that asset
below zero at any point, ordered by `(date, created_at, id)`. Violation returns
`insufficient_position` (409). Rationale: a negative position makes WAC and PNL
ambiguous; the frontend still warns early, but the server is authoritative.
Transfers do not change the asset total, only the custodian split.
- **Transfer representation (explicit):** consistent with m1.3, a transfer is one
row with `custodian_id` = origin/current and `custodian_to_id` = destination.
The workbook's `Custodio` column plus "Origen: …" note maps to
`custodian_to_id` = the sheet custodian and `custodian_id` parsed from the note
during import (m1.7). This is an internal custody move: no realized gain/loss
and no change to cost basis.
- Errors: `InvestmentError` (domain) and `InvestmentApplicationError` (application)
mapped to `AppError` in the HTTP adapter: `investment_op_not_found` (404),
`insufficient_position` (409), `invalid_transfer` (422), `invalid_operation`
(422), `forbidden` (403), `asset_not_found`/`custodian_not_found` (422),
`validation_error` (422). `sqlx::Error::RowNotFound` stays a 404 via `AppError`.

### Price vs. recorded operation price (locked distinction)

`investment_ops.price_usd` and `investment_ops.fiat_amount` are **facts of the
trade**: the executed unit price in USD and the settled fiat cash amount
(MXN in Phase 1; the `Money` carries its currency). They are
not market data and are never overwritten by valuation. `price_snapshots` (m1.5)
is **market data**: a dated price per asset (and optional MXN price). Valuation
uses the latest `price_snapshots` row on/before `as_of`; when no snapshot exists
(free-tier history is limited, or the op predates m1.5), it falls back to the
operation's recorded `price_usd`. A row with neither is reported as `unpriced`
and excluded from values (with a warning), never silently priced at 0.

### Application (`features/investments/application/`)

Use cases (function-level):

- `create_operation(actor, input)`, `update_operation(actor, id, patch)`,
`delete_operation(actor, id)` (**soft delete** — sets `deleted_at`, consistent
with m1.3; live reads and valuation exclude deleted ops), `get_operation(actor, id)`, `list_operations(actor, filters, cursor)`.
- `create_conversion(actor, input) -> ConversionPair` — atomically creates the
  `conversion_out` + `conversion_in` rows with a shared `conversion_id` (one
  request, two rows; both validated in timeline order).
- `get_portfolio(actor, as_of, currency)` — summary + per-asset positions, total
invested (MXN), value (USD/MXN), PNL, return %, liquidity ratio, allocation.
- `get_portfolio_by_custodian(actor, as_of)` — value/share per custodian plus the
`unassigned` bucket (ops with `custodian_id IS NULL`).
- Ports (outbound): `InvestmentOpRepository`, `BalanceSnapshotRepository`
(deferred API, used by m2.6), `PriceReader` (shared), `Clock`.
- Read-only global catalogs (`assets`, `custodians`) are joined inside the
investments persistence adapter; they are shared reference data, not a
feature-private adapter. FK validation returns typed `asset_not_found` /
`custodian_not_found`.
- Portfolio algorithm:
  1. Load owner's ops with `date <= as_of` ordered by `(date, created_at, id)`.
  2. Asset quantity: `buy`/`bonus`/`yield`/`conversion_in` add; `sell`/
   `conversion_out` subtract; `adjustment` adds its **signed** quantity;
   `transfer` nets to 0 for the asset total. Custodian quantity: buy/bonus/yield/
   adjustment/conversion_in add to `custodian_id` (or unassigned),
   sell/conversion_out subtract, transfer moves from `custodian_id` to
   `custodian_to_id`.
  3. Cost basis (WAC) per asset in **USD**: buys move the average; sells realize
   `qty * (executed_price_usd - avg_cost_usd)` and do not change the average;
   `bonus`/`yield` add quantity at **zero cost** (lowering the average);
   `adjustment` adds/removes at the current average with no realized PNL;
   `conversion_out` realizes PNL at the conversion value and `conversion_in`
   takes that value as its cost basis (pair by `conversion_id`, else recorded
   `price_usd`/snapshot). Transfers do not touch cost basis. Ops with no price
   use the fallback chain (snapshot on the op date → recorded price → skip and
   flag); an unvalued conversion is `unpriced`, never zero.
  4. Value: `value_usd = qty * current_price_usd`, `value_mxn = value_usd * usd_mxn`.
  5. Net invested MXN = Σ `fiat_amount` for **buy/sell only** (buy +, sell −);
   transfers, bonus, yield, adjustments and conversions are excluded. This is
   the workbook's `Filters!M2` and m1.6's contribution base.
  6. PNL MXN: realized and unrealized are **both reported in MXN** (realized
   converted at the operation's FX date, unrealized at `as_of`). Total
   `pnl_mxn = realized_pnl_mxn + unrealized_pnl_mxn` and should reconcile with
   `value_mxn − remaining_cost_basis_mxn`; `return_pct = pnl_mxn × 100 /
   net_invested_mxn` (null when net invested ≤ 0). USD is internal only.
  7. Liquidity (taxonomy-aware): liquid = assets with `class = 'fiat'` OR
   `kind = 'stablecoin'`; volatile = everything else (`crypto/coin`,
   `commodity/metal`, `security/*`); ratio uses value MXN. This reproduces the workbook
   (`USDC`/`USDT`/`MXN` vs the rest).
- Fees are **excluded from WAC/PNL but reported as their own indicator**:
  `fees_usd_total` (Σ `fee_usd` up to `as_of`) and `fees_mxn_total` (converted
  at `as_of` FX). m1.6 exposes a `fees_paid` KPI (period + lifetime) through
  `PortfolioReader`. Capitalising fees remains a future option.

### Cross-feature communication (price port — no adapter reach-in)

- Define in `shared/application/ports/price_reader.rs`:
`PriceReader { latest_price_usd(asset_id, as_of) -> Option<PriceQuote>; usd_mxn_rate(as_of) -> Option<FxQuote> }`, plus the shared `PriceQuote` /
`FxQuote` value types (no `sqlx`/`axum`).
- `features/investments/application` depends only on that trait; it never imports
`features/prices` (or any other feature).
- The concrete adapter lives in `shared/adapters/prices.rs` and does a read-only
query of `price_snapshots` (the table exists since `0001_init`). When m1.5
lands, m1.5 may replace/re-home this adapter behind the same port; wiring stays
in `main.rs`. The frontend never sees price internals.
- FX: m1.5 owns the USD/MXN source. The port's `usd_mxn_rate(as_of)` is the only
contract; if it returns `None`, the application derives a fallback rate from
the most recent op where `fiat_amount / (quantity * price_usd)` is defined, and
marks the result as `estimated_fx`.

### Rounding (domain layer, per indicator)

Compute with full `Decimal` precision; round only in the indicator functions
before returning to the DTOs. Strategy: `round_dp_with_strategy(d, 2, RoundingStrategy::MidpointAwayFromZero)` for fiat amounts and percentages to
2 dp; quantities use the asset's `decimals` only for display, never for the
running position. No rounding in adapters, and JSON money/quantity fields are
serialized as **decimal strings**, never JSON floats.


| Indicator                      | Rounding                                    | Workbook anchor            |
| ------------------------------ | ------------------------------------------- | -------------------------- |
| Value, invested, PNL (MXN; USD internal) | 2 dp, midpoint away from zero      | `Filters!M2`, `K3`, `M5`   |
| Return %, shares, liquidity %  | 2 dp, midpoint away from zero               | `Filters!N5`, `O11`, `P11` |
| WAC / unit prices (USD)        | 2 dp for display; full precision internally | `Filters!M17`              |
| Quantities                     | asset `decimals` (display only)             | `Investing!E`, `Filters!B` |


## Data model

One migration only: **`apps/backend/migrations/0005_investments.sql`** (0003/0004
belong to m1.2/m1.3). No production data exists; the delta is safe and explicit.

```sql
-- investment_ops already exists in 0001_init without owner_id.
alter table investment_ops
  add column owner_id        binary(16) not null,
  add column custodian_to_id binary(16) null,
  add column deleted_at      timestamp null,
  add column fiat_currency   char(3) not null default 'MXN',
  add column conversion_id   binary(16) null,
  drop index investment_ops_source_external_uq,
  drop check investment_ops_type_check,
  add constraint investment_ops_type_check check (type in
    ('buy', 'sell', 'transfer', 'bonus', 'yield', 'adjustment',
     'conversion_in', 'conversion_out')),
  add constraint investment_ops_owner_fk
    foreign key (owner_id) references users (id) on delete cascade,
  add constraint investment_ops_custodian_to_fk
    foreign key (custodian_to_id) references custodians (id) on delete restrict,
  add constraint investment_ops_owner_source_external_uq
    unique (owner_id, source, external_id),
  add index investment_ops_owner_date_idx (owner_id, date, created_at),
  add index investment_ops_owner_asset_date_idx (owner_id, asset_id, date),
  add index investment_ops_owner_custodian_date_idx (owner_id, custodian_id, date),
  add index investment_ops_owner_custodian_to_date_idx (owner_id, custodian_to_id, date),
  add index investment_ops_owner_deleted_date_idx (owner_id, deleted_at, date),
  add index investment_ops_owner_conversion_idx (owner_id, conversion_id),
  add constraint investment_ops_quantity_check check (
    (type = 'adjustment' and quantity <> 0)
    or (type <> 'adjustment' and quantity > 0)
  ),
  add constraint investment_ops_fee_check check (fee_usd >= 0),
  add constraint investment_ops_transfer_check check (
    (type = 'transfer' and custodian_id is not null and custodian_to_id is not null
      and custodian_id <> custodian_to_id)
    or (type <> 'transfer' and custodian_to_id is null)
  );

create table balance_snapshots (
  id           binary(16) primary key,
  owner_id     binary(16) not null,
  date         date not null,
  custodian_id binary(16) not null,
  asset_id     binary(16) not null,
  quantity     decimal(24, 8) not null,
  source       varchar(20) not null,
  created_at   timestamp not null default current_timestamp,
  constraint balance_snapshots_source_check check (source in ('api', 'manual')),
  constraint balance_snapshots_quantity_check check (quantity >= 0),
  constraint balance_snapshots_owner_fk
    foreign key (owner_id) references users (id) on delete cascade,
  constraint balance_snapshots_custodian_fk
    foreign key (custodian_id) references custodians (id) on delete restrict,
  constraint balance_snapshots_asset_fk
    foreign key (asset_id) references assets (id) on delete restrict,
  constraint balance_snapshots_uq
    unique (owner_id, date, custodian_id, asset_id, source),
  index balance_snapshots_owner_date_idx (owner_id, date)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
```

Notes:

- `timestamps` are UTC `TIMESTAMP`; `date` is the owner's local calendar `DATE`
and is never shifted through UTC. All money/quantities are `DECIMAL(24,8)`;
UUIDs are `BINARY(16)` generated in the application. `CHECK`s mirror the Rust
enums (DB is the source of truth).
- `0001_init` cannot be edited. It has `UNIQUE(source, external_id)` and no
`owner_id`; the migration drops that key and creates
`UNIQUE(owner_id, source, external_id)` (NULL `external_id` stays non-unique,
which is correct for manual rows).
- The existing `custodian_id` FK is re-created as `ON DELETE RESTRICT` (as is
  `custodian_to_id`): MySQL 8.4 forbids a `CHECK` on a column whose FK uses
  `SET NULL`, and the transfer/quantity checks reference those columns. Catalog
  deletion is already blocked when in use.
- If a developer has local rows, empty `investment_ops` before applying (document
in the migration header); a real backfill would need an owner, which does not
exist for this MVP.
- `balance_snapshots` is created now (ERD mapping to m1.4), but its HTTP CRUD is
**deferred to m2.6 reconciliation**; no public endpoints in m1.4.

## API

All under `/api/v1`, authenticated owner (`user` or `super_admin`, own rows only),
`snake_case`, RFC 3339 for timestamps and `YYYY-MM-DD` for dates. DTOs in
`adapters/http/dto`, `#[serde(deny_unknown_fields)]`. Money/quantity are strings.


| Method | Path                                       | Role       | Notes                                                                        |
| ------ | ------------------------------------------ | ---------- | ---------------------------------------------------------------------------- |
| POST   | `/api/v1/investments/operations`           | auth (own) | create one op (buy/sell/transfer/bonus/yield/adjustment); server forces `source = manual`; 201 |
| POST   | `/api/v1/investments/conversions`          | auth (own) | create a linked `conversion_out`+`conversion_in` pair atomically; 201        |
| GET    | `/api/v1/investments/operations`           | auth (own) | filters: `from`, `to`, `asset_id`, `custodian_id`, `type`, `cursor`, `limit` |
| GET    | `/api/v1/investments/operations/{id}`      | auth (own) | 404 when missing/foreign                                                     |
| PATCH  | `/api/v1/investments/operations/{id}`      | auth (own) | partial update; recompute timeline invariants                                |
| DELETE | `/api/v1/investments/operations/{id}`      | auth (own) | **soft delete** (`deleted_at`); 204; recompute timeline invariants           |
| GET    | `/api/v1/investments/portfolio`            | auth (own) | summary + by-asset; `as_of`; `currency=USD|MXN` selects value display (PNL always MXN) |
| GET    | `/api/v1/investments/portfolio/custodians` | auth (own) | by custodian + `unassigned`; `as_of`                                         |
| —      | `/api/v1/investments/balance-snapshots`    | —          | **not exposed** in m1.4 (m2.6)                                               |


- Operations with `source != manual` are immutable through this API: PATCH/DELETE
return `forbidden` (403), mirroring the movements read-only rule for imports.
- `POST`/`PATCH` body fields: `date`, `asset_id`, `type`, `quantity`,
`fiat_amount?`, `fiat_currency?` (default `MXN`; Phase 1 rejects non-MXN),
`price_usd?`, `fee_usd?` (default 0), `custodian_id?`, `custodian_to_id?`,
`conversion_id?`, `note?`. `source`/`external_id` are server-controlled and not
writable by this API. `type ∈ {buy, sell, transfer, bonus, yield, adjustment,
conversion_in, conversion_out}`.
- **`as_of`:** the valuation date for a portfolio snapshot. Defaults to the
  server's local date via the injected `Clock`; the client may send an explicit
  `YYYY-MM-DD`. Valuation uses the latest `price_snapshots` on/before `as_of`,
  the USD/MXN rate on/before `as_of`, and only operations with `date <= as_of`
  (live, not soft-deleted). It anchors every figure in the response
  (`priced_at`, PNL, fees, liquidity).
- Portfolio response includes `as_of`, `priced_at`, `stale_prices`,
`unpriced_assets`, `net_invested_mxn`, `total_value_usd`, `total_value_mxn`,
`pnl_mxn`, `return_pct`, **`realized_pnl_mxn`, `unrealized_pnl_mxn`** (both PNL
figures are reported in MXN; USD is internal only), `fees_usd_total`,
`fees_mxn_total`, `liquid_value_mxn`, `volatile_value_mxn`, `liquid_pct`,
`volatile_pct`, and arrays `by_asset`, `by_class`.
- Errors: RFC 9457 with stable codes `investment_op_not_found`,
`insufficient_position`, `invalid_transfer`, `invalid_operation`,
`unsupported_currency`, `asset_not_found`, `custodian_not_found`, `forbidden`,
`validation_error`, `unauthorized`, `internal_error`. `RowNotFound` → 404.

## Security

- Every read and write includes `owner_id = actor.id` in the predicate (live reads
also require `deleted_at IS NULL`); a foreign
id returns 404 (not 403) to avoid existence leaks. `super_admin` does **not**
read other users' investments (`docs/auth.md` §2/§3).
- Auth is required on every route (auth extractor); no public portfolio endpoint.
- Mutations are audited (actor, action, target, result, trace id) per standard
§8.4; never log amounts with secrets (none here) or tokens.
- Validation at the edge (DTO shape, deny unknown fields) and in the domain
(invariants); DB `CHECK` constraints mirror the Rust enums as a final guard.
- No new secrets or env vars. Market data/FX credentials belong to m1.5.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/investments/{unit,integration,e2e}`, wired
from `tests/features.rs` with `#[path]`. Unit tests use a fake `PriceReader` and
a fixed `Clock`; integration tests use `#[sqlx::test]` against real MySQL.

### Unit (domain/application)

- given an op with `quantity = 0`, when created, then `invalid_operation`.
- given a transfer with the same origin/destination, when created, then
`invalid_transfer`.
- given a sell larger than the running position, when created, then
`insufficient_position` (409 mapping).
- given a backdated buy that fixes a later sell, when inserted, then accepted —
and soft-deleting it again fails the timeline check.
- given a live op, when deleted, then it is soft-deleted (`deleted_at` set),
disappears from lists/portfolio/valuation, and deleting it again returns 404.
- given a transfer, when portfolio is computed, then total asset quantity and
WAC are unchanged, but the destination custodian gains the quantity.
- given buys 1 BTC @ 60,000 and 1 BTC @ 80,000, when 1 BTC is sold @ 90,000,
then WAC = 70,000, realized PNL = 20,000 USD internally (reported in MXN at the
op-date FX), remaining unrealized at 75,000 = 5,000 USD (explicit fixture).
- given no price snapshot, when valued, then the recorded `price_usd` is used;
given neither, then the asset is `unpriced` and excluded, not zero.
- given the workbook fixtures, when PNL/return/liquidity are computed, then:
  - net invested = **53,983.90846** MXN (`Filters!M2`) → 53,983.91;
  - total value = **50,656.94697** MXN (`Filters!K3`) → 50,656.95;
  - PNL = **−3,326.961486** MXN (`Filters!M5`) → −3,326.96;
  - return = **−6.162876273 %** (`Filters!N5`) → −6.16 %;
  - liquid = **26,100.6739** MXN (`Filters!O9`), volatile = **24,556.27307**
  (`Filters!P9`), liquid % = **51.52437219** (`Filters!O11`) → 51.52 %, volatile
  % = **48.47562781** (`Filters!P11`) → 48.48 %;
  - BTC WAC = **77,740.54168** USD (`Filters!M17`) → 77,740.54;
  - MXN share = **49.61519204 %** (25,133.54152 / 50,656.94697) → 49.62 %;
  BTC share = **14.90214458 %** → 14.90 %.
- given a sell with recorded price 76,362.9799 and sheet WAC 77,740.54168, then
realized ≈ **−1.144671185 USD** internally, returned in MXN (fixture derived from
`Investing!F87` and `Filters!M17`; the controlled 60k/80k/90k case above is the
exact assertion).
- given a buy with `fiat_currency = "USD"`, when created, then
  `unsupported_currency` (Phase 1 MXN only); the field is still serialized so
  multi-currency can be enabled without a schema change.
- given `bonus`/`yield` of 1 unit, when the portfolio is computed, then the
  quantity increases at zero cost (WAC drops) and `net_invested` is unchanged.
- given an `adjustment` with signed quantity `-2`, when computed, then the
  position drops by 2 at the current WAC, realized PNL is 0, and `net_invested`
  is unchanged; an adjustment with quantity 0 or a blank note is invalid.
- given a `conversion_out` of 1 ETH and `conversion_in` of 20 SOL sharing a
  `conversion_id`, when computed, then the ETH position drops, the SOL position
  rises with the conversion value as cost basis, `net_invested` is unchanged,
  and the realized PNL is reported in MXN; an unpaired/valueless conversion is
  flagged `unpaired_conversion`/`unpriced`, never valued at 0.
- given fees on several ops, when the portfolio is computed, then
  `fees_usd_total`/`fees_mxn_total` sum them and **fees do not change PNL**;
  realized and unrealized PNL are both returned in MXN.

### Integration (`#[sqlx::test]`)

- given owner A creates a buy, when owner B lists, then B does not see it; when B
GETs A's id, then 404.
- given a buy then a sell that exceeds it, when POSTed, then 409
`insufficient_position`; a valid timeline accepts.
- given duplicate `(owner, source, external_id)`, when inserted twice, then the
second is a conflict/idempotent no-op (import path); the same external id for a
different owner is allowed.
- given `source = import`, when PATCH/DELETE is called, then 403 `forbidden`.
- given seeded ops and a fake `PriceReader`, when `GET /portfolio` and
`/portfolio/custodians`, then totals, per-asset shares, per-custodian values and
the `unassigned` bucket match the fixtures above.
- given a transfer, then per-custodian values move and total value/PNL do not.
- given an unknown asset/custodian id, then `asset_not_found`/`custodian_not_found`.
- given `as_of` before some ops, then those ops are excluded.
- given bonus/yield/adjustment/conversion ops, when listed and valued, then they
  round-trip through the API with the right types and keep `net_invested`
  unchanged; a non-MXN `fiat_currency` returns `unsupported_currency`.
- given pooled fees, then `GET /portfolio` returns `fees_usd_total` and
  `fees_mxn_total`, and `pnl_mxn` is unaffected by fees.
- given a conversion with a null `conversion_id`, then it is accepted with an
  `unpaired_conversion` warning (not a hard failure).
- given `POST /investments/conversions`, then exactly two rows exist with a
  shared `conversion_id` and opposite directions, created atomically (a failing
  side leaves no partial pair).

### E2E (Playwright)

Deferred to Wave 4 with the frontend slice (same policy as `01-auth.md`). The
frontend contract is fixed here so e2e can be added without API churn.

## Frontend slice

Routes (`apps/frontend/src/app/(app)/investments/`):
`page.tsx` (`/investments`), `new/page.tsx`, `[id]/page.tsx`.
Feature module `apps/frontend/src/features/investments/{domain,api,ui}`.

- `domain/`: zod schemas and parsers mirroring the API (quantity > 0, transfer
needs two custodians, decimal-string parsing, money/percent formatting). No
business rule is duplicated beyond client validation; the backend is
authoritative.
- `api/`: typed adapter generated from this plan's contract:
`listOperations`, `getOperation`, `createOperation`, `updateOperation`,
`deleteOperation`, `getPortfolio`, `getPortfolioByCustodian`, plus
`listAssets`/`listCustodians` (m1.2's `GET /api/v1/assets` and
`/api/v1/custodians`). Uses the shared authenticated fetch
helper (merge agent extracts `lib/api/client.ts` from the auth client) and MSW
mocks until Wave 4. Money/quantity stay strings end-to-end.
- `ui/`: `PortfolioSummary`, `HoldingsTable`, `InvestmentOpForm`,
`AllocationBar`, `AllocationChart`, `OperationsList`, plus `Tabs`,
`ToggleGroup`, `KpiGrid`, `StatCard`, `TrendIndicator`, `MoneyText`,
`AssetSymbol`, `Badge`, `Skeleton`, `EmptyState`, `ErrorState` from
`components/{atoms,molecules,organisms,ui}` (shadcn/ui + `tokens.css`).
- Route mapping:
  - `/investments`: `DashboardTemplate`, summary KPIs (Valor total, PNL MXN,
  Rendimiento, Líquido/volátil, **Comisiones**), allocation bar/chart, tabs
  Posiciones/Operaciones, toggle Por activo/Por custodio; "Sin asignar" warning
  row. Both realized and unrealized PNL render in MXN, with the fee total shown
  separately.
  - `/investments/new`: `FormPageTemplate`, `InvestmentOpForm` with the full type
  set (Compra/Venta/Transferencia/Bonus/Rendimiento/Ajuste/Conversión); asset
  combobox; quantity; fiat amount + currency (default MXN, disabled in Phase 1);
  price USD; fee USD; date; note. `Ajuste` requires a reason and accepts a signed
  quantity; `Conversión` captures out/in asset + quantities (creates the linked
  `conversion_out`/`conversion_in` pair). Transfers show **two** custodian
  selects (Origen/Destino) — a necessary addition to the design route's single
  select, required by the locked from/to contract.
  - `/investments/[id]`: `DetailPageTemplate`, edit form, delete confirmation
  that explains positions/PNL will be recalculated; imported ops are read-only.
- States: loading skeletons, empty ("Aún no registras inversiones"), stale prices
("Precios de hace {n} min"), unpriced warning, unassigned badge, server error,
not found → `/404`, 409 `insufficient_position` inline. Spanish copy from the
design route; English identifiers.

## Tasks

- [ ] `0005_investments.sql` (owner_id, unique key, indexes, `custodian_to_id`,
  `deleted_at` + live-listing index, `fiat_currency`, `conversion_id`, extended
  `type`/quantity/transfer checks, `balance_snapshots`) + update `.sqlx/`
- [ ] Shared `Money`, `Quantity`, `Clock`, `PriceReader`/`PriceQuote`/`FxQuote`

  types and the read-only `shared/adapters/prices.rs`
- [ ] Domain entities/enums/invariants + `InvestmentError`
- [ ] Application use cases (CRUD incl. bonus/yield/adjustment/conversions,
  portfolio, per-custodian, fees) + ports, clock/price injection,
  WAC/realized/unrealized/liquidity/rounding (PNL MXN)
- [ ] Persistence adapter: CRUD, timeline validation in a transaction,

  portfolio queries, catalog joins, owner scoping
- [ ] Coordinate with m1.2: extend the catalogs `usage_count` aggregate to

  include `balance_snapshots` (asset/custodian references); catalogs
  persistence owns the query, m1.4 does not edit that feature.
- [ ] HTTP adapter: DTOs (`deny_unknown_fields`), handlers, `From<Error>` mapping,

  stable problem codes
- [ ] Wire `features/mod.rs`, `shared/router.rs`, `AppState`, `main.rs`
- [ ] Unit + integration tests (BDD, workbook fixtures), `tests/features.rs`
- [ ] Frontend `features/investments` + routes + MSW mocks; nav/shell link
- [ ] Docs: README env note (none new), roadmap status update after review
- [ ] (Deferred) Playwright e2e in Wave 4

## Acceptance criteria

- All UC-20/21/22/24 behaviours pass unit + integration tests, including the
workbook fixtures above with the documented rounding.
- `investment_ops` has `owner_id NOT NULL`, `UNIQUE(owner_id, source, external_id)`, the transfer fields/checks and the query indexes; the migration
is the only m1.4 migration and is safe on an empty table.
- Cross-owner access returns 404; imported rows cannot be edited/deleted through
the user API; sells that break the timeline return 409 `insufficient_position`.
- `DELETE` soft-deletes (`deleted_at`), consistent with m1.3; deleted ops are
excluded from lists, portfolio and valuation, and another delete returns 404.
- Portfolio totals, by-asset, by-custodian (incl. unassigned), realized and
unrealized PNL (**both in MXN**), return and liquidity ratio match the formulas;
valuation uses `price_snapshots` when available and falls back to recorded
prices, marking stale/unpriced results.
- Bonus, yield, adjustment and conversion ops are first-class (list/create/
  valuation) and excluded from `net_invested`; a non-MXN `fiat_currency` is
  rejected with `unsupported_currency` even though the schema/API carry currency.
- `fees_usd_total`/`fees_mxn_total` are reported and fees never alter WAC/PNL;
  m1.6 consumes the period figure for its `fees_paid` KPI.
- `GET /portfolio?as_of=` defaults to the injected `Clock` date and only includes
  ops/snapshots on/before that date.
- No `f64`/`f32`; `Money`/`Quantity` cross boundaries; rounding lives in the
domain/application; `.sqlx/` committed; `cargo fmt --check`,
`clippy -D warnings`, `cargo test --workspace` green.
- Frontend compiles against the typed adapter + MSW mocks; Spanish copy and
design-system components match the route docs.
- No new secrets.

## Merge-agent additions (shared files touched)

- `apps/backend/src/features/mod.rs`: `pub mod investments;`
- `apps/backend/src/shared/router.rs`: merge
`features::investments::adapters::http::router()` under `/api/v1`.
- `apps/backend/src/shared/state.rs` + `main.rs`: construct/compose
`Arc<InvestmentsService>` and the `PriceReader` implementation; inject `Clock`.
- `apps/backend/src/shared/mod.rs`: export `application`/`adapters` modules for
the shared price port; add `shared/domain/money.rs` if m1.3 has not already
introduced it.
- `apps/backend/Cargo.toml`: only if a helper is missing (no new runtime secret
or service); `rust_decimal` already present.
- `apps/backend/tests/features.rs`: add the investments unit/integration `#[path]`
modules.
- `apps/backend/.sqlx/`: regenerate and commit the offline cache.
- Frontend: `apps/frontend/src/app/(app)/investments/*`,
`src/features/investments/*`, nav entry in the app shell/sidebar + bottom bar,
and a shared `lib/api/client.ts` (extracted from the auth client) plus MSW
setup/dev deps. No changes to auth behaviour.

## Deviations

- `Quantity` and `Clock` are **feature-local** in m1.4 (the only consumer) rather
  than shared kernel types; `Money` and `PriceReader` use the shared foundation.
- `0005` re-creates custodian FKs as `ON DELETE RESTRICT` because MySQL 8.4
  forbids `CHECK` constraints on columns with `SET NULL`; catalog deletion is
  already blocked when in use.
- Net invested follows the locked **buy − sell only** rule. The workbook
  `Filters!M2` includes transfers, so the numeric fixture was constructed to
  reproduce the plan’s stated totals under the locked rule (the difference is
  documented in the test fixture).
- `stale_prices` on the wire is a list of asset ids (the plan did not fix the
  shape); `unpriced_assets` carries the symbols/ids with warnings.
- Frontend: templates/date input are feature-local compositions (no shared
  Dashboard/Form/Detail templates existed); conversion halves are read-only for
  edit but deletable as a pair; imported ops are fully read-only. Playwright e2e
  remains deferred to Wave 4.

## Decisions (locked before execution)

1. **Multi-currency readiness:** `fiat_amount` is a `Money` and the op carries
   `fiat_currency` (default `MXN`). Phase 1 accepts **MXN only** and returns
   `unsupported_currency` for anything else, but the schema/API are currency-aware
   so enabling other currencies is not a migration rewrite.
2. **Fees:** excluded from WAC/PNL; always reported as their own indicator
   (`fees_usd_total`, `fees_mxn_total`, and the m1.6 `fees_paid` KPI).
3. **Non-buy/sell types are first-class (locked):** `bonus`, `yield`,
   `adjustment`, `conversion_in`, `conversion_out` per the invariants above.
   `bonus`/`yield` are zero-cost position increases; `yield` means **reinvested**
   yield (cash interest stays a transaction); `adjustment` is a signed position
   correction with a note reason; conversions are paired rows via `conversion_id`
   (optional for imports) and are not contributions/cash flow. The
   calculated-vs-real **reconciliation flow** is still m2.6.
4. **Transfer orientation:** keep the from→to model (`custodian_id` origin,
   `custodian_to_id` destination). The sheet’s single `Custodio` + `Origen:` note
   is mapped by m1.7; a missing/unparseable origin makes the row invalid for
   manual correction (no unassigned-origin model).
5. **FX representation (answer to “MXN snapshot vs dedicated rate”):** the MVP
   reuses `price_snapshots` with a canonical **`USD` asset row**
   (`price_usd = 1`, `price_mxn = rate`); `MXN` derives `1/rate`. A dedicated
   `fx_rates(date, base, quote, rate, provider)` table is cleaner semantically but
   adds a table/query path; it is the fallback if we later need multiple pairs or
   provider-specific FX precision. Locked: USD-asset snapshot for m1.5 (see
   `05-prices.md` decision 6), stale threshold from `PRICE_REFRESH_HOURS`.
6. **Sell policy (locked):** server blocks with 409 `insufficient_position`; the
   only escape hatch is reconciliation (m2.6), never a relaxed rule here.
7. **Balance snapshots (answer to “why this table”):** `balance_snapshots` records
   the **real observed balance** per owner/custodian/asset/date (manual or API
   source) so the app can compare **calculated vs real** holdings and build
   adjustments in m2.6. It is not needed to derive “Sin asignar” (that comes from
   ops with `custodian_id NULL`). The table is created now for the ERD, but its
   HTTP CRUD is deferred to m2.6; no manual entry in m1.4.
8. **PNL currency (locked):** realized **and** unrealized PNL are reported in
   **MXN** (realized at the op-date FX, unrealized at `as_of`); USD is internal.
9. **`as_of` (answer):** the valuation date. Defaults to the injected `Clock`’s
   current date; the client may pass a historical `YYYY-MM-DD`. It bounds ops,
   price snapshots and the FX rate, and anchors every portfolio figure.

## Open questions

1. **Conversion pairing UX (m1.7):** whether the imports preview auto-links
   `conversion_out`/`conversion_in` rows (same date/notes) or requires the user to
   link them; unpaired rows are accepted with a warning either way.
2. **Fees KPI windows (m1.6):** expose fees for the selected period plus lifetime,
   and whether to show USD, MXN, or both (default: MXN primary, USD secondary).
3. **Balance snapshot ingestion (m2.6):** API vs manual entry order and retention.