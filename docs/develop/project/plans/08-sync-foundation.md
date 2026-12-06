# 08. Sync Foundation — Plan

Status: **planned** (2026-12-05)
Roadmap ref: `m2.4` (sync engine, part 1) + `m2.11` (secret management) —
`docs/develop/project/roadmap.md`
Sources of truth: `docs/develop/project/research/05-sync-engine.md` (design),
`research/00-overview-and-recommendations.md` (delivery order), `research/01…04`
(provider facts), `docs/develop/database/erd.md` (`sync_sources`, `sync_runs`,
`balance_snapshots`), `docs/development-standard.md` (§§1–8), `docs/auth.md`,
`docs/develop/project/plans/03-transactions.md` (writer contract), `07-imports.md`
(`TransactionWriter`/`InvestmentOpWriter`), `05-prices.md` (adapter/job
conventions).

> **Roadmap note (owner action):** this plan set splits `m2.4` into
> **08–foundation** (this plan: schema, contracts, secrets, scheduler, connect/
> status API) and **12–completion** (matching `m2.5`, pending inbox, dashboard).
> Wave order is 08 → {09, 10, 11} → 12. Update `roadmap.md` wording when this
> plan set is accepted; this plan does not edit the roadmap.

## Goal

Deliver the **substrate every V2 integration runs on**, before any provider
adapter exists: the sync schema (`0009`), the frozen `SyncSource` port and
normalized item contracts, envelope encryption for per-user provider secrets
(`m2.11`), the run orchestrator (lease, cursor, retries, backoff, single-flight),
and the owner-scoped connect/status/run API + audit. After this plan, adding
Mercado Pago (09), Bitso (10) or on-chain wallets (11) means writing **one
adapter + one connect flow**, with zero schema and zero engine changes.

## Scope

- Use cases: **UC-13** (sync now / scheduled sync infrastructure), **UC-41**
  (secret management), and the shared substrate of UC-10/11/12.
- In scope:
  - `0009_sync_foundation.sql`: `sync_sources` (extended), `sync_runs`,
    `sync_items`, `source_addresses`, and `sync_source_id` on
    `transactions`/`investment_ops`.
  - **Frozen contracts** (below): `SyncSource` port, `NormalizedItem`,
    cursor rules, `external_id` namespacing, secret envelope, API surface,
    problem codes, audit event names.
  - Secrets: per-source DEK envelope encryption (XChaCha20-Poly1305), env KEK
    (`SPENDLY_MASTER_KEY[_ID][_PREVIOUS]`), AAD binding, zeroize, redaction.
    Decrypt only in the sync runner. KMS adapter deferred and constrained: the
    AWS Academy Learner Lab cannot host long-lived KMS/Secrets Manager keys, so
    **env KEK is the locked V2 path** (see Secrets).
  - Orchestrator: due-source tick (extends the `shared/jobs.rs` placeholder),
    MySQL lease with heartbeat + stale reclaim, per-provider semaphores,
    request/run timeouts, retry/backoff with jitter, 401/403 → `needs_reauth`,
    cursor persistence after every batch.
  - Ingest path: normalized items → shared write ports → `status='pending'`
    rows with `sync_source_id`; idempotent via
    `UNIQUE(owner_id, source, external_id)`; re-sync never updates a financial
    row; provider corrections become `provider_changed` review items (reported
    as item errors; user action deferred to 12).
  - HTTP API: connect/validate/rotate/disconnect sources, manual sync trigger,
    run + item history, own-address registry CRUD. `deny_unknown_fields`
    everywhere; credentials accepted only on connect/rotate, never returned.
  - Frontend slice: `features/sync/**` API adapter + MSW mocks + types only
    (pages/shells are 12's).
- Out of scope / deferred:
  - Provider adapters and their connect flows (09/10/11); category/custodian
    suggestion UX, matching, inbox UI, dashboards delta (12); reconciliation
    (m2.6); webhooks (polling only in V2); raw-payload retention for successful
    items; KMS adapter (not viable on the AWS Academy Learner Lab — env KEK is
    the locked path); multi-instance queue; MP/Bitso token refresh is
    adapter-owned (09) but the rotate endpoint lands here.

## Dependencies

- **Requires:** m1.1 auth (`AuthUser`, owner scoping), m1.2 catalogs
  (`categories`, `custodians` — global, read-only here), m1.3/m1.4 write ports
  from 07 (`TransactionWriter`, `InvestmentOpWriter`), `balance_snapshots`
  from 0005 (`source='api'` already allowed), `reqwest`/rustls from 05,
  `shared/error.rs` `AppError` + `ServiceUnavailable` from 05.
- **Enables:** 09/10/11 adapters (Wave B) and 12 (Wave C). Nothing else may add
  `sync_*` tables or touch the contracts below without amending this plan.

## Execution model (sub-agent oriented)

- **Wave A:** this plan, one executor, atomic commits per task.
- **Wave B:** 09/10/11 run as **three parallel executors**. They own exactly
  `apps/backend/src/features/<module>/**`,
  `apps/backend/tests/features/<module>/**`, and
  `apps/frontend/src/features/connections/<module>/**`. They must not edit
  `shared/**`, `main.rs`, `Cargo.toml`, migrations, or any other feature — all
  shared-surface work goes through their plan's *Merge-agent additions*
  section, applied by the merge agent.
- **Wave C:** 12 owns matching, inbox, dashboard pages, admin views, and the
  only remaining migrations (`0010_matching.sql`).
- Contracts below are **frozen**: an adapter plan that needs a change files it
  as an open question against this plan; the 08 owner amends 08 first.

## Design

### Domain (`features/sync/domain/`)

Files: `source.rs`, `item.rs`, `error.rs`, `ports.rs`, `mod.rs`.

```text
Provider      = MercadoPago | Bitso | Onchain        // mercadopago | bitso | onchain
AuthKind      = OAuth | ApiKey | PublicAddress       // oauth | api_key | public_address
SourceStatus  = Idle | Running | Ok | Partial | Failed | NeedsReauth | Disabled
// Enum values mirror the DB CHECKs exactly (standard §5). New providers/ networks
// require a migration — the DB is the source of truth.

SourceConfig  // the DEK-encrypted JSON payload; opaque to the engine
  = OAuth { access_token, refresh_token, expires_at? }
  | ApiKey { key, secret }
  | Wallet { address, xpub? }        // xpub is privacy-sensitive → encrypted

SourceCredentials { provider: Provider, config: SourceConfig }  // no Debug/Serialize

NormalizedItem {
    provider_item_id: String,          // ≤191, provider-stable
    external_id: String,               // namespaced, ≤255 (table below)
    kind: NormalizedItemKind,          // transaction | investment_op | balance
    date: NaiveDate,                   // user-local calendar date (UTC-6 fixed)
    payload: NormalizedPayload,
}

NormalizedPayload =
  | Transaction { txn_type: TxnKind, money: Money, note: Option<String>,
                 category_hint: Option<String>, custodian_from_hint: Option<String>,
                 custodian_to_hint: Option<String>, external_reference: Option<String> }
  | InvestmentOp { op_kind: OpKind, asset_symbol_hint: String, quantity: Decimal,
                   fiat_amount: Option<Money>, price_usd: Option<Money>,
                   fee: Option<Money>, custodian_hint: Option<String>,
                   custodian_to_hint: Option<String>, external_reference: Option<String> }
  | Balance { custodian_hint: String, asset_symbol_hint: String, quantity: Decimal }

FetchBatch { items: Vec<NormalizedItem>, next_cursor: Option<CursorJson> }  // JSON, ≤8 KiB

SyncSourceError = CredentialsInvalid | ProviderUnavailable | RateLimited
                | Unauthorized        // → needs_reauth
                | InvalidResponse | UnsupportedItem(String)
```

**Ports (async_trait, defined in `domain/ports.rs`):**

```rust
#[async_trait]
pub trait SyncSource: Send + Sync {
    fn provider(&self) -> Provider;
    fn auth_kind(&self) -> AuthKind;
    /// Probe credentials; return the stable, non-secret account reference (≤191).
    async fn validate(&self, creds: &SourceCredentials)
        -> Result<AccountIdentity, SyncSourceError>;
    /// One page of one stream. `cursor = None` starts the initial/backfill pass.
    /// Adapters own the cursor shape (JSON object) and may return an empty batch
    /// with a non-null cursor (e.g. "balances not due yet"). They must convert
    /// provider timestamps to the user's local calendar date (UTC-6 fixed).
    async fn fetch(&self, creds: &SourceCredentials, cursor: Option<&CursorJson>)
        -> Result<FetchBatch, SyncSourceError>;
}

pub trait SecretCipher: Send + Sync {           // m2.11
    fn encrypt(&self, owner: Uuid, source: Uuid, provider: Provider,
               config: &SourceConfig) -> Result<StoredSecret, SecretError>;
    fn decrypt(&self, owner: Uuid, source: Uuid, provider: Provider,
               stored: &StoredSecret) -> Result<SourceConfig, SecretError>;
}

pub trait SyncRepository: Send + Sync { /* sources, runs, items, addresses, lease */ }
pub trait Clock: Send + Sync { /* deterministic time */ }
pub trait AuditSink: Send + Sync { /* structured events below */ }
```

`AccountIdentity { provider_account_ref: String }`; the engine computes
`account_fingerprint = sha256(provider_account_ref)` hex (CHAR(64)) — uniform,
never adapter-specific. Cursors are `serde_json::Value` objects stored verbatim
in `sync_sources.cursor_json` and handed back to the adapter untouched.

**`external_id` namespacing (frozen):**

| Provider item | Stable identity | Pattern |
| --- | --- | --- |
| Mercado Pago payment | payment `id` | `mp:{user_ref}:payment:{id}` |
| Mercado Pago report row | `SOURCE_ID` | `mp:{user_ref}:mov:{SOURCE_ID}` |
| Bitso ledger entry | `eid` | `bitso:{account_ref}:ledger:{eid}` |
| Bitso trade/funding/withdrawal | `tid`/`fid`/`wid` | `bitso:{account_ref}:trade|funding|withdrawal:{id}` |
| On-chain activity | chain + tx + log/vout + direction + address | `onchain:{network}:{txhash}:{log_or_vout}:{dir}:{addr}` |

Content-hash fallback (`{sha256 of canonical row fields}` + occurrence `:{n}`)
only when the provider has no stable id; calendar month is part of the hash
input. Collisions surface as the unique key, not silent loss.

**Hint resolution (application, not adapter):** `category_hint` /
`custodian_*_hint` resolve case- and accent-insensitively against the global
`categories`/`custodians` catalogs. Unresolved category → `category_id = NULL`
(the locked m1.3 rule applies once confirmed). Unresolved custodian → the item
is an **error** (`custodian_missing`); the run is `partial` and the source's
`last_error_code` points at it (super_admin fixes the catalog; re-sync
succeeds).

### Application (`features/sync/application/`)

Files: `service.rs` (use cases), `ingest.rs` (writer), `runner.rs`, `scheduler.rs`,
`mod.rs`. Ports: `SyncRepository`, `SyncSource` (per provider, registered in a
`ProviderRegistry`), `SecretCipher`, `Clock`, `AuditSink`, plus the shared
`TransactionWriter`/`InvestmentOpWriter` from 07.

Use cases:

- `connect(owner, ConnectSource) -> Source` — per-auth-kind validation (adapter
  `validate`), compute fingerprint, encrypt config via `SecretCipher`, insert
  (unique active row), set `next_sync_at = now`, audit `sync.source.connected`.
  Duplicate fingerprint → `sync_validation_failed` (409 conflict detail).
- `validate(owner, id)` — re-run probe; clears `needs_reauth` on success.
- `rotate(owner, id, credentials)` — replace config, bump `secret_version`,
  re-encrypt (m2.11); audit `sync.source.rotated`.
- `disconnect(owner, id)` — overwrite ciphertext/wrapped DEK/nonces with
  random bytes, soft-delete the source, keep runs/items; audit
  `sync.source.disconnected`.
- `trigger(owner, id) -> RunId` — claim lease synchronously (single conditional
  UPDATE), create the `running` run, spawn the runner, return `202 {run_id}`;
  claim failure → `409 sync_already_running` with the active run id.
- `run_due(scheduler tick)` — due sources
  (`enabled=1 AND status NOT IN ('running','needs_reauth','disabled')
  AND (lease free) AND (next_sync_at IS NULL OR next_sync_at <= now)`) ordered
  by `next_sync_at`, per-provider and global semaphores (below).
- `list_sources/list_runs/list_items/get_run` — owner-scoped reads; health is
  computed (below), secrets never rendered.

**Runner (one run, one source, one transaction of work at a time):**

1. Load source; decrypt config (`SecretCipher`); decrypt failure →
   `failed` + `secret_error`, do not retry inside the run.
2. Loop `fetch(creds, cursor)` → for each item: `ingest(item)` → `sync_items`
   row (`created | duplicate | error`, target ids when created) + counters.
   Cursor advances **after every item of the batch is attempted**; cursor and
   counters are persisted after each batch (crash-safe resume).
3. `next_cursor = None` → run finishes `ok` (or `partial` if item errors).
4. Set `last_success_at` on `ok`/`partial`; reset `consecutive_failures`;
   schedule `next_sync_at = now + interval ± 10%` jitter.
5. Failure mapping: 401/403 → status `needs_reauth`, `next_sync_at = NULL`,
   no retry storm; 429 → honor adapter-provided `retry_after`, one schedule-level
   retry; 5xx/timeout → 3 in-run page retries (exp + jitter) then `partial`/
   `failed`; DB error → abort `failed`, cursor unchanged.
   `consecutive_failures` ≥ 3 → backoff `min(6 h, 1 m · 2ⁿ) ± 10%`.
6. Heartbeat: renew `lease_until` every 60 s while running. Stale lease: the
   claimer closes the orphan `running` run as `cancelled`
   (`error_code = 'lease_expired'`) and takes over. Run deadline 15 min →
   `failed('run_timeout')`.

**Ingest (`ingest.rs`):** map `NormalizedItem` → 07's shared write ports with
`source = provider`, `external_id` as given, **`status = 'pending'`**,
`sync_source_id` set; transfer rules re-validated by m1.3's domain (the writer
path enforces them). Unique violation → item result `duplicate` (success, not
failure). An existing row is never updated; a changed provider row becomes item
result `error('provider_changed')` (review in 12). Balance items upsert into
`balance_snapshots` (`source = 'api'`, per m1.4 uniqueness) — idempotent by
`(owner, date, custodian, asset)`.

**Concurrency (locked):** global `Semaphore(2)`; per-provider: `mercadopago` 1,
`bitso` 1, `onchain` 2. Never two in-flight provider requests for one account.
Timeouts: 30 s per provider request (adapter-owned), 15 min per run, backoff
per §Design. On one instance these are in-process; scaling out requires moving
budgets to shared storage (documented, deferred).

**Scheduler:** replaces the placeholder in `shared/jobs.rs` (merge agent):
tick every 60 s, claim up to `global` slots, spawn runners. Provider default
`interval_seconds`: `mercadopago` 86400, `bitso` 900, `onchain` 3600 (history
frequency is adapter cursor policy). `0` disables scheduling for the source.

### Secrets (`shared/secrets.rs` — merge-agent file; port consumed here)

- KEK from env: `SPENDLY_MASTER_KEY` (32 bytes, base64 or hex),
  `SPENDLY_MASTER_KEY_ID` (default `env-1`), optional
  `SPENDLY_MASTER_KEY_PREVIOUS` (rotation window: decrypt accepts either
  `kek_id`; re-wrap on next rotate).
- Envelope: random 32-byte DEK per source. `wrapped_dek = XChaCha20-Poly1305(
  KEK, wrap_nonce, aad = kek_id)`; `encrypted_config = XChaCha20-Poly1305(DEK,
  config_nonce, aad = "{owner}|{source}|{provider}|{secret_version}|sync_config")`.
  All blobs carry a `v1` version prefix; stored in the `sync_sources` columns.
- `SourceConfig` and `StoredSecret` have **no `Debug`/`Serialize`**; plaintexts
  are zeroized on drop. Provider HTTP errors are sanitized (no keys/URLs) before
  crossing layers; logs never contain credentials, notes or amounts.
- Boot: if any enabled source exists and the KEK is missing/invalid → startup
  logs `secret_error`, the scheduler no-ops and connect/rotate return `500
  secret_error` (fail closed for sync only; the rest of the app is unaffected).
- Rotation UX (re-encrypt all sources to a new KEK) is a maintenance command,
  deferred; the `rotate` endpoint re-encrypts **one** source with a fresh DEK.
- **Deployment constraint (locked):** the runtime AWS account is an
  **AWS Academy Learner Lab**. KMS and Secrets Manager appear on the Learner
  Lab allow-list, but they are **not dependable dependencies here**: IAM is
  `LabRole`-only (no users/roles/key policies), console/session credentials
  rotate every ~4 h, the allow-list "varies by course and lab template", and
  the lab has a class end date — no long-lived customer-managed key survives
  the lifecycle reliably. The env-KEK path (`.env.test`/`.env.prod`, §8.4 and
  `docs/provision.md` §9) is therefore the **only** supported V2 path. A KMS
  adapter behind the `SecretCipher` port is deferred until a real AWS account
  exists; it is a port seam, not a plan dependency.

## Data model

### `apps/backend/migrations/0009_sync_foundation.sql`

One file, one coordinated change for one module (same precedent as
`0004`/`0006`): creates the sync schema set and adds the two target columns.
Pre-production; no backfill; developers reset their dev DB. Forward-only.

```sql
create table sync_sources (
  id                  binary(16) primary key,
  owner_id            binary(16) not null,
  provider            varchar(20)  not null,
  label               varchar(100) not null,
  provider_account_ref varchar(191) null,
  account_fingerprint char(64)     not null,
  network             varchar(32)  null,
  address             varchar(255) null,
  cursor_json         text         null,
  kek_id              varchar(64)  not null,
  secret_version      int          not null default 1,
  wrapped_dek         varbinary(256)  not null,
  wrap_nonce          binary(24)      not null,
  config_nonce        binary(24)      not null,
  encrypted_config    varbinary(4096) not null,
  enabled             tinyint(1)   not null default 1,
  status              varchar(20)  not null default 'idle',
  interval_seconds    int          not null default 21600,
  next_sync_at        timestamp    null,
  last_success_at     timestamp    null,
  last_error_code     varchar(64)  null,
  consecutive_failures int         not null default 0,
  backfill_from       date         null,
  lease_owner         varchar(128) null,
  lease_until         timestamp    null,
  created_at          timestamp not null default current_timestamp,
  updated_at          timestamp not null default current_timestamp
                      on update current_timestamp,
  deleted_at          timestamp null,
  constraint sync_sources_owner_fk foreign key (owner_id)
    references users (id) on delete cascade,
  constraint sync_sources_provider_check
    check (provider in ('mercadopago','bitso','onchain')),
  constraint sync_sources_status_check check (status in
    ('idle','running','ok','partial','failed','needs_reauth','disabled')),
  constraint sync_sources_interval_check check (interval_seconds >= 0),
  constraint sync_sources_fingerprint_check check (char_length(account_fingerprint) = 64),
  active_key tinyint generated always as (if(deleted_at is null, 1, null)) stored,
  constraint sync_sources_account_uq
    unique (owner_id, provider, account_fingerprint, active_key),
  index sync_sources_due_idx (enabled, status, next_sync_at),
  index sync_sources_owner_idx (owner_id, provider, deleted_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table sync_runs (
  id          binary(16) primary key,
  source_id   binary(16) not null,
  owner_id    binary(16) not null,
  trigger_kind varchar(16) not null,          -- manual | scheduled | boot
  status      varchar(16) not null,           -- running | ok | partial | failed | cancelled
  attempt     smallint    not null default 1,
  started_at  timestamp   not null,
  finished_at timestamp   null,
  items_new        int not null default 0,
  items_duplicate  int not null default 0,
  items_error      int not null default 0,
  items_skipped    int not null default 0,
  error_code   varchar(64)  null,
  error_detail varchar(500) null,
  trace_id     varchar(64)  null,
  constraint sync_runs_source_fk foreign key (source_id)
    references sync_sources (id) on delete cascade,
  constraint sync_runs_owner_fk foreign key (owner_id)
    references users (id) on delete cascade,
  constraint sync_runs_trigger_check
    check (trigger_kind in ('manual','scheduled','boot')),
  constraint sync_runs_status_check
    check (status in ('running','ok','partial','failed','cancelled')),
  active_source_id binary(16) generated always as
    (case when status = 'running' then source_id else null end) stored,
  constraint sync_runs_one_running_uq unique (active_source_id),
  index sync_runs_source_started_idx (source_id, started_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table sync_items (
  id            binary(16) primary key,
  run_id        binary(16) not null,
  source_id     binary(16) not null,
  owner_id      binary(16) not null,
  provider_item_id varchar(191) not null,
  external_id   varchar(255) not null,
  kind          varchar(20) not null,           -- transaction | investment_op | balance
  result        varchar(20) not null,           -- created | duplicate | error | skipped
  error_code    varchar(64)  null,
  error_detail  varchar(500) null,
  raw_payload   json        null,               -- only when result = 'error'; 30-day expiry
  raw_expires_at timestamp null,
  target_transaction_id   binary(16) null,
  target_investment_op_id binary(16) null,
  created_at    timestamp not null default current_timestamp,
  constraint sync_items_run_fk foreign key (run_id)
    references sync_runs (id) on delete cascade,
  constraint sync_items_source_fk foreign key (source_id)
    references sync_sources (id) on delete cascade,
  constraint sync_items_owner_fk foreign key (owner_id)
    references users (id) on delete cascade,
  constraint sync_items_target_txn_fk foreign key (target_transaction_id)
    references transactions (id) on delete set null,
  constraint sync_items_target_op_fk foreign key (target_investment_op_id)
    references investment_ops (id) on delete set null,
  constraint sync_items_kind_check
    check (kind in ('transaction','investment_op','balance')),
  constraint sync_items_result_check
    check (result in ('created','duplicate','error','skipped')),
  constraint sync_items_uq unique (run_id, provider_item_id, kind),
  index sync_items_source_created_idx (source_id, created_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table source_addresses (                   -- own-address registry (11 connects, 12 matches)
  id        binary(16) primary key,
  owner_id  binary(16) not null,
  network   varchar(32)  not null,
  address   varchar(255) not null,
  label     varchar(100) null,
  source_id binary(16) null,
  constraint source_addresses_owner_fk foreign key (owner_id)
    references users (id) on delete cascade,
  constraint source_addresses_source_fk foreign key (source_id)
    references sync_sources (id) on delete set null,
  constraint source_addresses_network_check
    check (network in ('eth','btc','tron')),
  constraint source_addresses_uq unique (owner_id, network, address)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

alter table transactions
  add column sync_source_id binary(16) null after external_id,
  add constraint transactions_sync_source_fk foreign key (sync_source_id)
    references sync_sources (id) on delete set null,
  add index transactions_owner_sync_source_idx (owner_id, sync_source_id, date);

alter table investment_ops
  add column sync_source_id binary(16) null after external_id,
  add constraint investment_ops_sync_source_fk foreign key (sync_source_id)
    references sync_sources (id) on delete set null,
  add index investment_ops_owner_sync_source_idx (owner_id, sync_source_id, date);
```

Invariants: one active source per `(owner, provider, fingerprint)`; at most one
`running` run per source (generated-column unique key + lease); cursor advances
only after a batch's items are attempted; `sync_source_id` is `SET NULL` on
source deletion (history survives disconnect).

## API

All routes `/api/v1`, authenticated **owner** (owner-scoped reads and writes;
`super_admin` has no cross-owner access). JSON snake_case; timestamps RFC 3339
UTC; dates `YYYY-MM-DD`. `deny_unknown_fields` on every DTO.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/sync/sources` | auth | connect; body `{ provider, label, interval_seconds?, credentials: <adapter-defined> }`; validates, encrypts, 201 `SourceResponse` |
| GET | `/api/v1/sync/sources` | auth | list with computed health |
| GET | `/api/v1/sync/sources/{id}` | auth | detail (no secrets) |
| PATCH | `/api/v1/sync/sources/{id}` | auth | `{ label?, interval_seconds? (≥300, 0 = off), enabled? }` |
| DELETE | `/api/v1/sync/sources/{id}` | auth | disconnect; 204; secrets overwritten |
| POST | `/api/v1/sync/sources/{id}/validate` | auth | re-probe; clears `needs_reauth` on success |
| POST | `/api/v1/sync/sources/{id}/rotate` | auth | replace credentials; 200 |
| POST | `/api/v1/sync/sources/{id}/sync` | auth | manual run; `202 {run_id}`; `409 sync_already_running` |
| GET | `/api/v1/sync/sources/{id}/runs` | auth | page/limit (default 50, max 100), `started_at DESC, id DESC` |
| GET | `/api/v1/sync/runs/{id}` | auth | run + counters |
| GET | `/api/v1/sync/runs/{id}/items` | auth | page/limit; filter `result` |
| GET/POST/DELETE | `/api/v1/sync/addresses` | auth | own-address registry (`network`,`address`,`label`) |

`credentials` inside the connect body is **adapter-defined** and documented by
09/10/11 (OAuth code or key/secret or address); 08 validates only the envelope.
Reserved route namespace for adapters: `/api/v1/sync/{provider}/**` (09 uses
`/sync/mercadopago/authorize|callback`).

Computed health: `disabled` → disabled; `needs_reauth` → needs_reauth;
`running` → syncing; `consecutive_failures > 0` → error; last run `partial` →
partial; else `connected`. Responses include `last_success_at`, `next_sync_at`,
counters and `last_error.code`.

Stable problem codes: `sync_source_not_found` (404), `sync_credentials_invalid`
(422), `sync_validation_failed` (422), `sync_needs_reauth` (409),
`sync_already_running` (409), `sync_provider_unavailable` (503),
`sync_rate_limited` (429), `secret_error` (500), plus the shared
`invalid_body`/`validation_error`/`forbidden`/`token_*` set.

## Security

- **Owner scoping on every read/write** (`owner_id = ?`), including runs and
  items via their source; foreign ids → 404 (no existence oracle).
- **Secrets at rest (m2.11):** envelope encryption as designed; ciphertext-only
  in DB/backups; decrypt only inside the runner/connect/rotate paths; no
  `Debug`/`Serialize` on secret types; keys never logged, never in URLs or
  problem details; provider errors sanitized.
- `.env` additions documented in `.env.example` only
  (`SPENDLY_MASTER_KEY`, `SPENDLY_MASTER_KEY_ID`, `SPENDLY_MASTER_KEY_PREVIOUS`).
- **No mass assignment:** provider, status, fingerprint, cursors, lease,
  counters are server-owned; PATCH whitelists label/interval/enabled only.
- **Audit events (frozen):** `sync.source.connected|validated|rotated|
  disconnected`, `sync.run.started|finished`, `sync.item.created|duplicate|
  error` (actor, source/run id, provider, result, counts, error code, trace id).
  12 adds `sync.match.*`. Never log credentials, raw payloads, notes, amounts.
- Rate limiting: manual triggers share the global mutation limiter; scheduler
  fairness per §Design. Read-only app posture per standard §8.4: sync only
  reads from providers.
- SQL is compile-time checked (`query!`/`query_as!`); the lease claim and the
  due-source query are static SQL; no `QueryBuilder` needed.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/sync/{unit,integration}` wired from
`tests/features.rs`, using a **fake `SyncSource`** and a fixed `Clock`; contract
tests for the cipher need no I/O.

### Unit (domain/application)

- given a fake source returning 3 pages, when the runner executes, then items
  are ingested, counters match, and the cursor persisted after each batch is
  the last returned cursor.
- given the same batch synced twice, when the second run ends, then
  `items_duplicate` counts every item and zero target rows were updated.
- given a page whose cursor was persisted, when the runner crashes and restarts,
  then the next run resumes from that cursor with no gaps/duplicates.
- given a 401, when fetching, then status is `needs_reauth`, `next_sync_at`
  is NULL and no retry storm occurs.
- given a 429 with `Retry-After`, when fetching, then no immediate retry and
  the schedule honors it.
- given `consecutive_failures = 3`, when scheduling, then backoff is
  `min(6 h, 1 m·2ⁿ) ± 10%` (Clock/jitter injected).
- given two concurrent triggers for one source, then exactly one run is created
  (`sync_already_running` for the loser) and one `running` row exists.
- given a stale `lease_until`, when a new run claims, then the orphan run is
  closed `cancelled('lease_expired')` and the claim succeeds.
- given item hints, when ingested, then unresolved category → NULL category and
  unresolved custodian → item error `custodian_missing` (run partial).
- given an existing transaction with the same `(owner, source, external_id)`,
  when the provider row differs, then item error `provider_changed` and no
  financial field changes.
- given `SecretCipher`, when encrypt→decrypt round-trips, then config matches;
  wrong AAD/owner/source fails; `kek_id` from `_PREVIOUS` decrypts; blobs carry
  `v1`.
- given `SourceConfig`/`StoredSecret`, when formatted with `Debug`, then no
  secret material appears.

### Integration (`#[sqlx::test]`)

- given 0009 applied, when a source connects, then the row persists with
  owner id, fingerprint, encrypted columns and `next_sync_at = now`; a second
  active row with the same fingerprint → 409.
- given a soft-deleted source, when the same fingerprint reconnects, then a new
  active row is allowed (history retained).
- given a run, when a page item creates a transaction, then the row has
  `source`, `external_id`, `status='pending'`, `sync_source_id`, and a
  `sync_items` row links `target_transaction_id`.
- given a manual trigger, then `202 {run_id}` and the run transitions
  running → ok/partial/failed with counters; runs list is keyset-ordered.
- given DELETE on a source, then ciphertext columns are randomized (not
  decryptable), `deleted_at` is set and runs/items remain.
- given `transactions`/`investment_ops`, then `sync_source_id` exists with the
  documented indexes; balance items upsert `balance_snapshots(source='api')`.
- given unknown/extra JSON fields on any endpoint, then `invalid_body`.
- given a foreign owner, then 404 on get/rotate/trigger and no leak in list.

## Tasks

- [ ] BDD tests first (unit + integration skeletons above)
- [ ] `0009_sync_foundation.sql`; `cargo sqlx prepare --workspace`; commit `.sqlx/`
- [ ] Merge-agent: `shared/secrets.rs` + config/env additions (`SPENDLY_MASTER_KEY*`)
- [ ] Domain: enums, `NormalizedItem`, cursor JSON contract, `SyncSourceError`,
      ports (`SyncSource`, `SecretCipher`, `SyncRepository`, `Clock`, `AuditSink`)
- [ ] Application: connect/validate/rotate/disconnect/trigger/list use cases,
      `IngestWriter` (pending rows via 07 ports), `Runner` (lease, heartbeat,
      cursor persistence, failure mapping), `Scheduler` (due query, semaphores,
      backoff/jitter)
- [ ] Persistence adapter: sources/runs/items/addresses + claim-lease static SQL
- [ ] HTTP: DTOs (`deny_unknown_fields`, `JsonBody<T>`), handlers, router,
      `From<SyncError> for AppError`, route namespace reservation
- [ ] Merge-agent: `shared/{state,router,jobs}.rs` wiring, `main.rs` build,
      `Cargo.toml` (`chacha20poly1305`, `zeroize`; `wiremock` dev-dep),
      `.env.example`
- [ ] Unit + integration green; `cargo fmt/clippy/test` gates; `SQLX_OFFLINE=true cargo check`
- [ ] Frontend slice: `features/sync/**` API adapter + MSW mocks + types
      (sources/runs/items shapes); no pages

## Acceptance criteria

- `0009` applies cleanly from an empty DB after `0008`; all five tables/columns
  exist with the documented CHECKs/FKs/indexes; `.sqlx/` committed and offline
  check passes.
- The `SyncSource` port, `NormalizedItem`, cursor rules, `external_id` table,
  secret envelope, API routes and problem codes are **frozen** and match this
  document; 09/10/11 compile against them without editing them.
- Secrets are encrypted at rest with per-source DEKs, decrypt only in the
  runner, never appear in logs/responses, and disconnect destroys them;
  wrong-AAD and previous-KEK cases behave as specified.
- A fake-provider run is crash-safe: cursor resumes without gaps or
  duplicates; re-running any sync creates zero duplicate target rows; 401 →
  `needs_reauth` without retries; 429 honors `Retry-After`; stale leases are
  reclaimed exactly once.
- Synced rows are `pending`, carry `source`/`external_id`/`sync_source_id`,
  and are never updated by re-sync; unresolved hints behave as specified.
- All endpoints are owner-scoped; unknown fields rejected; audit events emitted
  per the frozen list; `cargo fmt --check`, `clippy -D warnings`,
  `cargo test --workspace` green.
- Frontend `features/sync` adapter + MSW mocks compile (no pages yet).

## Merge-agent additions (parallel agents must not edit these)

- `apps/backend/src/features/mod.rs`: `pub mod sync;`.
- `apps/backend/src/shared/secrets.rs` + `shared/mod.rs` (`pub mod secrets;`):
  env-KEK `SecretCipher` implementation and `StoredSecret`.
- `apps/backend/src/shared/config.rs`: `spendly_master_key`, `spendly_master_key_id`,
  `spendly_master_key_previous` (redacted `Debug`), `sync_tick_seconds`.
- `apps/backend/src/shared/state.rs`: `pub sync: Arc<SyncService>`.
- `apps/backend/src/shared/router.rs`: merge `features::sync::adapters::http::router()`.
- `apps/backend/src/shared/jobs.rs`: replace the placeholder tick with the sync
  scheduler spawn (prices job untouched).
- `apps/backend/src/main.rs`: build the service and inject into `AppState`.
- `apps/backend/Cargo.toml` + workspace `Cargo.toml`: `chacha20poly1305`,
  `zeroize` (runtime); `wiremock` (dev-dependency; may already exist from 05).
- Additive extension of the 07 shared write-port input structs: optional
  `status` (default `confirmed` for import callers, `pending` for sync) — the
  only permitted touch of `shared/application/ports/**`, kept additive.
- `.env.example`: the three master-key variables + sync tick note.
- Frontend shared: none beyond what already exists (api client, MSW server);
  nav/routes arrive in 12.

## Open questions

1. **Write-port status parameter** — the additive `status` field on the 07
   input structs is the chosen mechanism; if 07's structs are closed, fall back
   to a sync-owned writer that delegates validation to the transactions/investments
   domain functions. Decide at execution start (default: additive field).
2. **KEK rotation command** — re-wrap-all maintenance command is deferred;
   rotation via `_PREVIOUS` decrypt window is supported. Confirm acceptable.
3. **Raw payload retention** — errors only, 30-day `raw_expires_at`; confirm
   privacy review is satisfied.
4. **Provider registry shape** — adapters self-register at boot; no config
   beyond env. Confirm.
5. **Custodian auto-creation** — explicitly rejected (global catalog is
   super_admin-owned); `custodian_missing` is the surfaced error. Confirm.
