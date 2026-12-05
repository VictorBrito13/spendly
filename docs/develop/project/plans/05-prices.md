# 05. Prices & FX — Plan

Status: **proposed** (2026-12-04)
Roadmap ref: `m1.5` — `docs/develop/project/roadmap.md`
Sources: `docs/use-cases-and-research.md` (UC-44; Topic 4 prices & FX; Topic 9
formulas; Topic 11 API limits), `docs/develop/database/erd.md`
(`price_snapshots`, `assets`), `docs/development-standard.md` §§1–8,
`docs/auth.md` (roles/permissions), `docs/develop/UX-UI/UI/navigation-map.md`,
`docs/develop/UX-UI/UI/design-system/design-system/README.md`, and
`apps/backend/migrations/0001_init.sql` / `0002_auth.sql` (schema reality).

> **Scope supersedes the roadmap label.** The roadmap row still says “manual
> MVP”. m1.5 now ships **automated fetching (CMC primary + CoinGecko fallback)
> plus manual override**, and deprecates the old manual-only framing. This plan
> does not edit `roadmap.md`; the roadmap text/status update is a docs/merge-agent
> task after review. Historical deep backfill stays deferred to **m2.7**.

## Goal

Give Spendly a single, durable source of **market prices and the USD/MXN rate** so
investments and dashboards can value holdings in USD and MXN without manual data
entry every day. A scheduled job refreshes current quotes from CoinMarketCap (CMC)
with CoinGecko as fallback, writing dated `price_snapshots`; a manual override
(`provider = 'manual'`) keeps the app usable when quotas are exhausted or the
provider is offline. Other features consume prices only through the shared
`PriceReader` port, never through this feature's adapters. This fulfils **UC-44**
(MXN base; USD/assets with the day's rate), with the free-tier historical
limitation recorded explicitly for m1.7 and paid backfill deferred to m2.7.

## Scope

- Use cases: **UC-44** (multi-currency; MXN base; USD/assets valued with the
  operation's day rate, or the recorded operation price when no historical
  snapshot exists).
- In scope:
  - `price_snapshots` as a **global** (no `owner_id`) table owned by this module.
  - Automated **daily refresh** of current quotes: crypto (coins +
    stablecoins) and metal tokens from CMC; USD/MXN from CMC
    fiat/price-conversion quote; CoinGecko
    fallback for crypto and any rate support it provides.
  - Configurable provider failover order, a background scheduler, and a manual
    **refresh-now** endpoint.
  - Manual override rows (`provider = 'manual'`) that win over API rows for the
    same `(date, asset_id)`; used for quota-exhausted/offline days.
  - Shared `PriceReader` port consumed by m1.4/m1.6; typed read API for the
    frontend; typed problem codes; audit; tests.
  - Frontend **read** adapter + MSW mocks **and the super_admin manual-override
    UI** (locked): a “Precios manuales” dialog + “Actualizar precios” action on
    the admin assets catalog surface.
- Out of scope (deferred):
  - **Paid historical backfill / per-operation history** — **m2.7**. Free/basic
    tiers provide current quotes only; see “Historical limitation”.
  - **Banxico** (not required; USD/MXN comes from CMC, manual override as backstop).
  - **Secret-management UI (UC-41)** — V2 / m2.11. Keys stay env-only here.
  - Price charts/history UI, streaming/websockets, per-user prices.
  - Currency conversion as a public endpoint (the `convert` use case is internal
    for m1.4/m1.6).
  - Automatic filling of historical `investment_ops.price_usd` (m1.7 imports use
    the recorded price; see limitation).

## Dependencies

- **Requires:** `m1.2` catalogs (`assets`, including seeded `USD`, `BTC`, `ETH`,
  `USDC`, `USDT`, `PAXG`, `XAUT`, `TRX`, `XLM`, `LINK`, and `MXN` as base). Auth
  (`m1.1`) for the extractors/role guard.
- **Consumed by:** `m1.4` investments (shared `PriceReader`); `m1.6` dashboards
  **indirectly through the shared `PortfolioReader`** (its investments-backed
  implementation uses `PriceReader`; dashboards only calls `usd_mxn_rate` directly
  if a forecast needs an explicit FX rate); `m1.7` imports (historical valuation
  limitation).
- **Enables:** `m2.7` paid historical backfill (same table/port; additional
  provider capabilities and a backfill job).
- **Schema reality:** `0001_init` already declares `price_snapshots` with the ERD
  columns and `UNIQUE(date, asset_id, provider)`. m1.5 owns the table and its one
  migration finalizes it (`0006_prices.sql`); it must **not** reach into catalogs
  or investments migrations. `0005_investments.sql` and this plan may both be in
  flight in parallel; `0006` is numbered after them.

## Design

### Domain (`features/prices/domain/`)

- `PriceSnapshot { id: Uuid, date: NaiveDate, asset_id: Uuid, price_usd: Decimal,
  price_mxn: Option<Decimal>, provider: ProviderId, created_at: DateTime<Utc> }`.
- `ProviderId = Manual | Cmc | CoinGecko` with `as_str()` →
  `manual | cmc | coingecko`, mirroring the DB `CHECK`. Unknown DB values map to
  `Internal` (never panic).
- Value types: `PriceQuote { asset_id, price_usd, price_mxn?, as_of, provider,
  is_manual }`, `FxQuote { usd_mxn, as_of, provider, is_manual }`.
- Invariants (domain, mirrored by DB `CHECK`):
  - `price_usd > 0`; `price_mxn`, when present, `> 0`. Zero/negative and
    non-finite/float input are rejected (`Decimal` only, never `f64`/`f32`).
  - The asset must exist in the global `assets` catalog (`asset_not_found`).
  - One row per `(date, asset_id, provider)`; upserts are idempotent.
  - `date` is a calendar date (`DATE`, no UTC shift). API writes reject future
    dates; backdated manual rows are allowed (offline days).
  - `provider = 'manual'` is server-owned; it must never be supplied by an API
    client.
  - The **USD/MXN canonical row** is the `USD` asset snapshot with
    `price_usd = 1` and `price_mxn = rate`. `MXN` is the base asset and is not
    fetched or stored; `PriceReader` derives its USD price as `1 / rate`.
- Errors: `PriceError { InvalidPrice(String), AssetNotFound, ProviderUnavailable
  { provider }, RefreshFailed { failures }, Forbidden }` mapped to `AppError`.
  Provider parsing/fetch errors remain in the adapter and are sanitized before
  crossing the boundary (no upstream body or key in the error).

### Ports

**Outbound provider port** (feature application owns it):

```text
#[async_trait]
trait PriceProvider {
    fn id(&self) -> ProviderId;
    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError>;
    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError>;
}
```

`ProviderQuote { symbol: String, price_usd: Decimal, price_mxn: Option<Decimal> }`.
`ProviderError = Unavailable | RateLimited | InvalidResponse | UnsupportedSymbol`.
`Unavailable`/`RateLimited`/`InvalidResponse` trigger failover;
`UnsupportedSymbol` skips only that symbol.

**Shared cross-feature port** (Merge-agent addition, defined here and consumed by
m1.4; declaration must stay exactly compatible with `04-investments.md`):

- `shared/application/ports/price_reader.rs`:
  `#[async_trait] trait PriceReader { async fn latest_price_usd(asset_id: Uuid,
  as_of: NaiveDate) -> Option<PriceQuote>; async fn usd_mxn_rate(as_of:
  NaiveDate) -> Option<FxQuote>; }` plus `PriceQuote`/`FxQuote` (no `sqlx`,
  `axum`, or `serde`).
- The concrete adapter is `shared/adapters/prices.rs`, doing a read-only query of
  `price_snapshots`. It is **not** in `features/prices/adapters`; m1.4 must not
  import this feature. DB errors return `None` (logged), so valuation falls back
  to the recorded operation price — never a 500 and never a zero price.
- Shared `Clock` for deterministic dates in tests.

### Application (`features/prices/application/`)

Use cases (function-level):

- `refresh_prices(actor, scope) -> RefreshReport` — manual/background refresh.
- `upsert_manual_price(actor, input) -> PriceSnapshot` — super_admin override.
- `get_latest(asset_id?, as_of) -> LatestPrices` — read view; manual precedence.
- `get_fx(as_of) -> FxQuote` — USD/MXN read.
- `convert(amount: Money, target: Currency, as_of) -> Result<Money, PriceError>`
  — internal MXN↔USD helper used by m1.6; not exposed on the API.

**Refresh algorithm (failover + free-tier friendliness):**

1. Determine target assets: all catalog assets with `class = 'crypto'` (kind
   `coin` or `stablecoin`) or `class = 'commodity'` (kind `metal`), plus `USD`
   for FX; `MXN` is skipped (base). Other classes are ignored until they have a
   provider mapping.
2. Without `force`, skip assets that already have a snapshot for the target date
   (any provider), so restarts/manual retries do not burn quota.
3. Walk providers in configured order (`PRICE_PROVIDER_ORDER`, default
   `cmc,coingecko`). Fetch the remaining batch from the first provider; on
   `Unavailable`/`RateLimited`/`InvalidResponse`, log a warning and try the next.
   Missing/unsupported symbols fall through to the next provider.
4. Validate provider quotes (positive, parseable decimal, known symbol) and
   upsert `(date, asset_id, provider)` rows. Old rows are never deleted.
5. Fetch USD/MXN in provider order; upsert the `USD` asset row with
   `price_usd = 1`, `price_mxn = rate`.
6. Return `RefreshReport { refreshed_at, updated, skipped, failures[],
   provider_attempts[] }`. Partial failures are reported, not fatal. **Total**
   failure writes nothing, keeps the last good snapshot, and returns
   `price_refresh_failed` (manual) or logs a warning (job). No `panic`/`unwrap`.

The job is **single-flight** (a process-wide async mutex around `refresh_prices`)
so overlapping ticks/manual calls cannot double-spend quota.

**Manual override:** force `ProviderId::Manual`; validate positive price and
asset; for the `USD` asset require `price_usd = 1` and a positive `price_mxn`
(the rate). Upsert on `(date, asset_id, 'manual')`. Reads prefer `manual` over
API rows **for the same date**; an API row on a newer date still wins (manual is
a same-day override, not a permanent pin).

**Latest lookup (manual precedence):**

```sql
select id, date, asset_id, price_usd, price_mxn, provider, created_at
from price_snapshots
where asset_id = ? and date <= ?
order by date desc, (provider = 'manual') desc, created_at desc
limit 1
```

`stale` is derived as `snapshot.date < as_of` **or** `created_at` older than
`PRICE_REFRESH_HOURS`; it is returned with the read so m1.4/m1.6 can show
“Precios de hace {n} min”.

**Rounding:** store full `DECIMAL(24,8)`; do not round in adapters. `convert`
rounds money to 2 dp with `MidpointAwayFromZero`; valuation rounding belongs to
the m1.4/m1.6 indicator layer. Wire values are decimal strings, never JSON floats.

### Adapters

- `adapters/prices/cmc.rs`: CMC HTTP adapter. Key in the `X-CMC_PRO_API_KEY`
  header (never a query string). Batch crypto quotes + fiat/USD-MXN quote; symbol
  batch, positive validation, typed errors. Base URL fixed to CMC’s documented
  API; timeout and a single bounded retry on transient failure.
- `adapters/prices/coingecko.rs`: CoinGecko fallback. `COINGECKO_BASE_URL`
  (default `https://api.coingecko.com/api/v3`), optional `x-cg-demo-api-key`
  header. Uses a static symbol→CoinGecko-id map (`BTC→bitcoin`, `ETH→ethereum`,
  `USDC→usd-coin`, `USDT→tether`, `PAXG→pax-gold`, `XAUT→tether-gold`,
  `TRX→tron`, `XLM→stellar`, `LINK→chainlink`); unknown symbols are
  `UnsupportedSymbol`. Rate fallback is best-effort “where supported”; if
  CoinGecko cannot supply USD/MXN, the last good row/manual override remains.
- `adapters/persistence.rs`: MySQL repository with compile-time checked
  `query!`/`query_as!`: upsert, latest, list-latest, provider-ordered reads.
  Unique/FK violations map to typed errors; `RowNotFound` → `NotFound`.
- `adapters/http/`: DTOs (`#[serde(deny_unknown_fields)]`), thin handlers,
  router, `From<PriceError> for AppError`, role guard for writes.
- **Scheduler:** feature-owned `refresh_scheduled(&AppState)` called from
  `shared/jobs.rs` (replaces the placeholder tick). Interval =
  `PRICE_REFRESH_HOURS` (default 24; `0` disables automation). On boot, run once
  only if today’s snapshot is missing (`force = false` logically).
- **HTTP client:** `reqwest` (rustls) injected into the provider adapters so
  contract tests can point them at a mock server.

### Coverage & failover summary

| Data | Primary | Fallback | Notes |
| --- | --- | --- | --- |
| Crypto (coin/stablecoin) / metal | CMC | CoinGecko | batch; positive decimals |
| USD/MXN | CMC fiat/price-conversion quote | CoinGecko where supported | canonical row = `USD` asset (`price_usd=1`, `price_mxn=rate`) |
| MXN | base asset | — | not fetched; reader derives `1/rate` |
| Offline / quota exhausted | manual override | last good snapshot | `provider='manual'` wins same-day |

### Rate-limit & caching budget (Topic 4 deliverable)

Assumptions (verify exact plan terms during Topic 4 sign-off; the design does not
depend on them):

- ~11 priced assets (`BTC, ETH, TRX, XLM, LINK, USDC, USDT, PAXG, XAUT, USD`) →
  one or two batched calls per provider per refresh.
- CMC Basic free tier ≈ 10,000 credits/month with a per-minute cap; CoinGecko
  demo tier is lower and is **fallback only**.
- One scheduled refresh/day → ~30–60 provider calls/month (~1–2 calls/day), i.e.
  well under 1% of the CMC monthly budget even if credits are charged per symbol
  (11 symbols × 30 days ≈ 330). Manual refreshes add calls.

Controls:

1. **DB is the cache.** `price_snapshots` is day-grained; reads never call a
   provider. `PriceReader` is DB-only.
2. **Skip-if-today:** a refresh without `force` skips any asset that already has
   a snapshot for the target date.
3. **Single-flight:** one refresh at a time per process; no overlapping job +
   manual calls.
4. **Fallback only on failure:** CoinGecko is not called when CMC succeeds.
5. **Manual cap:** the refresh endpoint is `super_admin` and reuses the global
   mutation rate limiter; a second manual refresh without `force` is effectively
   a no-op for same-day assets.
6. **Backoff:** one bounded retry with jitter on transient/HTTP 429; then failover
   and keep the last good row. Never retry in a tight loop.
7. **Budget guard:** log `provider_attempts` and `updated` counts per run; a
   future counter can alert if calls/day exceed the documented budget.

Attribution/terms (Topic 11): record provider attribution terms during research
sign-off; if required, expose it in `/settings`/about later (not a blocker here).

### Historical limitation (explicit, for m1.7)

Free/basic tiers provide **current** quotes, not a deep historical series. m1.5
does **not** backfill prices for past dates. Therefore:

- Historical valuation uses `investment_ops.price_usd` (the price actually
  recorded for the buy/sell) or a **manual** snapshot for that date.
- Assets/ops with neither are `unpriced` and excluded from values (flagged, never
  priced at 0), matching `04-investments.md`.
- m1.7 imports must import the sheet’s recorded price; it must not call providers
  per historical operation. Missing prices surface in preview for manual entry.
- Per-operation day-rate backfill via a paid provider is **m2.7** (paid tier);
  this plan deliberately leaves the table/port ready for it.

## Data model

One migration only: **`apps/backend/migrations/0006_prices.sql`** (0003 catalogs,
0004 transactions, 0005 investments). `price_snapshots` already exists in
`0001_init` with the ERD columns and `UNIQUE(date, asset_id, provider)`; `0006`
brings it to the final contract **without a destructive drop/recreate**. If the
migration history is ever squashed, the canonical shape is the `CREATE TABLE`
shown after the delta.

```sql
-- 0006_prices.sql
-- price_snapshots already exists from 0001_init. This is the module's single
-- migration: finalize constraints and latest-price indexes. No production data.
alter table price_snapshots
  add constraint price_snapshots_price_usd_positive_check
    check (price_usd > 0),
  add constraint price_snapshots_price_mxn_positive_check
    check (price_mxn is null or price_mxn > 0),
  add constraint price_snapshots_provider_check
    check (provider in ('manual', 'cmc', 'coingecko')),
  add index price_snapshots_asset_date_idx (asset_id, date),
  add index price_snapshots_provider_date_idx (provider, date);
```

Canonical table contract (already true except the deltas above):

```sql
create table price_snapshots (
  id         binary(16) primary key,
  date       date not null,
  asset_id   binary(16) not null,
  price_usd  decimal(24, 8) not null,
  price_mxn  decimal(24, 8),
  provider   varchar(50) not null,
  created_at timestamp not null default current_timestamp,
  constraint price_snapshots_uq unique (date, asset_id, provider),
  constraint price_snapshots_price_usd_positive_check check (price_usd > 0),
  constraint price_snapshots_price_mxn_positive_check
    check (price_mxn is null or price_mxn > 0),
  constraint price_snapshots_provider_check
    check (provider in ('manual', 'cmc', 'coingecko')),
  constraint price_snapshots_asset_fk
    foreign key (asset_id) references assets (id) on delete restrict,
  index price_snapshots_asset_date_idx (asset_id, date),
  index price_snapshots_provider_date_idx (provider, date)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
```

Notes:

- **Global table:** no `owner_id`; prices are shared reference data. Manual
  writes are `super_admin`-only (see Security).
- `provider` is constrained to the known set; adding a provider is a migration
  (consistent with “DB is the source of truth for enums”).
- The unique key is the upsert target; the `(asset_id, date)` index supports the
  latest-price lookup, and `(provider, date)` supports per-provider audit/cleanup.
- `0006` must apply cleanly after `0005` on an empty database; no backfill.

## API

Base `/api/v1`; JSON snake_case; dates `YYYY-MM-DD`; timestamps RFC 3339 UTC;
money/rate values are decimal **strings**. Reads require any authenticated user;
writes and refresh are `super_admin` (global data, shared quota, no owner scope).

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/prices/refresh` | `super_admin` | manual trigger; body `{ "asset_ids"?: [uuid], "force"?: bool }`; `200` summary; `503` on total failure |
| PUT | `/api/v1/prices/snapshots` | `super_admin` | idempotent **manual** upsert on `(date, asset_id, 'manual')`; `200` |
| POST | `/api/v1/prices/snapshots` | `super_admin` | create-only manual row; `201`; `409` if `(date, asset_id, 'manual')` exists |
| GET | `/api/v1/prices/latest` | auth | `asset_id?`, `as_of?` (default today), `currency?` (`USD`); omit `asset_id` for all catalog assets |
| GET | `/api/v1/prices/fx` | auth | `as_of?`; returns USD/MXN (manual precedence) |

Request/response shapes:

```json
// PUT/POST /prices/snapshots
{ "date": "2026-12-04", "asset_id": "…", "price_usd": "60000.00", "price_mxn": "1050000.00" }

// POST /prices/refresh
{ "asset_ids": ["…"], "force": false }

// 200 refresh summary
{ "refreshed_at": "2026-12-04T18:00:00Z", "updated": 10, "skipped": 0,
  "failures": [ { "asset_id": "…", "symbol": "XAUT", "reason": "provider_unavailable" } ],
  "provider_attempts": [ { "provider": "cmc", "status": "ok" },
                         { "provider": "coingecko", "status": "not_needed" } ] }

// GET /prices/latest
{ "as_of": "2026-12-04", "stale": false, "refresh_interval_hours": 24,
  "items": [ { "asset_id": "…", "symbol": "BTC", "date": "2026-12-04",
               "price_usd": "60000.00", "price_mxn": "1050000.00",
               "provider": "cmc", "is_manual": false,
               "created_at": "2026-12-04T18:00:00Z" } ] }

// GET /prices/fx
{ "date": "2026-12-04", "usd_mxn": "17.50000000",
  "provider": "cmc", "is_manual": false, "stale": false }
```

Stable problem codes (RFC 9457 via `AppError`):

| Code | Status | When |
| --- | --- | --- |
| `price_provider_unavailable` | 503 | no provider configured/reachable for the request |
| `price_refresh_failed` | 503 | total refresh failure; last good snapshot retained |
| `invalid_manual_price` | 422 | price ≤ 0, bad scale, future date, USD row without `price_usd = 1`/rate |
| `asset_not_found` | 422 | unknown `asset_id` (FK/catalog check) |
| `price_snapshot_exists` | 409 | create-only `POST` for an existing `(date, asset_id, 'manual')`; use `PUT` to replace |
| `validation_error` | 422 | malformed query/body, unknown fields, bad `as_of` |
| `forbidden` | 403 | non-`super_admin` on refresh/manual write |
| `unauthorized` / `token_*` | 401 | missing/invalid access token |
| `internal_error` | 500 | opaque; cause logged with `trace_id` |

`AppError::ServiceUnavailable { code, message }` → `503` is a **Merge-agent
addition** to `shared/error.rs` (the current enum has no 5xx-by-upstream case).
`price_refresh_failed` and `price_provider_unavailable` both use it; the stable
`code` distinguishes them.

Manual refresh auth decision: **`super_admin` global refresh**, not authenticated
per-user. Justification: prices are global (no `owner_id`), the provider quota is
shared, and a per-user trigger would let any account burn the budget or cause
inconsistent valuations. Users benefit through cached reads; a user-facing
“refresh now” is not shipped. Manual override is also `super_admin` for the same
reason (it mutates global valuation inputs).

## Security

- **Secrets env-only:** `CMC_API_KEY` (required for automated refresh; absent →
  job logs a warning and no-ops, manual override still works),
  `COINGECKO_API_KEY` optional, `COINGECKO_BASE_URL` optional,
  `PRICE_REFRESH_HOURS` (default 24; 0 disables), `PRICE_PROVIDER_ORDER` (default
  `cmc,coingecko`). The `Config` type redacts secrets in `Debug`; keys are never
  serialized, never logged, and never placed in URLs or problem details. Provider
  request/response logging is disabled/redacted at `info`.
- **AuthZ:** reads require `AuthUser` (any active role). Refresh/manual writes
  call `require_role(SuperAdmin)` (server-side; hiding buttons is not security).
- **Validation:** `deny_unknown_fields`; positive `Decimal` parsing (no floats);
  future-date rejection; asset must exist; provider is server-owned. DB `CHECK`s
  are the final guard.
- **Audit (§8.4):** emit structured events `price.refresh` and
  `price.manual_override` with actor id, action, target asset/date, result,
  provider summary and `trace_id`. Never log the API key, raw provider payloads
  or authorization headers. (No persistent `audit_log` table exists; consistent
  with m1.2/m1.3 structured logging.)
- **Rate-limit awareness:** global mutation limiter applies to refresh/manual
  writes; the job is single-flight; provider 429 triggers backoff/failover (see
  budget). No aggressive retries.
- **No mass assignment:** `id`, `provider`, `created_at` are server-owned and not
  accepted from clients.
- **Third-party data:** only asset symbols and the date leave the app (Topic 11
  privacy); no user financial rows or identifiers are sent to providers.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/prices/{unit,integration,e2e}`, wired from
`tests/features.rs` with `#[path]`. Unit tests use a **fake `PriceProvider`** and
a fixed `Clock`; no network. Integration tests use `#[sqlx::test]` and a fake
provider injected into the service/router. Provider adapters are covered by
contract tests with a mock HTTP server (`wiremock`/`httpmock`), never live calls
in CI; an optional `#[ignore]` live smoke test may exist behind env but is not
part of the pipeline.

### Unit (domain/application)

- given `price_usd = 0` or negative, when creating/overriding, then
  `invalid_manual_price`.
- given `price_mxn = 0` or negative with a price, then `invalid_manual_price`.
- given the same `(date, asset)` with a `manual` row and a `cmc` row, when
  `get_latest`, then the manual row wins.
- given API rows on day 1 and manual on day 1, and an API row on day 2, when
  `get_latest(as_of=day 2)`, then the day-2 API row wins (manual is same-day).
- given no snapshot on `as_of`, when reading, then the latest row **on/before**
  `as_of` is returned (or `None`).
- given primary provider fails, when refreshing, then the fallback is attempted
  and its rows are written with `provider = 'coingecko'`; attempts are recorded.
- given both providers fail, when refreshing, then no rows are deleted, the
  report lists failures, the last good snapshot remains, and no `panic`/`unwrap`.
- given `force = false` and today’s snapshot exists, when refreshing, then the
  asset is skipped (no provider call for it).
- given `USD` asset override with `price_usd != 1` or missing `price_mxn`, then
  `invalid_manual_price`.
- given a valid USD/MXN rate, when reading the `MXN` asset, then
  `latest_price_usd` = `1 / rate`.
- given `convert(100 USD → MXN)` at `17.5`, then `1750.00 MXN` (2 dp,
  midpoint away from zero); no `f64`.
- given a snapshot older than `PRICE_REFRESH_HOURS`, when read, then `stale =
  true`.
- given an unknown symbol in the catalog, when refreshing, then it is skipped and
  reported (`unsupported_symbol`), not fatal.

### Integration (`#[sqlx::test]`)

- given `0006` applied, when inserting the same `(date, asset, provider)` twice,
  then the unique key holds and the upsert is idempotent; two providers coexist
  for the same date/asset.
- given manual + API rows, when `GET /prices/latest`, then the manual row is
  returned for the same day.
- given `GET /prices/latest` with no `asset_id`, then all catalog assets with a
  snapshot are returned (bounded), including the derived `MXN` price.
- given a `super_admin`, when `POST /prices/refresh` with a fake provider, then
  rows are written and the summary counts match.
- given a `user`, when calling refresh or manual write, then `403 forbidden`;
  reads return `200`.
- given `POST /prices/snapshots` then `PUT` for the same `(date, asset)`, then
  `POST` conflicts (`409`) and `PUT` replaces the manual row without deleting the
  API row.
- given an invalid manual price or unknown asset, then `422`.
- given a provider total failure, when refreshing, then existing rows remain and
  the API returns `503 price_refresh_failed`.
- given `PRICE_PROVIDER_ORDER=coingecko,cmc` in a test harness, then the fake
  fallback order is honored.
- given no `CMC_API_KEY`, then the scheduled path logs/no-ops and manual override
  still works (no panic).

### E2E (Playwright)

Deferred to Wave 4 with the frontend slice (same policy as 01/04). The read
contract above is fixed so e2e can be added without API churn.

## Tasks

- [ ] Write failing BDD tests (unit + integration) with a fake `PriceProvider`.
- [ ] `0006_prices.sql` (positive-price checks, provider check, latest indexes);
      regenerate/commit `.sqlx/`.
- [ ] Domain: `PriceSnapshot`, `ProviderId`, `PriceQuote`/`FxQuote`, invariants,
      `PriceError`.
- [ ] Application: `PriceProvider` port, `refresh_prices`, `upsert_manual_price`,
      `get_latest`, `get_fx`, `convert`, failover/skip/single-flight, rounding.
- [ ] Shared `PriceReader` port + `shared/adapters/prices.rs` (manual precedence,
      `MXN` derivation, `None` on error).
- [ ] Adapters: CMC + CoinGecko HTTP clients (redacted keys, timeouts, bounded
      retry), persistence repository, HTTP DTOs/handlers/router/error mapping.
- [ ] Config additions (secrets redacted) + scheduler wiring in `shared/jobs.rs`.
- [ ] Audit events for refresh/manual writes.
- [ ] Contract tests with mocked HTTP (no live calls); unit/integration green.
- [ ] Frontend: typed read adapter + MSW mocks **and** the super_admin override
      UI (manual-price dialog + refresh button on the admin assets surface).
- [ ] Merge-agent additions (below); docs note for `.env.example` (do not edit it
      here); roadmap status update after review.

## Acceptance criteria

- UC-44: MXN is the base; USD/assets are valued with the day’s USD/MXN rate when
  a snapshot exists, falling back to the recorded operation price (and `unpriced`
  when neither exists), never silently zero.
- A scheduled job refreshes current quotes daily (`PRICE_REFRESH_HOURS`, default
  24; 0 disables) using CMC primary + CoinGecko fallback; provider order is
  configurable; total failure keeps the last good snapshot, logs a warning and
  never panics/unwraps.
- Manual rows (`provider='manual'`) win over API rows for the same
  `(date, asset)`; manual override works when quotas are exhausted/offline.
- Exactly one migration, `0006_prices.sql`, finalizes `price_snapshots` (global,
  no `owner_id`, `UNIQUE(date, asset_id, provider)`, positive-price/provider
  checks, latest-lookup indexes) and applies cleanly after `0005`.
- The shared `PriceReader` port is the only way m1.4/m1.6 read prices; no feature
  imports `features/prices` internals; `MXN` derives `1/rate`; DB errors degrade
  to `None`.
- API matches the table above with stable codes; writes/refresh are
  `super_admin`; reads are authenticated.
- Secrets are env-only, never logged/serialized, and never appear in URLs or
  errors; audit events exist for refresh/manual writes.
- Rate-limit/caching budget is documented and enforced (skip-if-today,
  single-flight, fallback-on-failure, manual cap); contract tests use mocked HTTP
  and CI makes **no live provider calls**.
- Historical limitation is documented and respected by m1.7 (recorded price or
  manual row; no per-operation backfill until m2.7).
- No `f64`/`f32`; money/rates are decimal strings at the edge; rounding only in
  application/indicator layers; `cargo fmt --check`, `clippy -D warnings`,
  `cargo test --workspace` green; `.sqlx/` committed and offline check passes.
- Frontend compiles with the typed price read adapter + MSW mocks; no new
  top-level route is introduced.

## Merge-agent additions

- `apps/backend/src/features/mod.rs`: `pub mod prices;`.
- `apps/backend/src/shared/application/ports/price_reader.rs` (+
  `application/ports/mod.rs`, `application/mod.rs`): shared `PriceReader` /
  `PriceQuote` / `FxQuote` types consumed by m1.4. This is the declared
  cross-feature contract; it replaces the temporary read-only adapter wiring
  described in `04-investments.md`.
- `apps/backend/src/shared/adapters/prices.rs` (+ `adapters/mod.rs`): concrete
  `PriceReader` over `price_snapshots` (manual precedence, `MXN` derivation).
- `apps/backend/src/shared/config.rs`: `cmc_api_key` (redacted `Debug`),
  `coingecko_api_key`, `coingecko_base_url`, `price_refresh_hours`,
  `price_provider_order`; never log/serialize secrets.
- `apps/backend/src/shared/error.rs`: add
  `ServiceUnavailable { code: &'static str, message: String }` → `503`
  (`application/problem+json`).
- `apps/backend/src/shared/state.rs`: `pub prices: Arc<PricesService>` (and any
  refresh single-flight handle).
- `apps/backend/src/main.rs`: build `reqwest::Client`, provider adapters,
  `PricesService`, `PriceReader`; inject into `AppState`.
- `apps/backend/src/shared/router.rs`: merge
  `features::prices::adapters::http::router()` under `/api/v1`.
- `apps/backend/src/shared/jobs.rs`: replace the placeholder tick with the price
  refresh job honoring `PRICE_REFRESH_HOURS`; keep room for future sync jobs.
- `apps/backend/Cargo.toml` + workspace `Cargo.toml`: add `reqwest` (runtime,
  rustls, json); add `wiremock`/`httpmock` as a **dev-dependency** for contract
  tests. No other runtime dep expected.
- `.sqlx/`: regenerate and commit (`cargo sqlx prepare --workspace`).
- `.env.example` (docs/merge task only — **not edited by this plan**): document
  `CMC_API_KEY`, `COINGECKO_API_KEY`, `COINGECKO_BASE_URL`,
  `PRICE_REFRESH_HOURS`, `PRICE_PROVIDER_ORDER` shapes; no real keys.
- Frontend shared surface: `src/lib/api/client.ts` (shared typed fetch/ApiError
  if not already extracted by m1.3/m1.4), `msw`/Vitest dev deps + test script,
  and `src/features/prices/**`. The merge agent injects the override dialog +
  refresh button into `(app)/admin/catalogs/[kind]/page.tsx`; no new route.

## Frontend slice

There is **no `/prices` page** in `navigation-map.md`; prices feed `/investments`
and `/` (and later `/insights`). The m1.5 frontend slice is read-oriented:

- `apps/frontend/src/features/prices/`
  - `domain/price.ts` — zod schemas/parsers for decimal strings, `stale`,
    `is_manual`; formatting (es-MX) in the UI layer.
  - `api/types.ts` — DTOs mirroring the API table.
  - `api/client.ts` — typed `getLatestPrices`, `getFxRate`; uses the shared
    authenticated `request` helper. (Refresh/manual-write functions exist but
    are only invoked from the admin surface.)
  - `api/msw.ts` — MSW handlers for latest (single + all), fx, refresh summary,
    manual upsert, `403`, `503`, and stale data; used by Vitest and Wave-4 mocks.
  - `api/errors.ts` — problem code → Spanish copy.
- Consumers: `features/investments/api` reads latest prices/fx for the portfolio
  stale badge and unpriced warnings; the dashboard reuses the same adapter. No
  business rules are duplicated client-side.
- **Manual-override UI placement (locked, in scope):** a `super_admin`-only
  “Precios manuales” dialog opened from a row action in the existing
  `/admin/catalogs/assets` page (`CatalogTable` → “Precio manual”), plus a
  `RefreshPricesButton` (calls `POST /prices/refresh`). It reuses `AdminTemplate`,
  `Dialog`/`Drawer`, `Field`, `AmountInput`, `Button`, `Toast`. This adds no
  top-level route and keeps the global write next to the global assets catalog.
  `/admin/catalogs/[kind]` is m1.2’s route, so the dialog is mounted there by the
  merge agent (m1.5 owns the component and its tests).
- `/investments` shows stale/manual/unpriced state (already in m1.4’s plan); it
  does **not** expose refresh/manual controls to regular users.
- Tests: Vitest unit (schemas/format/errors) + integration (client against MSW).
  Playwright e2e deferred to Wave 4.

## Decisions (locked before execution)

1. **Automated, not manual-only:** CMC primary + CoinGecko fallback, daily job +
   manual refresh endpoint, with manual override retained.
2. **Coverage:** crypto (coins + stablecoins) and commodity/metal from CMC;
   USD/MXN from CMC (no Banxico); CoinGecko fallback for crypto/rates where
   supported.
3. **Free-tier scope:** current quotes only; no deep historical backfill (paid
   backfill = m2.7). Historical valuation uses recorded operation price or manual
   snapshots.
4. **Global table, global writes:** `price_snapshots` has no `owner_id`; refresh
   and manual override are `super_admin`.
5. **Cross-feature contract:** `PriceReader` in `shared/`, concrete adapter in
   `shared/adapters/prices.rs`; features never import `features/prices` adapters.
6. **FX representation:** canonical USD/MXN row is the `USD` asset snapshot
   (`price_usd=1`, `price_mxn=rate`); `MXN` derives `1/rate`. Resolves
   `04-investments.md` open question 5.
7. **Manual precedence:** `provider='manual'` wins API rows for the same
   `(date, asset)`; not a permanent pin over newer dates.
8. **Frontend (locked):** no new top-level route; read adapter + mocks **and** the
   super_admin override UI on the admin assets surface (`/admin/catalogs/assets`)
   ship in m1.5.

## Open questions

1. ~~Manual-override UI placement~~ **Resolved (locked):** the
   `/admin/catalogs/assets` row action (“Precio manual”) + `RefreshPricesButton`
   is in scope for m1.5.
2. **Refresh auth:** confirm `super_admin`-only refresh (chosen) vs a throttled
   authenticated “refresh now” on `/investments`. (Default: `super_admin`.)
3. **CoinGecko symbol mapping:** static adapter map (proposed) vs adding a
   provider-id column to `assets` (migration). (Default: static map now.)
4. **CoinGecko USD/MXN support:** if the fallback cannot supply fiat rates under
   its terms, confirm USD/MXN is CMC-only + manual override (no second source).
5. **Provider CHECK vs free-form:** `0006` constrains `provider` to
   `manual|cmc|coingecko`; confirm a new provider always warrants a migration.
6. **Stale semantics:** confirm `stale` = old date **or** older than
   `PRICE_REFRESH_HOURS` (proposed). m1.4’s `stale_prices` threshold should match.
7. **Plan/credit facts:** verify exact CMC/CoinGecko tier limits and attribution
   requirements in the Topic 4/11 research sign-off; the budget above is an
   assumption, not a contract.
8. **Boot refresh:** run once on startup when today is missing (proposed) vs wait
   for the first interval tick (avoids a provider call on every restart).
9. **m2.7 cutover:** paid backfill window/cutoff and whether it re-prices
   historical imports or only fills `unpriced` rows.
