# 09. Mercado Pago Integration — Plan

Status: **planned** (2026-12-05)
Roadmap ref: `m2.1` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/develop/project/research/01-mercado-pago.md` (OAuth
options and 180-day/rotating tokens, `settlement_report` = "Todas las
transacciones" ≤60-day windows, task poll + CSV download, report columns,
personal-account caveats, GMT-4 vs Mexico City timezone),
`research/05-sync-engine.md` (§2 orchestration, §3 idempotency, §5 pending flow,
§7 API/UX states, §9 budgets), `research/00-overview-and-recommendations.md`
(delivery order, spike policy), `docs/develop/project/plans/08-sync-foundation.md`
(frozen contracts: `SyncSource` port, `NormalizedItem`, cursor JSON, `external_id`
table, secret envelope, reserved `/sync/mercadopago/**` namespace, problem codes,
audit events, merge-agent policy), `plans/03-transactions.md` (target-row
semantics, transfer invariants), `plans/07-imports.md` (CSV alias mapping the
fallback reuses), `docs/development-standard.md` (§§1–8).

> **Roadmap note (owner action):** `roadmap.md` still names this module
> `08-integration-mercadopago.md`; the plan set renumbers it to **09** (wave
> order 08 → {09, 10, 11} → 12, per 08's roadmap note). Update the roadmap
> wording when this plan set is accepted; this plan does not edit the roadmap.

## Goal

Deliver the **Mercado Pago adapter** on the 08 sync foundation: a **read-only
OAuth sync** of the owner's personal Mercado Pago (Mexico) account movements into
**`status='pending'` rows** through 08's engine — `source='mercadopago'`,
namespaced `external_id`s, `sync_source_id` set, hints resolved by the engine.
The ledger is **report-first**: the *Todas las transacciones* report
(`/v1/account/settlement_report`), generated in ≤60-day windows, polled and
downloaded as CSV. `payments/search` is enrichment only (deferred, open q3); a
**CSV fallback** (the same report from the panel, imported via m1.7) ships
regardless. Spendly never moves money and never calls a state-changing
endpoint; the token can write, so the client is read-only by construction.
After 08, adding Mercado Pago is one adapter + one connect flow — zero schema
or engine changes.

## Scope

- Use case: **UC-10** (MP movements into the unified ledger; UC-13 infra is
  08's). In scope:
  - `features/mercadopago/**`: OAuth client (code exchange + refresh), report
    pipeline, `SyncSource` impl for `Provider::MercadoPago` (`AuthKind::OAuth`),
    CSV→`NormalizedItem` mapper, cursor policy, external-id derivation.
  - **OAuth connect flow** under the reserved namespace: `POST
    /api/v1/sync/mercadopago/authorize` + `GET …/callback`, with a **signed,
    short-TTL (`≤10 min`) `state` CSRF token** (HMAC, single-use nonce,
    owner-bound); the callback exchanges the code and connects via 08's
    `connect` use case, redirecting to `/connections?connected=mercadopago`;
    the generic connect body and the re-auth rotate path are under API.
  - **Report adapter**: cursor JSON `{window dates, report task id, page}`;
    backfill in **≤60-day windows with 7-day overlap** (24-month horizon),
    incremental daily + a 30-day re-scan of 90 days; task create → poll
    (5→30 s) → download → parse, crash-safe via the cursor.
  - **CSV fallback**: the panel export of the same report imports through
    **m1.7**; this plan reuses m1.7's alias approach and adds the documented MP
    report headers to the deterministic catalog (merge agent, additive); the
    API-side mapper produces the **same `NormalizedItem`s** as the sync path.
  - **`validate`** = token probe `GET /users/me` returning
    `provider_account_ref` = the MP `user_id`; token storage via
    `SourceConfig::OAuth` (frozen envelope) incl. refresh handling (open q4).
  - Frontend connect slice: `features/connections/mercadopago/**` only.
- Task 1 (**folded spike**, explicit): personal-account proof **before** the
  adapter freezes (00 spike policy). Fallback: CSV import ships regardless.
- Out of scope / deferred: **webhooks** (polling only in V2); **Released money
  report as ledger** (never — seller settlement view, double-counts, different
  schema; reconciliation m2.6 may use it, not this plan); **card statements /
  "Informe de rendimientos"** beyond CSV/manual (no public API, research §2);
  **`payments/search` enrichment** (deferred, open q3); **moving money** (never
  — 00 §Decisions 1; no payment/refund/payout endpoints in the client);
  matching, pending inbox UI, dashboards delta, transfer reclassification
  (12/m2.5); balance snapshots from an API (none documented); e2e
  (Playwright) — deferred to 12.

## Dependencies

- **Requires (hard gate):** 08 landed — `SyncSource`/`NormalizedItem`/
  `FetchBatch`/`SyncSourceError` ports, `SecretCipher` (env KEK envelope),
  runner/scheduler/ingest, generic `/sync/sources` API, frozen problem codes
  and audit list. 09/10/11 compile against the frozen contracts without
  editing them; needed changes are filed as open questions against 08.
- **Requires:** m1.2 catalogs — the `Mercado Pago` custodian is **seeded** (02);
  a generic **`Externo`** custodian is not: the first withdrawal surfaces as an
  item error (`custodian_missing`, run `partial`) and the super_admin adds it —
  08's catalog-fix loop (no auto-creation, 08 open q5). Workspace crates
  suffice (`reqwest` rustls, `csv`, `sha2`, `hex`, `chrono`, `rust_decimal`,
  `wiremock`, …); `hmac = "0.12"` is new for the OAuth `state` signature (the
  same crate 10 names; merge agent dedups).
- **Consumes:** 07's import feature for the CSV fallback (no code change beyond
  the additive alias entry) and its alias-mapping conventions. **Enables:** 12
  (pending inbox shows MP rows; MP↔Bitso/bank transfer matching via
  `PAY_BANK_TRANSFER_ID`/`AVK_ID`/`EXTERNAL_REFERENCE` references), m2.6
  reconciliation (MP cash balances are manual until then).

## Execution model (sub-agent oriented)

- **Wave B executor** (parallel with 10/11). Owns exactly
  `apps/backend/src/features/mercadopago/**`,
  `apps/backend/tests/features/mercadopago/**`, and
  `apps/frontend/src/features/connections/mercadopago/**`; must not edit
  `shared/**`, `main.rs`, `Cargo.toml`, migrations, 08's contracts, or any
  other feature — shared-surface work goes through *Merge-agent additions*.
  The 08 contracts are **frozen**: needed changes are filed as open questions
  against 08 (the 08 owner amends 08 first). **Task 1 and the prerequisites
  are owner-executed** (real personal MP account + developer panel); the
  executor consumes their outputs.

## Task 1 — Folded spike: personal-account coverage (explicit)

The 00 spike policy requires the personal-account test before implementation;
folded here as Task 1 so coverage is a recorded result. **Owner-executed** on
the owner's real personal (PF) account:

- **(a) Developer app + production credentials.** Create the application,
  activate **production** credentials for a pure personal account, register
  the redirect URI, and record whether any commerce/seller step is demanded
  (research §9 risk 1). The panel token is a spike aid only.
- **(b) Report mechanics.** With the OAuth token: `POST
  /v1/account/settlement_report` for a 60-day window → poll through
  `pending → in_progress → done` → download the CSV. Record latency, statuses
  seen, list-before-create need, and file retention/expiry.
- **(c) Coverage inventory.** From the real CSV: which `TRANSACTION_TYPE`
  values appear; whether **card purchases**, **SPEI/bank transfers**,
  **yields** and **bill payments/top-ups** are visible; header row and names;
  timestamp format and offset; delimiter and BOM; whether `SOURCE_ID` repeats
  across a payment and its refund; the empty-CSV case.
- **Exit criteria:** real 60-day CSV + inventory appended to this plan as the
  *Spike results* addendum (template at the end); normalization table and alias
  list frozen against the observed headers; the GMT/timezone question answered
  with the actual offset seen; if the API path cannot serve the personal
  account, the adapter waits and the **fallback holds: CSV import via m1.7
  ships regardless** (basic MP coverage never depends on this plan).

## Prerequisite (owner/infra — flagged, blocks connect in prod)

- MP developer app with **production** credentials; the **exact redirect URI**
  (`https://<host>/api/v1/sync/mercadopago/callback`) registered in the panel
  (MP rejects unregistered redirect URIs). **Report column configuration**:
  only the columns the mapper needs (smaller files, less PII; card columns
  off). Record the display timezone chosen (default GMT-4; research §4 flags
  the GMT-4 vs MXN conflict — the spike verifies the CSV).
- Env-only credentials documented in `.env.example` by the merge agent:
  `MP_CLIENT_ID`, `MP_CLIENT_SECRET` (redacted `Debug`), `MP_REDIRECT_URI`.
  Revoke path: the user revokes Spendly in the MP panel ("Aplicaciones
  conectadas"); Spendly side is `rotate`/`disconnect` (08) — UI copy states
  both (Security).

## Design

### Module layout

```text
apps/backend/src/features/mercadopago/
  mod.rs
  domain/            // external_id.rs · normalizer.rs · csv.rs · error.rs (pure)
  adapters/provider/ // dto.rs · client.rs (OAuth, ~1 req/s) · oauth_state.rs
                     // (signed TTL state) · cursor.rs (JSON ≤8 KiB) · source.rs
  adapters/http/     // dto.rs · handlers.rs (authorize + callback) · mod.rs (router)
```

The adapter is a pure outbound implementation of 08's frozen port — no DB
access, no owner id, no engine state; everything it persists travels through
the returned items and cursor. The HTTP connect slice is adapter-owned (08
reserved that namespace).

### Client (`adapters/provider/client.rs`)

- **Custom thin client; `mercadopago-sdk-rust` is rejected**: 0.1.1 (2022)
  targets Checkout Pro with `reqwest` 0.11, no reports/OAuth-refresh surface
  (research §8). The `oauth2` crate is not added — the token endpoint is one
  POST; a ~40-line manual client avoids a dependency. Base URLs are
  constructor parameters (API base, authorization URL — spike confirms the
  exact host —, redirect URI from env); tests point at wiremock. **Token
  endpoint** `POST /oauth/token`: `authorization_code` (code, redirect_uri,
  client credentials from env) and `refresh_token` (rotating — the response's
  new refresh token must replace the stored one; research §1). Tokens are
  zeroizing, never logged, never in URLs; `expires_at` is recorded when the
  response carries an expiry, else assumed **180 days** from issue (spike
  confirms).
- **Endpoints used (read-only posture):** `GET /users/me` (probe), `POST
  /v1/account/settlement_report` (report generation — metadata, no money
  movement), `GET …/task/{task_id}` (poll), `GET …/{file_name}` or the
  returned `download_url`. **No payments, refunds, preferences, payouts or
  user-write endpoints exist in the client** — the token may write, Spendly
  does not.
- **Rate budget (adapter-owned, per 05 §9):** ~**1 req/s/token** (small burst),
  report poll **5→30 s** (doubling, cap 30 s), `Retry-After` honored on 429
  (carried in `RateLimited` — open q7, same filing as 10). The engine's
  per-provider `Semaphore(1)` guarantees single-flight per account. **No
  adapter-internal retries**: 5xx/timeout → `ProviderUnavailable` and 08's
  runner owns page retries/backoff; escalation is 08's
  `consecutive_failures ≥ 3 → min(6 h, 1 m·2ⁿ)` scheduling backoff.
  **Download hygiene:** the CSV streams to a temp file (**25 MiB / 120 s
  caps**); sha256 of the bytes is recorded in the cursor (`file_hash`) so a
  re-download is idempotent; the temp file is deleted after parsing (the raw
  file is never persisted elsewhere).

### `validate` — token probe and account identity

`validate(creds)` calls `GET /users/me` and returns the frozen
`AccountIdentity { provider_account_ref }`: `200` → the MP **`user_id`**
(string, ≤191, non-secret) — the `{user_ref}` of every `external_id` below and
the fingerprint input (08 computes `sha256(provider_account_ref)`). `401` at
connect (bad exchange) → `CredentialsInvalid` → HTTP `sync_credentials_invalid`
(422, sanitized detail); `401` later (expired beyond refresh) → `Unauthorized`
→ `needs_reauth` (08 runner). The user_ref is **frozen for the source's
lifetime**: re-auth rotates tokens on the same row (same fingerprint); a
different MP account is a deliberate second source (multi-account supported).

### `fetch` — report pipeline per window

One `fetch` call advances **one step of the window pipeline**; the runner loops
until `next_cursor = None`. The adapter may return an **empty batch with a
non-null cursor** (08 blesses this) while a report generates; polling sleeps
happen inside the fetch call (5→30 s), so the loop is paced, not spinning.

- **Cursor JSON (adapter-owned; stored verbatim by 08, ≤8 KiB):**

```json
{
  "v": 1,
  "phase": "backfill | incremental",
  "window_start": "2026-10-01T00:00:00Z", "window_end": "2026-11-30T00:00:00Z",  // UTC; API dates are UTC
  "task_id": "task_abc123 | null",  "task_status": "pending | in_progress | done | failed",
  "file_name": "report-….csv",  "file_hash": "…",  "page": 1000,   // CSV row index processed
  "watermark_utc": "2026-12-05T03:14:00Z",  "last_rescan_utc": "2026-12-05T03:14:00Z",
  "anomalies": { "unknown_type": 2 }        // rows skipped, never silently
}
```

- **Backfill (`cursor = None`, initial pass):** newest-first **60-day windows**
  with a **7-day overlap** (each window starts 53 days before the previous
  start; overlap catches late settlements — idempotent anyway via the unique
  key). Horizon **24 months** (~14 windows; research §5; fixed in V2 — deeper
  history via the CSV fallback). **Incremental:** window =
  `[watermark_utc − 7 days, now]`; every **30 days** (`last_rescan_utc`) the
  window widens to **90 days** (safety re-scan for late refunds/chargebacks).
  `next_cursor = None` ends the run.
- **Per fetch call:** if no task is in flight → list existing report tasks and
  **reuse** one matching the exact window (never blind-POST), else `POST` a
  new task; poll in-call (5→30 s, ~8 min budget per call); when `done` →
  download, hash, parse from `cursor.page`, emit ≤**1,000 items** per call
  (bounded batches; `page` persists per batch, crash-safe resume); when the
  window's rows are exhausted → next window (backfill) or finish (incremental).
- **Stuck/failed states:** task `failed` → `ProviderUnavailable` (engine page
  retries/backoff; `task_id` not persisted — a fresh task next attempt);
  download `404` (expired file) → recreate the task for the same window;
  **empty CSV is normal** (zero items, window advances). The 15-min run
  deadline (08) may cut a long generation: the cursor already holds `task_id`,
  so the next run **resumes polling the same task**; the resulting
  `run_timeout` failures are bounded by 08's short initial backoff (1 m·2ⁿ).
  **No balance items** (no reliable public balance API, research §2); MP cash
  net-worth comes from synced movements + manual snapshots until m2.6.
  **Refresh:** `expires_at ≤ now + 7 days` → refresh before the first call; a
  `401` mid-run → one refresh → retry once → still `401` → `Unauthorized`.
  Rotated tokens need a persistence channel (open q4, filed against 08); until
  ratified they live for the run only and a failed refresh degrades to
  `needs_reauth`.

### Normalization rules (report row → `NormalizedItem`)

Driven by the documented columns (research §4; 08's frozen namespace supersedes
research §4's older `external_id` scheme). Signed cash impact is
`SETTLEMENT_NET_AMOUNT`; `TRANSACTION_AMOUNT` (gross) and `FEE_AMOUNT`/
`MKP_FEE_AMOUNT` are note-only (fees are inside the net — never a second
expense row). `CARD_INITIAL_NUMBER`/`LAST_FOUR_DIGITS` are **dropped at parse
time, never stored**.

| Report row | Emitted item |
| --- | --- |
| `PAYMENT`, positive / negative net | `Transaction income` / `expense` — holding hint `Mercado Pago`; note = DESCRIPTION (+ ref) |
| `WITHDRAWAL` / `PAYOUT` (net negative) | `Transaction transfer` — `custodian_from_hint = "Mercado Pago"`, `custodian_to_hint = "Externo"` (deterministic out-of-MP movement; research §6 tier 1; never spending) |
| `WITHDRAWAL_CANCEL` (net positive) | `Transaction transfer` — from `Externo`, to `Mercado Pago` (funds return; the reversal of the row above) |
| `REFUND` / `CASHBACK`, positive / negative net | `Transaction income` / `expense` — `external_reference` = original `SOURCE_ID` (link for 12's matching) |
| `CHARGEBACK` / `DISPUTE` | negative → `expense`; positive reversal → `income` |
| inbound `bank_transfer` (SPEI) | `Transaction income` (pending) — **never an auto-transfer**; `external_reference` = `PAY_BANK_TRANSFER_ID`/`AVK_ID`/CLABE; salary vs own-transfer is resolved by 12's matcher (05 §4) |
| other `PAYMENT_METHOD_TYPE = bank_transfer` outbound | `Transaction expense` with the counterparty reference |
| unknown `TRANSACTION_TYPE` | **no item** — cursor `anomalies.unknown_type++`, sanitized trace warn (type label only, no values); spike collects the real set |
| zero/absent net (note-only row) | skipped, trace debug |
| non-MXN currency | **no item** — `anomalies.unsupported_currency++` (open q6; no historical FX exists to convert with, 07's price limitation) |

- **Sign/amount:** `amount = abs(SETTLEMENT_NET_AMOUNT)`; the sign only picks
  income/expense direction (research §4). Exact `Decimal` from the CSV string;
  >2 dp → emitted and rejected by the writer's validation → **item error**
  (raw row retained per 08's 30-day error-payload policy).
- **Hints:** `custodian_from_hint` = `"Mercado Pago"` for income/expense rows
  and transfer-from; `custodian_to_hint` only on transfers. Unresolved hints
  follow 08 (`custodian_missing` item error, run `partial`, catalog fix,
  re-sync succeeds). `category_hint = None` everywhere (suggestions are 12's).
  **`investment_ops`** are never emitted from MP (the report has no fund
  buys/sells); yields are cash income; an MP→Bitso movement is a transfer pair
  completed by 12.
- **Transfer honesty (explicit):** synced rows lock financial fields (03/05),
  so a wrong type cannot be edited later. The adapter emits `transfer` only
  where the report is deterministic (`WITHDRAWAL`/`PAYOUT`/`WITHDRAWAL_CANCEL`)
  and keeps ambiguous inbound SPEI as **pending income** carrying the
  counterparty reference — "never straight to income" is honored because
  pending rows are dashboard-excluded (05 §5) until approved, and 12's matcher
  can still convert a confirmed pair via the system-only
  `reclassify_as_transfer` (05 §4); cross-source pairing is matcher work.
  **Date/note:** `TRANSACTION_DATE` gives the row's calendar date (UTC−6,
  below); `SETTLEMENT_DATE` rides in the note (` · liquidación: {date}` when
  present and different). Note = DESCRIPTION + ` · ref: {EXTERNAL_REFERENCE}` +
  fee mention, trimmed, ≤1000 chars, empty → `None`; never logged.

### `external_id` derivation (frozen 08 table)

| Item | Stable identity | Pattern |
| --- | --- | --- |
| Report row with `SOURCE_ID` (normal case) | `SOURCE_ID` | `mp:{user_ref}:mov:{SOURCE_ID}` |
| Row whose `SOURCE_ID` **repeats** within a month (payment + its refund) | `SOURCE_ID` + type | `mp:{user_ref}:mov:{SOURCE_ID}:{transaction_type}` — filed against 08 (open q5); without it the collision silently drops the second movement as a "duplicate" |
| Row with **no `SOURCE_ID` at all** | content hash | `mp:{user_ref}:hash:{sha256_hex[0..32]}:{n}` |
| Payment (future enrichment) | payment `id` | `mp:{user_ref}:payment:{id}` |

Content-hash fallback (08 rule): sha256 over `TRANSACTION_DATE`,
`TRANSACTION_TYPE`, signed `SETTLEMENT_NET_AMOUNT`, `DESCRIPTION` — **plus the
calendar month** in the hash input, occurrence `:{n}` for same-month repeats;
collisions surface as the unique-key conflict, never silent loss, and the
`SOURCE_ID` pattern and the hash fallback are mutually exclusive per row.

### Timezone and currency

- **Windows are requested in UTC** (`begin_date`/`end_date` ISO with `Z`; the
  API's date selection is UTC — research §3/§4). **CSV timestamps** are parsed
  with their offset (default GMT-4 per the docs; the spike verifies the actual
  bytes) and converted to the user's local calendar with
  **`FixedOffset(−06:00)`** (America/Mexico_City, no DST since 2022 — no
  `chrono-tz` dep; 08 mandates UTC−6 fixed). The naive date becomes
  `NormalizedItem.date`; the UTC instant feeds only the watermark; an
  offsetless timestamp is read in the report's display timezone (GMT-4
  default) and converted.
- **Currency:** MX reports are MXN (`TRANSACTION_CURRENCY` must be `MXN`;
  `SETTLEMENT_CURRENCY` note-only); non-MXN rows → anomaly (open q6); `Money`
  crosses boundaries only as decimal strings, never floats (standard §5).

## Data model

**No migrations.** All Mercado Pago state lives in 08's
`0009_sync_foundation.sql`: the source row (`provider='mercadopago'`,
`cursor_json`, encrypted `OAuth { access_token, refresh_token, expires_at }`
config, `provider_account_ref` = user_id), `sync_runs`, `sync_items` (raw
payload only for errored items, 30-day expiry), and the `sync_source_id`
columns + pending rows on `transactions` (`balance_snapshots(source='api')`
is unused here). No new tables, columns, indexes or `.sqlx/` regeneration; the
`TransactionSource` enum already carries `mercadopago` (03).

## API

The frozen 08 set stands unchanged; this plan adds exactly the two
reserved-namespace routes (08: "09 uses `/sync/mercadopago/authorize|callback`")
and documents the adapter-defined credentials. All JSON DTOs use
`deny_unknown_fields`; identifiers English, copy Spanish.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/sync/mercadopago/authorize` | auth (owner) | body `{}` or `{ source_id }` (re-auth); creates the signed state; `200 { authorize_url, expires_at }`; rate-limited with mutations |
| GET | `/api/v1/sync/mercadopago/callback` | public (signed state) | OAuth browser leg; validates state (HMAC, ≤10 min, single-use nonce, owner-bound); exchanges the code; connect (or rotate when state carries `source_id`) via 08's use cases; **302 → `/connections?connected=mercadopago`**; failures → 302 `…&error={code}` (`oauth_state_invalid`, `oauth_denied`, `oauth_exchange_failed`, `sync_credentials_invalid`, `sync_validation_failed`, `secret_error` — redirect markers, not new problem codes) |

- **Generic connect body (documented alternative to the callback flow):**
  `POST /api/v1/sync/sources` with `{ "provider": "mercadopago",
  "label": "Mercado Pago", "credentials": { "oauth_code": "…" } }` — the
  adapter exchanges the code server-side (env client credentials) and probes
  `/users/me`; 08's `connect` use case encrypts `SourceConfig::OAuth`,
  computes the fingerprint, inserts the row with `interval_seconds = 86400`
  (provider default) and `next_sync_at = now` (first run = backfill), auditing
  `sync.source.connected`; duplicate fingerprint → `sync_validation_failed`
  (409 detail). **Re-auth:** `needs_reauth` sources recover through `POST
  …/authorize` with `{ source_id }` (ownership verified) → the callback lands
  on 08's `rotate` with the fresh code → tokens re-encrypted, `secret_version`
  bumped, `sync.source.rotated` audited; `validate` clears `needs_reauth` (08).
- **Error codes: frozen set only** — `sync_source_not_found` (404),
  `sync_credentials_invalid` (422, e.g. `invalid_grant` on exchange),
  `sync_validation_failed` (422/409), `sync_needs_reauth` (409),
  `sync_already_running` (409), `sync_provider_unavailable` (503),
  `sync_rate_limited` (429), `secret_error` (500), plus the shared
  `invalid_body`/`validation_error`/`forbidden`/`token_*` set — the adapter
  invents none. Runs/items/history/health are 08's endpoints verbatim.

## Security

- **Tokens at rest:** `access_token`/`refresh_token` live only inside 08's
  envelope (`SecretCipher`, per-source DEK, XChaCha20-Poly1305, AAD binds
  `owner|source|provider|version`); decrypted only in the runner/validate/
  rotate/connect paths; no `Debug`/`Serialize` on secret types; zeroized on
  drop; provider errors sanitized before crossing layers (08 rule). **OAuth
  CSRF `state`:** HMAC-SHA256-signed `{owner_id, nonce, source_id?,
  exp ≤ 10 min}`; the key is derived domain-separated from
  `SPENDLY_MASTER_KEY` (env-only — no new env var; `authorize` fails closed
  without it, like 08's fail-closed boot); the nonce is single-use in-process
  (single-instance topology, standard §11); signature and expiry are verified
  before any token exchange; the code is used once.
- **Redirect URI:** the exact registered URI is a panel-side prerequisite; the
  client sends the configured `MP_REDIRECT_URI`, never a request-derived
  value; MP rejects mismatches (`sync_credentials_invalid`). **No PII beyond
  MP ids:** only `user_id`, `SOURCE_ID`s and references are stored; card
  columns are dropped at parse time; `METADATA` is never ingested; payer
  identities are not stored; the raw CSV temp file is deleted after parsing;
  notes/amounts never logged (standard §8.4).
- **Read-only posture:** the token can write — the client contains no write
  endpoint besides report generation (metadata only). ToS notes (research §7,
  not legal advice): Spendly is data processor, the MP user is data
  controller; processing follows the user's instructions and Mexican
  data-protection law; privacy policy + retention and the documented revoke
  path precede third-party users; no scraping or resale.
- **Rate discipline + audit:** ~1 req/s/token, `Retry-After` honored, poll
  5→30 s, single-flight per account; no retry storms. Audit is 08's frozen
  list only (`sync.source.connected|validated|rotated|disconnected`,
  `sync.run.*`, `sync.item.*`) — the adapter adds none. Owner scoping on
  every read/write is 08's; `super_admin` has no cross-owner access; the
  callback's only authority is the signed state.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/mercadopago/{unit,integration}` wired from
`tests/features.rs`; wiremock for contract tests; `#[sqlx::test]` plus a **fake
provider HTTP server** for the full engine path; **no live MP calls in CI**
(the manual smoke test is Task 1).

### Contract (wiremock)

- given a code + client-credentials fixture, when the exchange runs, then the
  token request carries `grant_type=authorization_code`, the registered
  redirect URI and the env credentials; tokens populate `SourceConfig::OAuth`,
  never logged; given `invalid_grant`/an expired code, then
  `CredentialsInvalid` → `sync_credentials_invalid` (422); given a stored
  refresh token, then the request uses `grant_type=refresh_token` and the
  response's **rotated** refresh token replaces the old one (open q4 channel).
- given `POST settlement_report` → `202 {id, status: pending}`, when the
  pipeline runs, then list-before-create reuses a matching task, polling goes
  `pending → in_progress → done` at 5→30 s pacing, and `done` triggers one
  download; a task stuck `in_progress` past the in-call budget yields an
  **empty batch with the same cursor** (no advance) and the next call
  resumes polling the same task; a `failed` task or download `404` (expired
  file) → `ProviderUnavailable`, no `task_id` persisted (fresh task next
  attempt).
- given a `401` on a report call after a failed refresh, when fetching, then
  `Unauthorized` → source `needs_reauth`, `next_sync_at = NULL`, no retry
  storm; given a `429` with `Retry-After`, then `RateLimited` carries the
  hint and no immediate request follows; the bucket never exceeds ~1 req/s.
- given a malformed CSV (missing required columns, bad numbers, wrong
  delimiter), when parsing, then structural failures → `InvalidResponse`
  (page-level) and row-level failures behave per the normalization table;
  an empty CSV yields zero items and the window advances.

### Unit (CSV→NormalizedItem mapping, transfer detection, external ids, timezone — no I/O)

- given a `PAYMENT` row with positive net `1234.56 MXN`, when normalized, then
  one `Transaction income`, holding hint `Mercado Pago`,
  `external_id = mp:{user_ref}:mov:{SOURCE_ID}`, `date` = UTC−6 calendar
  date; negative net → `expense`.
- **deterministic transfer detection (research §6):** given a `WITHDRAWAL` row
  (net −500.00), then one `transfer` (`Mercado Pago` → `Externo`); given
  `WITHDRAWAL_CANCEL` (+500.00), then the reversed transfer (`Externo` →
  `Mercado Pago`); given an inbound `bank_transfer` SPEI row, then **income
  (pending)** — never a transfer — with `external_reference` =
  `PAY_BANK_TRANSFER_ID`/`AVK_ID` (tier 3); given a `REFUND` with the original
  `SOURCE_ID`, then income with that reference.
- given an unknown `TRANSACTION_TYPE`, then no item and
  `anomalies.unknown_type` increments; given a non-MXN row, then
  `unsupported_currency`; given a >2 dp amount, then the writer path rejects
  the emitted item (item error); given `CARD_INITIAL_NUMBER`/
  `LAST_FOUR_DIGITS` present, then nothing derived from them appears in any
  item field (dropped at parse).
- given `external_id` derivation, then the frozen pattern holds; a repeated
  `SOURCE_ID` (payment + refund) yields the type-suffixed id; a missing
  `SOURCE_ID` yields the month-scoped content hash with `:{n}`; the same input
  yields the same id (property).
- given a GMT-4 timestamp `2026-11-30T23:30:00-04:00`, when converted, then the
  UTC−6 date is `2026-11-30`; an offsetless timestamp is read in the display
  timezone; UTC watermarks are preserved separately from dates. Given the
  cursor JSON, serialization round-trips within 8 KiB and unknown fields are
  preserved verbatim by the engine.

### Integration (`#[sqlx::test]` + wiremock fake provider, full engine path)

- given the callback flow against the fake provider (state → code → exchange
  → `/users/me`), when it completes, then a source row exists with the
  encrypted OAuth config, `provider_account_ref` = user_id, fingerprint,
  `interval_seconds = 86400`, `next_sync_at = now`, and the browser was
  redirected to `/connections?connected=mercadopago`; a tampered/expired
  state → redirect `error=oauth_state_invalid` and **no source row**.
- given a manual run against wiremock fixtures, then pending rows exist with
  `source='mercadopago'`, frozen-pattern `external_id`s, `sync_source_id` set
  and `sync_items` links; re-running the same windows yields `items_duplicate`
  only and zero updated financial rows. Given a crash after a batch's cursor
  commit mid-window, then parsing resumes at `cursor.page`/task without gaps
  or duplicates; a run killed while a task generates is resumed by the next
  run's same `task_id`.
- given a `401` mid-run, then `needs_reauth` with the cursor preserved; the
  re-auth authorize flow rotates tokens on the same row (no duplicate
  fingerprint) and clears the state. Given an unresolved custodian hint, then
  item error `custodian_missing`, run `partial`; after the super_admin adds
  `Externo`, the re-sync succeeds (08's catalog-fix loop). Given a foreign
  owner, nothing leaks through any 08 endpoint (08's suite covers the generic
  set; here only MP-shaped fixtures run).

## Frontend slice

Only `apps/frontend/src/features/connections/mercadopago/**` (domain/api/ui);
pages and shells stay 12's. Reuses the shared `lib/api` client (no cross-feature
imports); MSW handlers for the 08 endpoints + authorize.

- `domain/`: types + Zod schemas for the authorize payload (`source_id?`),
  status model mirroring 05 §7's state table, redirect-param → copy map.
- `api/`: typed wrappers `startMercadoPagoAuthorize({ source_id? })` (POST,
  returns `authorize_url` for top-level navigation), `getSource`,
  `validateSource`, `rotateSource`, `triggerSync`, `disconnectSource` — plain
  calls to the frozen 08 endpoints; errors mapped from problem codes.
- `ui/`: `MercadoPagoConnectCard` — "Conectar con Mercado Pago" (button →
  authorize → `window.location.assign(authorize_url)`); instructions: approve
  the consent screen; revoke any time from the MP panel ("Aplicaciones
  conectadas") and here. Status surfaces per 05 §7: connected ("Conectado",
  último/próxima sync, "Sincronizar ahora"), syncing, partial ("Sincronización
  parcial"), needs_reauth ("Reconecta tu cuenta"), error rows with the
  sanitized code; **coverage note**: card purchases and yields may not appear
  via the API — export "Todas las transacciones"/card statement and import it
  (link to `/imports`); never by color alone (text + `aria-live`).
- Tests: Vitest unit (schemas/redirect-copy) + integration (api adapter against
  MSW, state transitions): connect button → `authorize` mock → navigation;
  connected, syncing, partial, `needs_reauth` ("Reconecta tu cuenta" →
  authorize with `source_id`), error states; redirect query params
  (`?connected=mercadopago`, `?error=…`) render the right toast/copy.
  **E2E deferred to 12.**

## Tasks

- [ ] BDD tests first: wiremock contract + normalizer/external-id/timezone unit
      + integration skeletons (red)
- [ ] Owner: Task 1 spike executed; *Spike results* addendum appended;
      prerequisites (app/credentials/redirect URI/report columns/`MP_*` env)
      done — gates all adapter tasks below
- [ ] Merge-agent: `MP_*` config (redacted `Debug`), `hmac` crate (shared with
      10), `tests/features.rs` wiring, router merge, registry line,
      `.env.example`
- [ ] `domain/csv.rs` + `domain/normalizer.rs` + `domain/external_id.rs`:
      mapping table implemented against the spike headers, unit tests green
      (atomic commit per rule group)
- [ ] `adapters/provider/dto.rs` + `client.rs`: token exchange/refresh, report
      create/list/poll/download with caps, ~1 req/s budget, Retry-After,
      sanitized errors; `cursor.rs` + `source.rs`: `SyncSource` impl (validate
      probe + user_ref rule, backfill/incremental/rescan cursor, task resume,
      anomaly counting, empty-batch pacing)
- [ ] Connect flow: `oauth_state.rs` (signed TTL state), authorize/callback
      handlers, 08 `connect`/`rotate` integration, redirect leg; refresh
      handling per open q4's ratified default (or the interim fallback)
- [ ] Integration suite green (engine path, duplicate/resume/needs_reauth/
      custodian_missing loop); `cargo fmt/clippy/test`;
      `SQLX_OFFLINE=true cargo check` (no new SQL); Merge-agent: m1.7
      deterministic alias additions (MP report headers, additive)
- [ ] Frontend slice + MSW + Vitest green; registry registration confirmed;
      roadmap status update is an owner action (this plan does not edit it).

## Acceptance criteria

- The spike addendum is recorded: production credentials obtained on the real
  personal account (or the blocking reason documented), a real 60-day CSV
  downloaded through the token, and the movement inventory (card/SPEI/yields/
  bills) appended; the CSV fallback works independently of the outcome.
- `MercadoPagoSource` compiles against 08's frozen port with **zero changes to
  08's contracts, schema or engine**; no migrations ship in this plan.
- Connecting authorizes via the signed-state flow (or the `oauth_code` connect
  body), stores the encrypted `SourceConfig::OAuth`, and fingerprints
  `sha256(user_id)`; tampered/expired states never create sources; duplicates
  → `sync_validation_failed`; re-auth rotates on the same row.
- A run against wiremock fixtures produces pending rows
  (`source='mercadopago'`, `external_id` per the frozen table,
  `sync_source_id`, `sync_items` links); re-running is 100 % duplicates;
  overlap windows create no double rows. Crash-resume from the cursor (task
  id + page) has no gaps/duplicates; `401` → `needs_reauth` without a retry
  storm; `429` honors `Retry-After` inside the ~1 req/s budget; poll pacing
  is 5→30 s; malformed input fails sanitized; anomalies are counted in the
  cursor, never silent.
- Transfers follow the conservative rule: only `WITHDRAWAL`/`PAYOUT`/cancels
  are transfers; inbound SPEI is pending income with the counterparty
  reference; card columns and payer metadata never persist; non-MXN rows are
  surfaced, not converted.
- Frontend slice compiles with MSW mocks, Spanish copy, connect/reauth buttons
  and the status states; e2e deferred to 12. `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` green;
  no `f64`/`f32`; no live provider calls in CI.

## Spike results (owner addendum — template)

| Question | Result |
| --- | --- |
| Production credentials activated on the PF account? | |
| 60-day report created → polled → downloaded (latency, statuses, list-before-create)? | |
| `TRANSACTION_TYPE` values observed | |
| Card purchases / SPEI-bank transfers / yields / bill payments visible? | |
| Header row + names (exact) | |
| Timestamp format + offset (GMT-4? configurable?) | |
| Delimiter + BOM + SOURCE_ID repeats + file retention/expiry | |
| Decision: API-first viable? Coverage gaps → CSV | |

Plus date and the owner's initials; the normalization table freezes after the
addendum.

## Merge-agent additions (parallel agents must not edit these)

- `apps/backend/src/features/mod.rs`: `pub mod mercadopago;`;
  `apps/backend/src/shared/router.rs`: merge
  `features::mercadopago::adapters::http::router()` (the two reserved-namespace
  routes); `apps/backend/src/shared/state.rs` (or 08's registry boot module):
  construct `MercadoPagoSource` and register it under `Provider::MercadoPago`
  (08 open q4 self-registration needs one line).
- `apps/backend/src/shared/config.rs`: `mp_client_id`, `mp_client_secret`
  (redacted `Debug`), `mp_redirect_uri`; `.env.example`: the three `MP_*`
  variables (shapes only, no real keys); `apps/backend/tests/features.rs`:
  wire the `mercadopago` unit/integration test subtree.
- `Cargo.toml` (workspace + `apps/backend`): `hmac = "0.12"` (shared with 10;
  whichever executor lands first introduces it, the merge agent dedups). No
  other new deps — the workspace has the rest.
- `apps/backend/src/features/imports/adapters/parsing/mapping_deterministic.rs`:
  **additive** alias entries for the documented MP report headers (English +
  observed panel variants from the spike) so m1.7's fallback maps them
  deterministically. The only other-feature touch; no behavior change for
  existing imports.
- Frontend shared: none (api client and MSW server exist from 03/08); no nav
  change (the connections page is 12's).

## Open questions

1. **Personal-account coverage (Task 1 gates everything)** — can a pure PF
   account activate production credentials and generate the full report? Docs
   are seller-oriented (research §9 risk 1). Default: the spike confirms it
   works; if not, the adapter waits and **the CSV fallback (m1.7) ships
   regardless**.
2. **Card/yield visibility** — purchases that do not debit the MP balance and
   "Informe de rendimientos" likely have no API surface. Default: not synced
   by API; covered by CSV/manual import (m1.7) with a UI coverage note;
   revisit if the spike proves otherwise.
3. **`payments/search` scope** — enrichment only per research §10. Default:
   **deferred** (the report is the ledger; search misses transfers/
   withdrawals/yields); the frozen `mp:{user_ref}:payment:{id}` namespace
   stays reserved.
4. **Token-refresh persistence (filed against 08)** — the frozen
   `fetch(creds, cursor)` gives the adapter no channel to hand rotated
   credentials back, but MP rotates the refresh token on every refresh.
   Default proposal: an additive `rotated_config: Option<SourceConfig>` on
   `FetchBatch`; the runner re-encrypts it via `SecretCipher`, bumps
   `secret_version`, audits `sync.source.rotated`. Interim fallback: rotated
   tokens live for the run only; a later `401` → `needs_reauth`. **The 08
   owner amends 08 first.**
5. **Repeat `SOURCE_ID` external ids (filed against 08)** — the frozen pattern
   `mp:{user_ref}:mov:{SOURCE_ID}` collides when a payment and its refund
   share `SOURCE_ID` (research §4), silently turning the second movement into
   a "duplicate". Default: type-suffixed variant
   `mp:{user_ref}:mov:{SOURCE_ID}:{transaction_type}` for repeats within a
   month; **filed against 08; ratify or amend.**
6. **Non-MXN rows** — no historical FX exists to convert with (07's price
   limitation). Default: item anomaly `unsupported_currency` (surfaced, never
   silently converted); FX conversion belongs to m2.6 reconciliation or a
   later FX module.
7. **`RateLimited` payload** — 08's runner text says "adapter-provided
   `retry_after`" but the frozen enum shows a bare variant. Default: the
   variant carries `Option<Duration>`; same filing as 10 open q10 (joint).
8. **Row-level error visibility** — adapter-side unrepresentable rows (unknown
   type, non-MXN) have no per-row channel in 08's ingest. Default: cursor
   `anomalies` counters + sanitized trace warns (explicit, never silent);
   adopt an 08 error-marker channel if one is ever added. **Filed against 08.**
