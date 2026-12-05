# 05. Sync Engine — Research & Design

Status: **proposed** (2026-12-05)
Roadmap ref: `m2.4` (sync engine) and `m2.5` (duplicates/internal transfers) —
`docs/develop/project/roadmap.md`
Scope: cross-cutting V2 design for `m2.1` Mercado Pago, `m2.2` Bitso, `m2.3`
wallets, `m2.11` secrets, and the `m1.3`/`m1.6`/`m1.7` contracts they depend on.
All URLs accessed **2026-12-05**. Claims marked *unverified* are not relied on.

## Verdict

Build a **pull-based, account-centric, at-least-once engine** with **idempotent
writes** and **visible runs**. One `sync_sources` row is one provider account or
public address; multiple rows per provider are allowed. Keep
`UNIQUE(owner_id, source, external_id)` and namespace `external_id` by account so
the schema stays the idempotency authority.

Use a **custom tokio tick + MySQL lease** on one EC2, not a job queue: due time,
lease, cursor and status already live in MySQL. Sync writes `pending` rows;
dashboards exclude them until approval. Transfers are suggestions; only exact
reference/amount/date may auto-link. Secrets use **per-source envelope
encryption** with an env KEK and a KMS-ready port; decrypt only in the worker.
Read-only: no trading/withdrawals/private keys; Bitso keys IP-allowlisted.

| Decision | Choice |
| --- | --- |
| Source granularity | One active row per account/address; unique `(owner, provider, fingerprint)` |
| Idempotency | Namespaced `external_id` under the existing unique key |
| Pending rows | Bulk-approved; excluded from income/spending/surplus |
| Secrets | Per-source DEK, XChaCha20-Poly1305, env KEK, KMS-ready |

## 1. Data model

Current tables lack account identity, cursors, resumable backfill, per-item
errors and target links.

```sql
-- Indicative; split into logical migrations at execution.
create table sync_sources (
  id binary(16) primary key, owner_id binary(16) not null,
  provider varchar(20) not null, label varchar(100) not null,
  provider_account_id varchar(191) null, account_fingerprint char(64) not null,
  network varchar(32) null, address varchar(255) null,
  kek_id varchar(2048) not null, secret_version smallint not null,
  wrapped_dek varbinary(6144) not null, wrap_nonce binary(24) null,
  config_nonce binary(24) not null, encrypted_config varbinary(8192) not null,
  enabled tinyint(1) not null default 1,
  status varchar(20) not null default 'idle',
  interval_seconds int not null default 21600, next_sync_at timestamp null,
  last_success_at timestamp null, last_error_code varchar(64) null,
  consecutive_failures int not null default 0, backfill_from date null,
  lease_owner varchar(128) null, lease_until timestamp null,
  created_at timestamp not null default current_timestamp,
  updated_at timestamp not null default current_timestamp on update current_timestamp,
  deleted_at timestamp(6) null,
  active_key tinyint generated always as (if(deleted_at is null, 1, null)) stored,
  unique key sync_sources_account_uq
    (owner_id, provider, account_fingerprint, active_key),
  key sync_sources_due_idx (enabled, status, next_sync_at)
);

-- sync_cursors: (source_id, stream), cursor_value, watermark_at/id, window dates.
create table sync_runs (
  id binary(16) primary key, source_id binary(16) not null,
  owner_id binary(16) not null, trigger_mode varchar(16) not null,
  status varchar(16) not null, -- running|ok|partial|failed|cancelled
  attempt smallint not null default 1, started_at timestamp(6) not null,
  finished_at timestamp(6) null, new_items int not null default 0,
  duplicate_items int not null default 0, skipped_items int not null default 0,
  error_items int not null default 0, error_code varchar(64) null,
  error_detail varchar(500) null, trace_id varchar(64) null,
  active_source_id binary(16) generated always as
    (case when status = 'running' then source_id else null end) stored,
  unique key sync_runs_one_running_uq (active_source_id)
);

create table sync_items (
  id binary(16) primary key, run_id binary(16) not null,
  source_id binary(16) not null, owner_id binary(16) not null,
  provider_item_id varchar(191) not null, external_id varchar(255) not null,
  kind varchar(20) not null, result varchar(20) not null,
  error_code varchar(64) null, error_detail varchar(500) null,
  raw_payload json null, raw_expires_at timestamp null,
  target_transaction_id binary(16) null, target_investment_op_id binary(16) null,
  created_at timestamp(6) not null default current_timestamp(6),
  unique key sync_items_run_item_uq (run_id, provider_item_id, kind)
);

-- m2.5 transaction_matches: owner, kind, status, confidence, rule_version,
-- left/right/canonical ids, evidence, unique(owner,left,right,kind).
alter table transactions add column sync_source_id binary(16) null after external_id,
  add key transactions_owner_sync_source_idx (owner_id, sync_source_id, date);
alter table investment_ops add column sync_source_id binary(16) null after external_id,
  add key investment_ops_owner_sync_source_idx (owner_id, sync_source_id, date);
```

FKs/checks follow the m1.3/m1.7 style (`CASCADE` from owner/source/run,
`SET NULL` from targets). Invariants:

- One active source per `(owner, provider, account_fingerprint)`; wallets are one
  public address/xpub per network. Private keys/seeds are never accepted.
- One `running` run per source via `sync_runs_one_running_uq` + lease; MySQL
  unique indexes permit multiple `NULL`s [S12].
- Cursor advances only after every page item is attempted; target writes are
  idempotent and may precede it. Synced rows carry `sync_source_id` and a
  namespaced `external_id`; `(owner, source, external_id)` stays the final guard.
- Counters are recomputed; `pending` is a subset of `created`.

## 2. Sync orchestration

`SyncScheduler` (tokio task), `SyncRunner`, provider ports from m2.1–m2.3, and
MySQL. Manual and scheduled triggers share one path: lease → run → fetch → write
→ advance cursor → release.

```mermaid
stateDiagram-v2
    [*] --> idle
    idle --> running: manual or due schedule
    running --> ok: all pages/items persisted
    running --> partial: item errors, cursor advanced
    running --> failed: auth/DB/provider failure, no progress
    running --> needs_reauth: 401/403
    running --> cancelled: shutdown
    failed --> running: retry after backoff
    needs_reauth --> idle: credentials revalidated
    ok --> running: next_sync_at
    partial --> running: next_sync_at
    idle --> disabled: user disables
    disabled --> idle: user enables
```

`ok`/`partial`/`failed` record the last outcome; scheduling uses `next_sync_at`,
which `needs_reauth` blocks until validation succeeds.

- Claim with one conditional update:
  `UPDATE sync_sources SET status='running', lease_owner=?, lease_until=NOW()+INTERVAL 15 MINUTE
  WHERE id=? AND enabled=1 AND deleted_at IS NULL
  AND status NOT IN ('needs_reauth','disabled')
  AND (lease_until IS NULL OR lease_until<NOW())`.
  Zero rows → `sync_already_running` (return active run id).
- Stale leases are reclaimed in the same transaction: close the old run as
  `lease_expired`, then create the new one. A 60 s heartbeat protects live runs.
- Global `Semaphore(2)`; per-provider `Semaphore(1)` (MP/Bitso) or `2` (wallets);
  per-source single-flight by lease.

Custom tokio + MySQL lease wins: explicit and restart-safe.
`tokio-cron-scheduler` persists only to PostgreSQL/NATS [S9], so it is at most a
timer; `apalis-mysql` is durable but duplicates the run model [S10], deferred.

| Failure | Action |
| --- | --- |
| Network, timeout, 5xx | Retry page 3× with exponential+jitter; then `partial`/`failed` |
| 429/quota | Honor `Retry-After`; no immediate retry; schedule next attempt |
| 401/403, revoked key | `needs_reauth`; stop retries; MP OAuth tokens last 180 days [S19] |
| Malformed item | Record item error, continue; run `partial` |
| DB/cursor failure | Abort run `failed`; cursor unchanged; retry page later |

Timeouts: 30 s/request, 15 min/run, 10 min report wait; backoff 1 m→6 h with
±20 % jitter; after 3 failures only schedule-level retries continue.

Backfill: `backfill_from` (MP ≤12 months, the search limit [S3]; Bitso available
ledger; wallets address birth date) in windows (MP reports ≤60 days [S2] with
7-day overlap; Bitso 30-day, 24 h overlap; wallets block ranges). Cursors are per
stream; overlap is idempotent. A crash resumes from the committed cursor.

## 3. Idempotency and dedup

`external_id` is provider-namespaced, account-scoped, ASCII and ≤255 chars:

| Provider | Stable identity | Pattern |
| --- | --- | --- |
| Mercado Pago payment | payment `id` | `mp:{user_id}:payment:{id}` |
| Mercado Pago report row | `SOURCE_ID`; else hash + occurrence | `mp:{user_id}:mov:{sha256}:{n}` |
| Bitso ledger | `eid` | `bitso:{fingerprint}:ledger:{eid}` |
| Bitso trade/funding/withdrawal | `tid`/`fid`/`wid` [S20][S21] | `bitso:{fingerprint}:trade:{tid}` |
| On-chain | chain + tx + log/vout + direction + address | `onchain:{chain}:{tx}:{log}:{dir}:{addr}` |

- Prefer a provider's immutable ID. Content-hash fallback includes calendar month
  and occurrence; collisions are caught by the unique key and matcher.
- Insert through a sync use case forcing `source`, `external_id`,
  `status=pending` and `sync_source_id`. A unique violation is a successful
  `duplicate` item.
- Re-sync never updates an existing financial row. Provider corrections become
  `provider_changed` review items; reconciliation (`m2.6`) adjusts. The m1.3 lock
  on financial fields is preserved.
- Soft-deleted rows keep the unique key, so re-sync does not resurrect them; a
  user delete is an explicit override.
- Partial imports are per item: failures don't block the cursor, retry via
  overlap/raw payload, and stay visible in `sync_items`.
- Same-source duplicates use the unique key. Cross-source duplicates become match
  suggestions (section 4), not unique-key conflicts.

## 4. Cross-source duplicates and internal transfers

`kind=duplicate` matches equal amount/currency, same direction, ±1 day and a
shared reference/merchant; source precedence (provider API > import > manual)
picks the canonical row.

Internal-transfer detection runs after each ingest window:

1. Candidates: owner rows in `[window−3d, window+3d]`, not deleted/matched,
   opposite direction.
2. Hard filters: same currency/asset; different custodians; fiat equal, crypto
   within fee tolerance.
3. Score: exact amount, day offset 0/±1/±2/±3, known custodian pair, matching tx
   hash/address, matching provider reference (SPEI key, `external_reference`,
   Bitso `wid`), description tokens. A reference match dominates.
4. Write `transaction_matches(kind=internal_transfer, status=suggested,
   confidence, rule_version, evidence)`. Threshold ≥0.80 suggested; 0.60–0.79
   low confidence; below 0.60 discarded.
5. User confirms/rejects; rejections prevent repeat suggestions. Auto-link only
   when reference, amount, currency and date are exact and custodians differ;
   everything else needs confirmation.

Convert the **debit** row to `type=transfer`, `custodian_id=from`,
`custodian_to_id=to`, `category_id=NULL`, `amount` = debit amount. Soft-delete the
credit row and set `canonical_transaction_id` to the transfer. The debit row keeps
its `external_id`, so re-sync hits it; the credit row keeps its soft-deleted row,
so it is never resurrected. A system-only `reclassify_as_transfer` bypasses the
m1.3 lock; users cannot call it. Transfers stay excluded from spending/income. A
row joins at most one confirmed match; multi-hop chains are approved one hop at a
time.

Reject same-sign, same-custodian, already-matched, out-of-window or cross-currency
pairs; leave cross-currency transfers pending.

## 5. Pending approval flow

Synced transactions land as `status=pending`; `category_id` may hold a
deterministic suggestion (owner's note→category history plus provider merchant
hints). The UI
labels it “Sugerida”; bulk approval may overwrite it.

- `GET /api/v1/transactions?status=pending` (additive filter) is the inbox:
  source, date, amount, note, custodian, suggested category.
- `POST /api/v1/transactions/bulk-confirm` accepts 1–500 ids plus optional
  `category_id`; owner-scoped, idempotent and audited. “Dismiss” soft-deletes so
  re-sync cannot recreate it.
- Financial fields stay locked; category and note remain editable (m1.3).
- **Dashboard decision (recommended):** exclude pending rows from income, real
  spending, surplus and P&L; show “N movimientos pendientes” and a preview total.
  Net worth uses balance snapshots. This needs m1.6 to filter
  `status='confirmed'`; the m1.3 “NULL category counts as spending” rule applies
  to confirmed rows only. Confirm with m1.6 before locking.
- Empty “Todo revisado”; partial “Quedan N por revisar”; per-source filters and
  “Aprobar todo lo visible”.

## 6. Secrets management (m2.11)

Threat model: DB/backup leak, app-server compromise, leaked env var, provider key
misuse, log leakage, insider access. Envelope encryption addresses DB/backup and
log leakage; it cannot defeat full app-server compromise.

- `SecretCipher` port. Per-source (per-user) random 32-byte DEK; encrypt config
  JSON with XChaCha20-Poly1305 (24-byte random nonce) and AAD =
  `owner_id|source_id|provider|secret_version|"sync_config"`. Store ciphertext,
  nonce, wrapped DEK, wrap nonce, `kek_id`, `secret_version`. XChaCha20-Poly1305
  is libsodium's recommended AEAD for random nonces and supports associated data
  [S13]; the RustCrypto implementation is audited [S14].
- KEK from `SPENDLY_MASTER_KEY`/`_ID` (+ `_PREVIOUS` for rotation); re-wrap DEKs
  to rotate the KEK, re-encrypt config to rotate a DEK. Zeroize plaintext.
- KMS adapter: `GenerateDataKey` returns a plaintext DEK plus a `CiphertextBlob`;
  store the blob, pass an encryption context, `Decrypt` in the worker [S15].
- Decrypt only in `SyncRunner`; responses expose a redacted summary, secret types
  have no `Debug`/`Serialize`, and provider errors are redacted.
- Disconnect deletes ciphertext/wrapped DEK/nonces, soft-deletes the source and
  keeps history. The user revokes the provider key; `needs_reauth` on 401/403;
  failed decrypt is `secret_error`.
- Failure modes: DB-only leak → ciphertext only; lost KEK → reconnect all;
  rotation accepts current+previous `kek_id`; KMS down → retryable sync failure.

**V2 decision:** ship the env-KEK adapter: it removes keys from DB/backups without
a network dependency or KMS cost on one EC2. Add KMS when the DB/app share a
trust boundary, multi-instance starts, or compliance requires it; this is a
deferral, not equivalence. `age` is pre-1.0/beta [S16] and file-oriented;
libsodium `secretbox` lacks AAD. Neither is chosen.

## 7. API and UX contract

All routes are `/api/v1`, authenticated owner, owner-scoped, snake_case,
problem+json. Credentials are accepted only on connect/rotate and never returned.

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/sync/sources` | Validate, store encrypted config; 201 |
| GET/PATCH/DELETE | `/sync/sources/{id}` | Health; edit label/interval/enabled; disconnect |
| POST | `/sync/sources/{id}/validate` | Re-run `whoami`/balance; clear `needs_reauth` |
| POST | `/sync/sources/{id}/rotate` | Replace credentials; validate, re-encrypt |
| POST | `/sync/sources/{id}/sync` | 202 `{run_id}`; 409 if running/reauth/disabled |
| GET | `/sync/sources/{id}/runs` | History, keyset cursor |
| GET | `/sync/runs/{id}` | Detail + item errors |
| GET/POST | `/sync/matches` | m2.5 inbox; confirm/reject via `/matches/{id}/...` |
| GET | `/transactions?status=pending` | Pending filter |
| POST | `/transactions/bulk-confirm` | Approve 1–500 + category |

Health is computed: disabled → disabled; needs_reauth → needs_reauth; running →
syncing; failures > 0 → error; partial run → partial; else connected. Return
`last_success_at`, `next_sync_at`, counts and `last_error.code`.

Codes: `sync_source_not_found` (404), `sync_credentials_invalid` (422),
`sync_needs_reauth` (409), `sync_already_running` (409),
`sync_provider_unavailable` (503), `sync_rate_limited`/`sync_busy` (429),
`sync_validation_failed` (422),
`sync_match_conflict` (409), `secret_error` (500), plus auth/`invalid_body`.

| State | UI |
| --- | --- |
| Disconnected | “Conectar”, provider instructions; no secret echo |
| Validating | Spinner; do not persist on failure |
| Connected | “Conectado”, last/next sync, “Sincronizar ahora” |
| Syncing | Progress/counts; trigger disabled |
| Partial | Amber “Sincronización parcial”, errors |
| Needs reauth | Red “Reconecta tu cuenta”; schedule paused |
| Error | Code/copy, retry, history |
| Disabled | “Reactivar”; data visible |
| Pending | Inbox, bulk approve/change category/dismiss |

Status must not rely on color alone; use text and `aria-live`. Spanish copy is
user-facing; identifiers stay English.

## 8. Observability and audit

Persist authoritative history in `sync_runs`/`sync_items`; emit structured
`tracing` events for `sync.source.connected|validated|rotated|disconnected`,
`sync.run.started|finished`, `sync.item.created|duplicate|error`,
`sync.match.suggested|confirmed|rejected`, `sync.auth.revoked`. Fields:
source/run/owner id, provider, trigger, duration, counts, error code, trace id.
Never log credentials, raw payloads, notes or amounts.

Metrics (when available): `sync_runs_total{provider,status}`,
`sync_items_total{provider,result}`, `sync_duration_seconds`,
`sync_errors_total{provider,code}`, `sync_due_sources`, `sync_reauth_sources`.
Until then derive them from `sync_runs`.

Alerts: 3 failures, `needs_reauth`, no success for 2× interval, 429/lockout, run
over timeout, stale lease, or pending inbox over a threshold. Deliver via
log-based alert or `/health/sync`. Retention: runs 180 days,
items 90, raw payload 30, logs 30; source config deleted on disconnect.

## 9. Rate limits and scheduling fairness

| Provider | Published limit | V2 budget |
| --- | --- | --- |
| Mercado Pago | 429 `usage_quota_exceeded` documented for Orders API (Jul 2026) [S5] | Adaptive: start 1 req/s/token; honor `Retry-After`; report poll 5→30 s |
| Bitso | 300 RPM private/account for verified users; 60 RPM public/IP; 1-min lockout, repeated lockouts can block 24 h [S6] | Token bucket 4 req/s (240/min) per account, burst 5; one in-flight request |
| Etherscan V2 free | 3 calls/s, 100,000/day [S7] | 2 req/s per key, daily budget guard, one address/chain per source |

Fairness: global semaphore 2; provider semaphore 1 (MP/Bitso) or 2 (wallets);
per-source single-flight; due queue ordered by `next_sync_at`; ±10 % scheduling
jitter; manual triggers share the same limiters. Back off on 429 and open a
per-provider circuit breaker after 5 consecutive failures (5 min), then half-open.
Never parallelize requests for one account. On one instance these are in-process
buckets; move budgets to a shared store before scaling out. V2 has one financial
owner per source; if multi-user quotas are added, keep a global per-provider
budget and a fair per-owner queue.

## 10. Testing strategy

| Layer | Approach |
| --- | --- |
| Unit | Provider-port fakes, external IDs, cursors, scoring, transitions, secret AAD/rotation |
| Contract | `wiremock`: auth/HMAC, pagination, report polling, 401/429/5xx, malformed JSON [S17]; sanitized fixtures |
| Integration | `#[sqlx::test]`: source CRUD, lease, per-item write, duplicate re-run, crash/resume, isolation |
| E2E | Backend + fake provider HTTP server + UI: connect → validate → sync → approve → reauth |
| Property | Same input → same ID; reordered identical rows preserve the ID multiset; cursor monotonic |
| Security | No secrets in responses/logs; wrong AAD fails; KEK rotation; disconnect irrecoverable |

Failure injection: timeout, 500, 429 with/without `Retry-After`, 401, truncated
page, duplicate page, schema drift, DB deadlock, crash after page write but before
cursor commit, expired lease, and concurrent triggers. Inject `Clock`, IDs and
seeded jitter; use `tokio::time::pause` for backoff/timeouts [S18]. CI never calls
providers; a manual sandbox smoke test is documented per provider.

BDD examples: given 3 pages, when synced, then counts match and the cursor
advances; given a second identical sync, then zero new target rows and `duplicate`
items; given a 401, then `needs_reauth` and no retry storm; given a crash after
page 2, then the next run resumes without duplicating pages 1–2; given pending
rows, then dashboards exclude them.

## 11. Phased delivery

**m2.4 must ship:** source identity, envelope, scheduling/lease; cursors, runs,
items, error details; `sync_source_id` on target tables; scheduler/runner with manual +
scheduled triggers, single-flight, concurrency, retries/timeouts, backfill,
incremental cursors and crash recovery; provider port for m2.1–m2.3; pending inbox
+ bulk approve; status/history API and UI states; env-KEK encryption, redaction,
audit and run metrics.

**m2.5 must ship:** candidate generation, confidence scoring, suggestion inbox,
confirm/reject, duplicate/internal-transfer representation, transfer
reclassification and false-positive telemetry.

**Defer:** MP/Bitso webhooks (polling suffices; webhooks add signature, replay and
a public endpoint) [S8]; full raw-payload retention for successful items;
aggregators; cross-currency transfers; auto-merge of all high-confidence matches;
multi-instance queue; KMS adapter; provider OAuth refresh; ML category
suggestions; real-time push.

Exit criteria: re-running any sync creates zero duplicate target rows; a 401
produces `needs_reauth` without retries; a crash mid-backfill resumes without gaps
or duplicates; pending rows never affect dashboards; no secret appears in API
responses or logs; 429/lockout handling never causes a retry storm.

## Open questions

1. **Mercado Pago personal accounts** — can one obtain a token and use the reports
   API, and how much history is exposed? Docs are seller-oriented; *unverified*
   (Topic 1).
2. **Bitso ledger permission** — “Place orders” includes trades/open orders [S11],
   but it is *unverified* whether `/v3/ledger` needs it. Test with a throwaway key
   before m2.2; the official page was 404 and the shape is from CCXT [S8a].
3. **Bitso account identity** — `/account_status` is WIP and no stable user id is
   documented; fallback is a hash of the API key id.
4. **Pending rows in dashboards** — exclude until confirmed is recommended; needs
   m1.6 sign-off because it changes the “NULL category counts as spending” rule.
5. **Auto-link threshold** — exact reference+amount+date is proposed; measure
   false positives first.
6. **On-chain coverage** — provider per network, reorgs and xpub are m2.3
   decisions; V2 should not promise all chains.
7. **Raw payload retention** — 30 days for failed items; privacy review may
   shorten it.
8. **KMS timing** — env KEK now; KMS with multi-instance or compliance.

## Sources

All accessed 2026-12-05.

| ID | Source |
| --- | --- |
| S2 | [Mercado Pago — Releases report (60-day max)](https://www.mercadopago.com.mx/developers/en/docs/checkout-api-payments/additional-content/reports/released-money/generate) |
| S3 | [Mercado Pago — Search payments (12 months)](https://www.mercadopago.com.mx/developers/en/reference/online-payments/subscriptions/search-payments/get) |
| S5 | [Mercado Pago — Changelog: 429](https://www.mercadopago.com.ar/developers/en/changelog?page=2) |
| S6 | [Bitso — Rate limits](https://docs.bitso.com/bitso-api/docs/general-concepts) |
| S7 | [Etherscan — Rate limits](https://docs.etherscan.io/rate-limits.md) |
| S8 | [Mercado Pago — Webhooks](https://www.mercadopago.com.br/developers/en/docs/your-integrations/notifications/webhooks) |
| S8a | [CCXT — Bitso ledger](https://docs.ccxt.com/docs/exchanges/bitso) |
| S9 | [tokio-cron-scheduler](https://crates.io/crates/tokio-cron-scheduler) |
| S10 | [apalis](https://docs.rs/apalis/latest/apalis/) |
| S11 | [Bitso — API credentials](https://docs.bitso.com/bitso-api/docs/2-generate-your-api-credentials) |
| S12 | [MySQL 8.4 — unique indexes/NULLs](https://dev.mysql.com/doc/refman/8.4/en/create-table.html) |
| S13 | [libsodium — XChaCha20-Poly1305](https://doc.libsodium.org/secret-key_cryptography/aead/chacha20-poly1305/xchacha20-poly1305_construction) |
| S14 | [RustCrypto — chacha20poly1305](https://docs.rs/chacha20poly1305/latest/chacha20poly1305/) |
| S15 | [AWS KMS — GenerateDataKey](https://docs.aws.amazon.com/kms/latest/APIReference/API_GenerateDataKey.html) |
| S16 | [age crate](https://docs.rs/age/latest/age/) |
| S17 | [wiremock](https://docs.rs/wiremock/latest/wiremock/) |
| S18 | [tokio::time::pause](https://docs.rs/tokio/latest/tokio/time/fn.pause.html) |
| S19 | [Mercado Pago — OAuth 180 days](https://www.mercadopago.com.br/developers/en/docs/security/oauth/creation) |
| S20 | [Bitso — Fundings](https://docs.bitso.com/bitso-payouts-funding/docs/fundings) |
| S21 | [Bitso — Withdrawals](https://docs.bitso.com/bitso-payouts-funding/docs/list-your-withdrawals) |
