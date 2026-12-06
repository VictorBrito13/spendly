# 10. Bitso Integration — Plan

Status: **planned** (2026-12-05)
Roadmap ref: `m2.2` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/develop/project/research/02-bitso.md` (provider facts:
HMAC-SHA256 + nonce v2, permission→endpoint matrix, ledger-first endpoints,
300 RPM private, Nvio = Bitso's MXN IFPE wallet, Elastic IP, bitsors rejected),
`docs/develop/project/research/05-sync-engine.md` (engine design §2, §3, §5, §9
budgets), `research/00-overview-and-recommendations.md` (delivery order, spike
policy), `docs/develop/project/plans/08-sync-foundation.md` (frozen contracts:
`SyncSource` port, `NormalizedItem`, cursor JSON, `external_id` table, secret
envelope, reserved `/sync/{provider}/**` namespace, problem codes, audit events,
merge-agent policy), `plans/03-transactions.md` + `plans/04-investments.md`
(target-row semantics), `docs/development-standard.md` (§§1–8).

> **Roadmap note (owner action):** `roadmap.md` still names this module
> `09-integration-bitso.md`; the plan set renumbers it to **10** (wave order
> 08 → {09, 10, 11} → 12, per 08's roadmap note). Update the roadmap wording
> when this plan set is accepted; this plan does not edit the roadmap.

## Goal

Deliver the **Bitso adapter** on the 08 sync foundation: a read-only, HMAC-keyed
pull of the Bitso **ledger** (canonical) plus its enrichment streams, normalized
into `NormalizedItem`s and written by the engine as **`status='pending'` rows**
with `source='bitso'`, namespaced `external_id`s and `sync_source_id` set.
Spendly never moves funds: the client implements GET endpoints only.

**Nvio is not a second integration.** Nvio Pagos México is Bitso's MXN rail
(IFPE, licence P022/2020): the same login, the same account, the same ledger —
Nvio SPEI movements appear as ordinary `funding`/`withdrawal` entries. Spendly
keeps **one `Bitso` custodian** (m1.2 seed), never creates transfer rows between
"Bitso" and "Nvio", and builds no separate client. A standalone Nvio-only
account has no documented read API → statement **CSV via m1.7** (ships
regardless; this plan does not depend on it).

After 08, adding Bitso must mean one adapter + one connect flow: **zero schema
changes, zero engine changes**.

## Scope

- Use case: **UC-11** (Bitso/Nvio movements into the unified ledger).
- In scope:
  - `features/bitso/**`: custom HMAC client (nonce v2), `SyncSource`
    implementation for `Provider::Bitso` (`auth_kind = ApiKey`), ledger-first
    normalization, cursor policy, external-id derivation.
  - Task 1 (**folded spike**, explicit): permission→endpoint matrix test with a
    throwaway IP-restricted key on the owner's real account; key-profile
    decision. Gates the client's endpoint set.
  - Connect flow slice: `features/connections/bitso/**` (key form, permission
    checklist, server-IP display, status/needs_reauth copy, Spanish).
  - Rate budget inside the adapter (token bucket 4 req/s per account).
- Out of scope / deferred:
  - Matching, pending inbox UI, dashboards delta, transfer reclassification
    (m2.5/12). Synced rows land pending; Bitso↔bank own-account pairs become
    **transfer suggestions** there.
  - Webhooks (polling only), `/v3/fees` fee schedule, `/api/v4/currency_conversions`
    (v4 conversions are early-access; crypto↔crypto handled via ledger trades),
    MEXC/other exchanges (separate plans), Nvio standalone (CSV).
  - Writes of any kind (orders, withdrawals, security actions) — never, per the
    read-only decision (00 §Decisions 1).
  - E2E (Playwright) — deferred to 12 with the shared UI shells.

## Dependencies

- **Requires (hard gate):** 08 landed — `SyncSource`/`NormalizedItem`/
  `FetchBatch`/`SyncSourceError` ports, `SecretCipher` (env KEK envelope),
  runner/scheduler/ingest, generic `/sync/sources` API, problem codes. 08's
  acceptance criterion is that 09/10/11 compile against the frozen contracts
  without editing them.
- **Requires:** m1.2 catalogs — `Bitso` custodian and the seeded `assets`
  (BTC/ETH/USDT/USDC/…); unresolved asset symbols are item errors (`asset_missing`,
  mirrored on 08's custodian rule — see open question 6). `reqwest` (rustls),
  `sha2`, `hex`, `rand`, `chrono`, `rust_decimal`, `wiremock` already in the
  workspace; `hmac` is the one new crate (merge-agent addition).
- **Prerequisite (owner/infra, flagged):** EC2 **Elastic IP** allowlisted on the
  Bitso key (below) — sync traffic must egress from an allowlisted exact IPv4.
- **Enables:** 12 (matching: Bitso rows are transfer-suggestion candidates via
  `wid`/CLABE/address references; pending inbox; dashboards), m2.6
  reconciliation (real `balance_snapshots` from `/v3/balance`).

## Execution model (sub-agent oriented)

- **Wave B executor** (parallel with 09/11). Owns exactly
  `apps/backend/src/features/bitso/**`, `apps/backend/tests/features/bitso/**`,
  and `apps/frontend/src/features/connections/bitso/**`. Must not edit
  `shared/**`, `main.rs`, `Cargo.toml`, migrations, 08's contracts, or any
  other feature — all shared-surface work goes through *Merge-agent additions*.
- The 08 contracts are **frozen**: any needed change is filed as an open
  question against 08 (this plan files several, each with a default); the 08
  owner amends 08 first.
- **Task 1 (spike) and the prerequisite are owner-executed** (they need real
  Bitso credentials and AWS access); the executor consumes their outputs.

## Task 1 — Folded spike: permission→endpoint matrix (explicit)

The 00 spike policy requires the Bitso ledger-permission test **before m2.2
implementation**; it is folded into this plan as Task 1 so the key profile is a
recorded decision, not folklore.

- **Who/action (owner):** on the owner's real account, create **throwaway
  IP-restricted keys** (web UI, 2FA; secret shown once), restricted to the
  newly allocated Elastic IP. Key A: **read-only profile** — only *View
  balances* + *View account information*. Key B (created only if A fails):
  *Place orders* + the two read permissions. Withdrawals/security are **never**
  enabled on any key, including throwaways.
- **What is probed** (GET, limit=1, from the EC2 host), recording HTTP status +
  Bitso error code per endpoint: `/v3/balance/`, `/v3/ledger/`,
  `/v3/ledger/fundings`, `/v3/ledger/withdrawals`, `/v3/ledger/trades`,
  `/v3/fundings/`, `/v3/withdrawals/`, `/v3/user_trades/`, `/v3/fees`.
- **Recorded result:** the executor-independent outcome is appended by the
  owner to this plan as a *Spike results* addendum (template at the end of this
  document): success/`0202`/`0213` per endpoint × key profile, plus the observed
  shape of any Earn/staking and pending/failed entries seen on the account.
- **Decision (key profile, locked by the result):**
  1. If the read-only key reads `/v3/ledger/` (± fundings/withdrawals) → ship
     **read-only only**; `/user_trades/` enrichment is skipped.
  2. If `/v3/ledger/` (specifically trade rows) demands *Place orders* → key
     profile **+ Place orders** (GET-only client; margin never enabled; open
     orders never called). Documented residual risk (02 §2): an attacker on the
     allowlisted host could trade; no custody loss with withdrawals off.
  3. Withdrawals / security permissions: **NEVER**, on any profile.
- **Exit criteria:** matrix complete (success/`0202` per endpoint per profile);
  key profile decided and recorded; Elastic IP confirmed as the egress IP;
  observed Earn/pending shapes noted. If the read-only profile cannot read the
  ledger at all and *Place orders* is unacceptable → Bitso sync is blocked and
  the **fallback holds: CSV statement import (m1.7) ships regardless** — this
  plan never becomes a dependency for basic Bitso coverage.

## Prerequisite (owner/infra — flagged, blocks connect in prod)

- Allocate an **Elastic IP** on the EC2 (primary ENI, public subnet; 08-deployed
  stack), allowlist that exact IPv4 on the Bitso key (0–5 addresses allowed),
  and record it in the runbook. Re-associate on instance rebuild; if extra
  instances are ever added, either one egress proxy or allowlisting every IP
  (≤ 5) — documented in 02 §8.
- The UI **shows the server IP during connect** from the deployment env
  `NEXT_PUBLIC_SERVER_EGRESS_IP` (injected by Jenkins/instance env; **no new
  API route**): a copyable read-only field "IP del servidor (salida): {ip}",
  with a warning when unset ("Sin IP configurada: pide la IP de salida al
  administrador"). A backend `/meta/egress-ip` route would be cleaner but adds
  a route outside the frozen set — open question 8, default: env var.

## Design

### Module layout

```text
apps/backend/src/features/bitso/
  mod.rs
  domain/
    external_id.rs     // derivation + content-hash fallback (pure)
    normalizer.rs      // Bitso ledger/dto → NormalizedItem rules (pure)
    error.rs           // feature error enum (thiserror)
  adapters/
    provider/
      dto.rs           // serde DTOs for Bitso responses (tolerant parse)
      client.rs        // BitsoClient: reqwest(rustls) + HMAC + nonce v2 + token bucket
      cursor.rs        // cursor JSON state (serde, ≤8 KiB)
      source.rs        // BitsoSource: SyncSource impl (validate/fetch)
```

The adapter is a pure outbound implementation of 08's frozen port — it holds no
DB access, no owner id, no engine state; everything it persists travels through
the returned items and cursor.

### Client (`adapters/provider/client.rs`)

- **Custom thin client; `bitsors` is rejected**: repository returns 404 and the
  last release is Jan 2023 (unmaintained), it signs **nonce v1** (13-digit
  millis, no salt) which Bitso has rejected since the Nov 2025 v2 rollout, its
  `marker` is `u32` while ledger markers are string `eid`s, and it drags in
  OpenSSL (workspace is rustls). A ~400-line internal client is cheaper than
  fighting a broken dependency (02 §9).
- **Signing (nonce v2):** `signature = hex(HMAC_SHA256(secret, nonce + METHOD +
  path_with_query + body))`, header `Authorization: Bitso {key}:{nonce}:{signature}`;
  GET body is empty. Nonce = 13-digit epoch-millis + random 1–6 digit salt
  (total 14–19 digits), monotonic per client instance. Secret arrives decrypted
  from 08's `SecretCipher` as `SourceConfig::ApiKey { key, secret }`; it lives
  in a zeroizing string, is never logged, never in URLs, and provider errors
  are sanitized before crossing layers (08 rule).
- **Endpoints (GET only):** `/v3/balance/`, `/v3/ledger/`
  (`sort=desc`, `limit≤100`, `marker={eid}`), `/v3/fundings/` (`fids`, `status`),
  `/v3/withdrawals/` (`wids`, `status`), `/v3/user_trades/` (`tids`) — the last
  only when the spike decided the Place-orders profile. Base URL is a
  constructor parameter: prod `https://api.bitso.com/api/v3/`; tests point at
  wiremock; the documented manual smoke test points at `api-sandbox.bitso.com`.
- **Rate budget (adapter-owned, per 05 §9):** token bucket **4 req/s
  (240/min) per account, burst 5**, one in-flight request per source (the
  engine's per-provider `Semaphore(1)` guarantees single-flight). A fetch page
  may issue several HTTP calls (ledger page + per-item enrichment); all of them
  pass through the same bucket. No adapter-internal retries: 5xx/timeout →
  `ProviderUnavailable` and 08's runner owns page retries/backoff; the failure
  breaker is 08's `consecutive_failures ≥ 3 → min(6 h, 1 m·2ⁿ) ± 10 %`
  scheduling backoff — the adapter adds no separate breaker state.
- **Error mapping (Bitso code → `SyncSourceError`):**

| Bitso signal | HTTP | `SyncSourceError` | Engine effect (08 runner) |
| --- | --- | --- | --- |
| `0202` key not authorized (on a stream that previously worked) | 401 | `Unauthorized` | `needs_reauth`, `next_sync_at = NULL`, no retry storm |
| `0213` IP not allowed | 401 | `Unauthorized` | same; the connect-time probe and UI server-IP block are the diagnostic path |
| `0215` bad signature, `0206/0207` bad nonce | 401 | `CredentialsInvalid` | terminal, surfaced as `sync_credentials_invalid`; should never happen — loudly visible |
| `0801`/`0802`/HTTP 420 lockout | 420/429 | `RateLimited(retry_after)` | honor `Retry-After` (header, else 60 s); one schedule-level retry; repeated lockouts escalate via engine backoff |
| 5xx / timeout | — | `ProviderUnavailable` | 3 in-run page retries then `partial`/`failed` |
| malformed JSON (`success:true` without payload, wrong shapes) | 200 | `InvalidResponse` | treated as provider failure (page-level) |
| unknown `operation` value in a ledger entry | 200 | `UnsupportedItem(op)` | page error → run `partial`; entry retried on the next pass |

### `validate` — probe and account identity

`validate(creds)` runs the connect-time permission probe and returns the frozen
`AccountIdentity { provider_account_ref }`:

- Probes, in order: `GET /v3/balance/` (must succeed), `GET /v3/ledger/?limit=1`
  (must succeed — no ledger, no sync), then `limit=1` on `/v3/fundings/` and
  `/v3/withdrawals/` (optional; capability, not a requirement). A failing
  required probe → `CredentialsInvalid` and the HTTP layer renders
  **`sync_credentials_invalid` (422) with a sanitized detail** naming the probe
  and the Bitso code, e.g. `ledger no autorizado por la clave (0202) — revisa
  los permisos`, or `IP del servidor no permitida (0213)`. Optional-probe
  failures do **not** fail the connect (ledger-first design tolerates missing
  enrichment; run-time detection records them in the cursor, below).
- **`provider_account_ref` (chosen rule):** no stable user id is documented
  (`/account_status` is WIP; 05 open q3). The adapter returns
  `"key:" + sha256_hex(key)` (stable, ≤191, non-secret; the raw key never
  leaves the client). The engine fingerprints `sha256(provider_account_ref)`.
  Once connected the ref is **frozen for the source's lifetime**: key rotation
  goes through the generic `/rotate` endpoint (same row, fingerprint kept);
  connecting a *new* key is a deliberate second source (multi-account is
  supported). If a stable provider id surfaces (open question 3), adopting it
  changes external-id namespaces → one disconnect/reconnect, acceptable before
  first release only.

### `fetch` — ledger-first normalization

One `fetch` call returns **one ledger page** (`limit=100`, `sort=desc`,
`marker=eid`) plus, for the entries on that page only, the enrichment calls
needed to classify them (e.g. `funding` entries carry `details.fid` →
`/v3/fundings/?fids=…` for `method`/sender CLABE; `withdrawal` entries →
`/v3/withdrawals/?wids=…` for `status`/`amount_to_send`/destination details).
The ledger is canonical; detail streams only enrich — an event is **never
imported twice** (ledger-eid external ids win over tid/fid/wid ones).

- **Cursor JSON (adapter-owned; stored verbatim by 08, ≤8 KiB):**

```json
{
  "v": 1,
  "phase": "backfill",                     // backfill | incremental
  "window_start": "2026-12-01",            // current 30-day window (backfill)
  "window_end": "2026-11-30",
  "marker": "c4ca4238a0b923820dcc509a6f75849b",   // next desc marker (eid)
  "watermark_utc": "2026-12-05T03:14:00Z",        // newest processed created_at
  "capabilities": { "fundings": null, "withdrawals": null, "user_trades": null }
}
```

- **Backfill (cursor = None, initial pass):** ledger desc from now, **30-day
  windows** paged by `marker` until `created_at` crosses the window start;
  default horizon **24 months** (02 §7; the connect DTO is frozen, so the
  horizon is fixed in V2 — open question 9). 08's `backfill_from` column stays
  engine-owned/NULL for Bitso (the frozen `fetch` signature cannot carry it).
- **Incremental (cursor.phase = incremental):** fetch newest pages until the
  stop condition — an already-processed `marker` reached **and** coverage of
  `watermark_utc − 24 h` (the 24 h overlap catches late ledger entries) — then
  `next_cursor = None` finishes the run. Overlap is harmless: idempotency is
  `UNIQUE(owner, source, external_id)`.
- **First fetch of every run (`cursor = None`) also emits `balance` items**
  for each non-zero currency in `/v3/balance/` (`custodian_hint = "Bitso"`,
  `asset_symbol_hint` uppercased, `quantity` = total). They upsert
  `balance_snapshots(source='api')` idempotently per `(owner, date, custodian,
  asset)` — real balances for net worth; day-by-day history is m2.6.
- **Capability fallback:** a `0202` on an enrichment stream whose key never had
  the permission (probe never succeeded for it) sets
  `capabilities.{stream} = false` in the cursor and subsequent pages skip that
  call, using ledger details only. A `0202` on a stream that previously worked
  → `Unauthorized` → `needs_reauth` (key revoked).
- **Dates:** parse ISO 8601 with offset → UTC (kept for ordering/watermarks);
  convert to the user calendar date with **`America/Mexico_City` = fixed
  UTC−6** (Mexico abolished DST in 2022; a `FixedOffset(-06:00)`, no
  `chrono-tz` dep). Never dedup on local date.
- **Amounts:** Bitso decimal strings parsed straight into `rust_decimal`
  (no `f64`/`f32`); legs read from `balance_updates` (authoritative), `book`
  only as a fallback; tickers normalized to uppercase `asset_symbol_hint`s.

### Normalization rules (target semantics per 03/04)

Fiat (MXN) movements become **transactions**; crypto-only movements become
**investment ops**; trades become **investment ops** per 04. `custodian_from_hint`
/`custodian_to_hint` resolve against the global custodian catalog (08);

| Bitso event (ledger canonical) | Emitted item(s) |
| --- | --- |
| `funding`, fiat (MXN), settled (`complete`) | `Transaction income` — `custodian_from_hint = None`, holding hint `Bitso`; `external_reference` = sender CLABE / method / `legal_operation_entity` (Nvio rows are ordinary fundings) |
| `funding`, crypto, settled | `InvestmentOp adjustment` (+signed quantity, note "Depósito Bitso") — zero-cost position add, PNL-neutral; `external_reference` = tx hash/address. (`yield`/`bonus` reserved for rewards/promos below) |
| `funding`, `pending`/`failed` | **skipped** (not emitted; picked up when settled) |
| `withdrawal`, fiat, settled, third party | `Transaction expense` at full `amount` (fee included) — the fee is part of the spend |
| `withdrawal`, fiat, settled, own account | `Transaction transfer` candidate at `amount_to_send` + **derived fee sub-row** `Transaction expense` (category hint `fees`), external ids `…:withdrawal:{wid}` and `…:withdrawal:{wid}:fee` (open question 1) |
| `withdrawal`, crypto, settled | `InvestmentOp adjustment` (−signed quantity, note "Retiro Bitso → {dest}") — a movement, **never a sale**; `external_reference` = wid + destination address |
| `withdrawal`, `pending`/`failed` | **skipped**; refunds arrive as ordinary fundings; failed→refund linkage is m2.5/12 matching |
| `trade`, fiat↔crypto | `InvestmentOp buy` (crypto delta > 0) / `sell` (delta < 0): `quantity` = crypto leg, `fiat_amount` = MXN leg (**Money MXN** — USD books set `fiat_amount = None`, Phase 1 is MXN-only), `price_usd` = USD-book unit price when the book is USD, else `None` (valuation falls back to `price_snapshots` per 04) |
| `trade`, crypto↔crypto | **two** `InvestmentOp`s: `conversion_out` + `conversion_in`, positive quantities, no fiat, shared `external_reference` = eid (pairing into `conversion_id` is the ingest/writer's concern); external ids `…:ledger:{eid}:out` / `:in` (open question 1) |
| `fee` ledger entry, `details.tid` links a seen trade | folded into that trade op's `fee` (Money, charged currency) — **never** a second expense row |
| `fee` entry with no linkable trade | skipped + trace log (orphan; expected never in practice) |
| Earn/staking reward (crypto funding without fiat rail, method indicates Earn) | `InvestmentOp yield` — zero cost, adds to position, not a contribution (spike confirms the shape; open question 4) |
| MXN Earn interest / promo pesos | `Transaction income` |
| promo/referral crypto | `InvestmentOp bonus` (zero cost) |
| balances (first fetch per run) | `Balance` items per non-zero currency |

- **Transfer resolution (V2 rule, explicit):** the adapter **never emits a
  `transfer` transaction on its own**: a transfer requires both custodians
  (m1.3), and the frozen `fetch(creds, cursor)` signature gives the adapter no
  owner, no DB, no own-account registry. Every funding/withdrawal is emitted as
  income/expense (or the crypto adjustment above) **carrying the counterparty
  reference** (CLABE, SPEI key, crypto address, `wid`) in `external_reference`;
  m2.5/12 internal-transfer matching (±3 days, reference-dominant scoring) is
  what converts own-account pairs — bank↔Bitso, wallet↔Bitso — into one-row
  transfers (`custodian_id` from / `custodian_to_id` to), per 05 §4. The
  `source_addresses` registry (08) covers eth/btc/tron addresses only; own
  SPEI/CLABE registry is not representable — open question 7.
- **`external_id` derivation (frozen 08 table):**

| Item | Stable identity | Pattern |
| --- | --- | --- |
| Ledger entry (eid present) — the normal case | `eid` | `bitso:{account_ref}:ledger:{eid}` |
| Trade/funding/withdrawal seen only in an enrich stream | `tid`/`fid`/`wid` | `bitso:{account_ref}:trade|funding|withdrawal:{id}` |
| Derived fee sub-row of a withdrawal | `wid` | `bitso:{account_ref}:withdrawal:{wid}:fee` |
| Conversion legs of a crypto↔crypto trade | `eid` | `bitso:{account_ref}:ledger:{eid}:out` / `:in` |
| Entry with **no eid at all** | content hash | `bitso:{account_ref}:hash:{sha256_hex[0..32]}:{n}` |

Content-hash fallback (08 rule): sha256 over the canonical row fields —
`operation`, `created_at` (UTC), `details.tid|fid|wid`, canonicalized
`balance_updates` — **plus the calendar month** as part of the hash input, with
occurrence `:{n}` for same-month repeats. Collisions surface as the unique-key
conflict, never silent loss. The ledger-eid pattern and the tid/fid/wid
fallback are mutually exclusive per event (never both imported).

## Data model

**No migrations.** All Bitso state lives in 08's `0009_sync_foundation.sql`
tables: the source row (`provider='bitso'`, `cursor_json`, encrypted
`ApiKey { key, secret }` config), `sync_runs`, `sync_items` (raw payload only
for errored items, 30-day expiry), and the `sync_source_id` columns + pending
rows on `transactions`/`investment_ops`, plus `balance_snapshots(source='api')`.
The `source` enums already carry `bitso` (`TransactionSource`, `OpSource`).
No new tables, columns, indexes or `.sqlx/` regeneration.

## API

**No new routes.** The adapter uses only the frozen 08 set; the reserved
`/api/v1/sync/{provider}/**` namespace stays **unused for Bitso** (no OAuth
callback exists — HMAC keys are pasted, not redirected). The connect body is
the generic one with the adapter-defined credentials:

```json
POST /api/v1/sync/sources
{ "provider": "bitso", "label": "Bitso principal",
  "credentials": { "key": "…", "secret": "…" } }
```

- `key`/`secret` are validated non-empty, probed via `validate`, envelope-
  encrypted (08 `SecretCipher`), never returned, never logged. Rotate re-probes
  and re-encrypts in place; disconnect overwrites ciphertext (08).
- Permission-probe results surface in connect/validate errors as
  `sync_credentials_invalid` (422) with sanitized details naming the failing
  probe and Bitso code (0202 permission / 0213 IP). Partial capability
  (fundings/withdrawals denied) connects fine.
- Everything else — list/health, `validate`, `rotate`, trigger `202 {run_id}`,
  `409 sync_already_running`, runs/items history, problem codes
  (`sync_source_not_found`, `sync_validation_failed`, `sync_needs_reauth`,
  `sync_provider_unavailable`, `sync_rate_limited`, `secret_error`) — is 08's
  frozen behavior. Audit events are 08's frozen list
  (`sync.source.connected|validated|rotated|disconnected`, `sync.run.*`,
  `sync.item.*`); the adapter adds none.

## Security

- **Least-privilege key (locked):** connect UI instructs (Spanish) the exact
  Bitso key creation: web-only, 2FA, secret shown once; enable **only** *Ver
  saldos* + *Ver información de la cuenta* (+ *Realizar órdenes* only if the
  spike decided profile 2); **"Hacer retiros" y "Realizar acciones de
  seguridad" quedan siempre deshabilitados**; allowlist the displayed server IP
  (máx. 5). The read-only posture means Spendly never calls a state-changing
  endpoint even when the key could (GET-only client).
- **Secrets at rest:** key/secret live only inside 08's envelope (per-source
  DEK, XChaCha20-Poly1305, AAD binding); decrypted only in the runner/validate/
  rotate paths; no `Debug`/`Serialize` on secret types; zeroized on drop;
  errors and logs sanitized (no keys, CLABEs, addresses, amounts). Owner
  scoping on every read/write is 08's; `super_admin` has no cross-owner access.
- **Rate/lockout discipline:** 4 req/s token bucket per account, single-flight
  per source (engine semaphore), `RateLimited` carries the honored
  `retry_after`; repeated lockouts escalate through 08's backoff — never a
  retry storm against a 420/24 h lockout.
- **ToS/legal notes (02 §10, not legal advice):** Bitso ToS (2026-04-14) makes
  the account holder responsible for API keys and account activity (§22.1);
  automated read use through the official API is contemplated; scraping,
  credential sharing, and any write/withdrawal action are out of scope. Storing
  other users' keys requires consent + documented retention/deletion
  (disconnect destroys ciphertext); legal review before enabling third-party
  users. One key per environment; the throwaway spike keys are revoked after
  Task 1.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/bitso/{unit,integration}` wired from
`tests/features.rs`; wiremock for contract tests; `#[sqlx::test]` for the full
adapter→engine path; **no live Bitso calls in CI** (the documented manual smoke
test against the sandbox is owner-executed).

### Contract (wiremock)

- given fixed key/secret/nonce/method/path/body fixture vectors, when a request
  is signed, then the `Authorization` header equals the independently
  cross-checked hex signature (nonce = 13-digit epoch ms + salt, 14–19 digits),
  and the signed string covers the exact path+query (02 §1).
- given a nonce generated twice within the same millisecond, when signed, then
  the salts differ and the nonce stays monotonic.
- given 3 ledger pages linked by `marker=eid`, when the run fetches, then pages
  are requested in order and each batch's items are ingested before the cursor
  advances (08 runner semantics).
- given a `0202` on a previously-working stream, when fetching, then
  `Unauthorized` → source `needs_reauth`, `next_sync_at = NULL`, no retries.
- given a `0213`, when connecting, then `sync_credentials_invalid` with the IP
  detail; given an IP fix, `validate` clears the state.
- given `0801`/HTTP 420 (with and without `Retry-After`), when fetching, then
  `RateLimited` carries the retry hint and no immediate request follows; the
  bucket never exceeds 4 req/s sustained, burst 5.
- given malformed responses (`success:false` shapes, `success:true` without
  payload, wrong field types, truncated page), when fetching, then
  `InvalidResponse`/`UnsupportedItem` per the mapping table and a sanitized
  error (no key/URL).
- given an enrichment stream denied with `0202`, when later pages fetch, then
  the call is skipped via the cursor capability and ledger details are used.

### Unit (normalizer/external-id, no I/O)

- given an Nvio fiat funding (`legal_operation_entity: "Nvio Pagos Mexico"`,
  sender CLABE), when normalized, then one `Transaction income` with holding
  hint `Bitso`, `external_reference` = sender CLABE, and `date` = UTC−6
  calendar date of `created_at` (UTC kept for the watermark).
- given a settled fiat withdrawal to a third party, when normalized, then one
  `expense` at full `amount`; given an own-account withdrawal with
  `amount_to_send`, then one transfer candidate at `amount_to_send` plus the
  `:fee` expense sub-row (category hint `fees`), both rooted on the same `wid`
  (withdrawal↔deposit pairing fixture).
- given a MXN-book trade (btc −0.25232073, mxn +1013.540958479115, `details.tid`),
  when normalized, then `InvestmentOp buy`, `quantity` = 0.25232073,
  `fiat_amount` = 1013.54 MXN as Money, `price_usd = None`, fee folded from the
  tid-linked ledger `fee` entry (never a second row); a USD-book trade yields
  `fiat_amount = None` and `price_usd` = the USD unit price.
- given a crypto↔crypto trade, when normalized, then exactly two ops
  (`conversion_out`/`conversion_in`), positive quantities, shared
  `external_reference` = eid, `:out`/`:in` external ids.
- given a crypto funding / crypto withdrawal, when normalized, then signed
  `adjustment` ops (note carries dest/origin + reference), never a sale and
  never an MXN transaction.
- given an Earn-shaped crypto funding, when normalized, then a `yield` op
  (zero cost, not a contribution); a promo crypto funding → `bonus`.
- given a pending/failed funding or withdrawal, when normalized, then nothing
  is emitted for it.
- given an entry without `eid`, when external ids derive, then the
  content-hash fallback includes operation, UTC `created_at`, `details.*`,
  canonicalized `balance_updates` and the calendar month, with `:{n}`
  occurrence; the same input yields the same id (property), and a ledger-eid
  event never also claims the tid/fid/wid id.
- given `cursor` JSON, when serialized/deserialized, then it round-trips within
  8 KiB and unknown fields are preserved verbatim by the engine.

### Integration (`#[sqlx::test]` + wiremock, full engine path)

- given a connected bitso source, when a manual run executes against wiremock
  fixtures, then pending rows exist with `source='bitso'`, namespaced
  `external_id`s, `sync_source_id` set, and `sync_items` link targets; re-running
  the same pages yields `items_duplicate` only and zero updated financial rows.
- given a crash after page 2's cursor commit, when a new run claims, then it
  resumes from the stored cursor with no gaps or duplicates.
- given a `0202` mid-run, then the run finishes with `needs_reauth` and the
  cursor is preserved for resume after revalidation.
- given crypto↔crypto trades and withdrawal fee sub-rows, then the rows land
  under the frozen suffix external ids without colliding.
- given balance items, then `balance_snapshots(source='api')` upserts are
  idempotent per `(owner, date, custodian, asset)`.
- given a foreign owner, then nothing leaks through any 08 endpoint (08's
  suite covers the generic set; here only the bitso-shaped fixtures run).

### Frontend (Vitest, MSW)

- key form validation (non-empty key/secret), permission checklist copy, server
  IP present/absent states; connect against MSW handlers for the generic
  endpoints (201/422 `sync_credentials_invalid`/409), status + needs_reauth
  copy; e2e deferred to 12.

### Spike results (owner addendum — template)

| Endpoint | Read-only key (A) | +Place orders (B) | Code observed |
| --- | --- | --- | --- |
| `/v3/balance/` | | | |
| `/v3/ledger/` (+sub-forms) | | | |
| `/v3/fundings/` | | | |
| `/v3/withdrawals/` | | | |
| `/v3/user_trades/` | | | |
| `/v3/fees` | | | |

Plus: decided key profile, Earn/pending shapes observed, EIP confirmed, date.

## Frontend slice

Only `apps/frontend/src/features/connections/bitso/**` (domain/api/ui); pages
and shells stay 12's. Reuses the shared `lib/api` client (no cross-feature
imports); MSW handlers for the generic sync endpoints.

- `domain/`: types + Zod schemas for the bitso connect payload (`key`, `secret`
  non-empty), permission-checklist model, formatting helpers. Client-side
  validation only; the backend is authoritative.
- `api/`: typed wrappers `connectBitso`, `validateSource`, `rotateSource`,
  `triggerSync`, `getSource` — plain calls to the frozen 08 endpoints
  (`POST /api/v1/sync/sources` with `provider: "bitso"`, etc.), errors mapped
  from problem codes.
- `ui/`: `BitsoConnectForm` — Clave API + Secreto API inputs; **permission
  checklist** (static Spanish instructions mirroring the key-creation flow:
  "Marca solo: Ver saldos · Ver información de la cuenta. Nunca marques:
  Hacer retiros · Realizar acciones de seguridad." + Place-orders note when the
  spike profile requires it); **server-IP block** ("IP del servidor (salida):
  {ip} — agrégala a las direcciones IP permitidas al crear tu clave", copy
  button, warning when the env var is unset); key-creation link (2FA, secret
  shown once). Status surfaces: connected ("Conectado", último/próxima sync,
  "Sincronizar ahora"), partial ("Sincronización parcial"), needs_reauth ("Tu
  clave fue revocada o perdió permisos — reconecta"), error rows with the
  sanitized code. Spanish copy, English identifiers, status not by color alone
  (text + `aria-live`, per 05 §7).
- Tests: Vitest unit (schemas/format) + integration (api adapter against MSW,
  form states). **E2E deferred to 12.**

## Tasks

- [ ] BDD tests first: wiremock contract + normalizer/external-id unit +
      integration skeletons (red)
- [ ] Merge-agent: `hmac` workspace dep + `tests/features.rs` bitso wiring
- [ ] Owner: Task 1 spike executed, results addendum appended to this plan,
      key profile decided; EIP allocated/allowlisted; `NEXT_PUBLIC_SERVER_EGRESS_IP`
      set (prerequisite)
- [ ] `client.rs`: nonce v2 signing, fixture-vector tests green, token bucket,
      error mapping, sanitized errors
- [ ] `external_id.rs` + `normalizer.rs`: mapping table implemented, unit tests
      green (atomic commit per rule group)
- [ ] `cursor.rs` + `source.rs`: `SyncSource` impl (validate probe + ref rule,
      backfill/incremental cursor, capability fallback, balance items)
- [ ] Integration suite green (engine path, duplicate/resume/needs_reauth);
      `cargo fmt/clippy/test`; `SQLX_OFFLINE=true cargo check` (no new SQL)
- [ ] Frontend slice + MSW + Vitest green
- [ ] Merge-agent: registry registration (below); roadmap status update is an
      owner action (this plan does not edit the roadmap)

## Acceptance criteria

- The spike matrix is recorded in this plan's addendum and the key profile is a
  written decision; throwaway keys revoked; withdrawals/security permissions
  were never enabled on any key.
- `BitsoSource` compiles against 08's frozen port with **zero changes to 08's
  contracts, schema or engine**; no migrations ship in this plan.
- Connecting validates via the balance+ledger probe, stores the encrypted
  ApiKey config, and computes the frozen fingerprint from
  `key:{sha256(key)}`; missing ledger permission → `sync_credentials_invalid`
  with a sanitized detail; missing enrichment permission connects and degrades.
- A run against wiremock fixtures produces pending rows (`source='bitso'`,
  `external_id` per the frozen table, `sync_source_id`, `sync_items` links),
  balance snapshots, and honors the ledger-first rule (no event imported
  twice); re-running is 100 % duplicates.
- Crash-resume from the cursor has no gaps/duplicates; `0202` on a working
  stream → `needs_reauth` without a retry storm; 420/`0801` honors
  `Retry-After` inside the 4 req/s bucket; malformed pages fail sanitized.
- Nvio rows are ordinary Bitso fundings/withdrawals; one custodian; no
  Bitso↔Nvio transfer rows ever created.
- Frontend slice compiles with MSW mocks, Spanish copy, server-IP display and
  the permission checklist; e2e deferred to 12.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` green; no `f64`/`f32`; no live provider calls in CI.

## Merge-agent additions (parallel agents must not edit these)

Expected: **none beyond 08** — the adapter is self-contained behind the frozen
port. The only shared-surface items this plan needs:

- `Cargo.toml` (workspace + `apps/backend`): **`hmac = "0.12"`** — the one new
  crate (HMAC-SHA256 signing; `sha2`, `hex`, `reqwest`, `rand`, `chrono`,
  `rust_decimal`, `wiremock` are already in the workspace; 08 adds
  `chacha20poly1305`/`zeroize` for the envelope).
- `apps/backend/tests/features.rs`: wire the `bitso` unit/integration test
  subtree (standard per-feature wiring, as 03/04 do).
- The 08 adapter-registry wiring: construct `BitsoSource` (client + deps) and
  register it under `Provider::Bitso` wherever 08 lands the `ProviderRegistry`
  boot self-registration (`shared/state.rs` or 08's registry module). Adapters
  "self-register at boot" per 08 open q4, which in Rust requires one
  construction line in shared wiring.
- Frontend shared: none (api client and MSW server exist from 03/08); no nav
  change (the connections page is 12's).

## Open questions

1. **Derived sub-row external ids vs the frozen table** — the withdrawal fee
   sub-row and conversion legs need `:fee` / `:out` / `:in` suffixes beyond the
   frozen patterns. Default: suffixes as above (deterministic, namespaced,
   ≤255, one root event per row). **Filed against 08; ratify or amend.**
2. **Ledger permission result (Task 1)** — decides the key profile and whether
   `/user_trades/` enrichment exists. Default: read-only profile succeeds;
   Place orders only if `/v3/ledger` trade rows demand it; withdrawals/security
   never.
3. **Stable account identity** — no documented stable user id; default ref
   `key:{sha256(key)}` frozen at connect; adopt a provider id only if the spike
   surfaces one (one-time disconnect/reconnect, pre-release only).
4. **Earn/staking representation** — ledger documents four operation types;
   Earn likely arrives as fundings. Default: crypto reward-shaped funding →
   `yield` op; MXN interest → income. Confirm by observing a reward cycle.
5. **Pending/failed withdrawals and refunds** — default: non-final movements
   skipped; failed-withdrawal refunds arrive as fundings and pair with the
   failed `wid` via m2.5/12 matching (reference-dominant); not adapter work.
6. **`asset_symbol_hint` resolution** — 08's hint-resolution section covers
   category/custodian but not assets. Default: mirror the custodian rule —
   unresolved symbol → item error `asset_missing`, run `partial`, super_admin
   adds the asset, re-sync succeeds. **Filed against 08.**
7. **Own-account registry for SPEI/CLABE** — `source_addresses` is
   eth/btc/tron-only (frozen CHECK), so fiat own-account matching is
   matcher-driven (12) in V2; the adapter emits income/expense with counterparty
   references. Default accepted; a registry extension is an 08 amendment.
8. **Server-IP delivery** — default: `NEXT_PUBLIC_SERVER_EGRESS_IP` env (no new
   route); a `GET /meta/egress-ip` route would need 08/roadmap sign-off.
9. **Backfill depth** — fixed 24 months (frozen connect DTO cannot carry it);
   deeper history via CSV import (m1.7). Confirm acceptable.
10. **`RateLimited` payload** — 08's runner text says "adapter-provided
    `retry_after`" but the frozen enum shows a bare variant. Default: the
    variant carries `Option<Duration>`. **Filed against 08.**
