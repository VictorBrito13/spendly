# 12. Sync Completion & Matching — Plan

Status: **planned** (2026-12-05)
Roadmap ref: `m2.4` part 2 (completion: pending inbox, dashboards delta,
observability) + `m2.5` (duplicates & internal transfers) — `docs/develop/project/roadmap.md`
Sources of truth: `docs/develop/project/research/05-sync-engine.md` (§4
matching, §5 pending flow, §7 API/UX states, §8 observability, §11 delivery)
and `research/00-overview-and-recommendations.md` (decisions 2/7/8: source
precedence API > import > manual, pending semantics, suggestions +
exact-reference auto-link + rejection memory); `plans/08-sync-foundation.md`
(FROZEN: `0009` schema, `SyncSource` port, `external_id` namespacing, API
routes, problem codes incl. reserved `sync_match_conflict`, audit events incl.
reserved `sync.match.*`, hint resolution, pending-row semantics);
`plans/03-transactions.md` (one-row transfer `custodian_id`→`custodian_to_id`,
category NULL, `counts_as_spending`, soft delete, field lock,
NULL-category-counts-as-spending); `plans/06-dashboards.md` (F0/F1/F2 + the
pending-exclusion landing spot); `plans/04-investments.md` /
`plans/05-prices.md` (balance semantics + frontend adapter conventions,
skimmed); `plans/09-integration-mercadopago.md`, `plans/10-integration-bitso.md`,
`plans/11-integration-onchain.md` (Wave B connect slices composed here);
`docs/develop/UX-UI/UI/navigation-map.md` (§3/§5 routes; `/connections`
deviation below); `docs/development-standard.md` (§§1–8). Plans live under
`docs/develop/project/plans/`.

> **Roadmap note (owner action):** the plan set splits `m2.4` into
> **08–foundation** (separate) and **12–completion** (this plan: matching
> `m2.5`, pending inbox, dashboard delta, observability, sync UI). Wave order
> is 08 → {09, 10, 11} → 12. `roadmap.md` still names `m2.4`/`m2.5` →
> `11-sync-engine.md` and `m2.6` → `12-reconciliation.md`; the wording update
> (renumber the reconciliation file, point m2.4-part-2/m2.5 here) is an owner
> action. This plan does not edit `roadmap.md`.

## Goal

Close the V2 loop. After Wave A/B, synced rows exist but are invisible to the
owner's money picture: they sit `status='pending'`, cross-source duplicates
double-count, and internal transfers hide inside income/expense pairs. This
plan delivers:

- the **pending inbox** with bulk approval (1–500 ids, optional category),
- **cross-source duplicate and internal-transfer matching** — the full `m2.5`:
  candidates, confidence scoring, suggestion inbox, confirm/reject with
  memory, exact-reference auto-link, system-only transfer reclassification,
- the **m1.6 pending-exclusion delta** (dashboards exclude unreviewed rows and
  preview them as "N movimientos pendientes"),
- **observability** (admin health, log-based alerts, retention 180/90/30 d),
- the **full sync dashboard UI**: `/connections` shell composing the three
  Wave-B connect cards, per-source detail with run/item logs, pending inbox,
  match inbox, `/admin/sync` super_admin views.

## Scope

- Use cases: **UC-14** (pending approval), **UC-15** (duplicates & internal
  transfers), plus the completion half of **UC-13** (observability, retention).
- **In scope:**
  - `0010_matching.sql` — `transaction_matches` (research §1 sketch) + matcher
    indexes; no change to `sync_*` tables or any 0009 contract.
  - **Matching engine** (`features/sync/application/matching.rs`): candidates
    in **±1 d** (duplicates) / **±3 d** (transfers) windows; hard filters;
    scoring rule v1 with **reference-match dominance**; bands **≥ 0.80
    suggested / 0.60–0.79 low / < 0.60 discarded**; rejected-pair suppression
    via the unique key (§Design).
  - **Auto-link**: only exact reference + amount + currency + date (transfers:
    custodians differ) → `auto_linked` with confirm side effects applied
    immediately — the **only** auto-merge.
  - **Confirm/reject** per §Confirm/reject semantics: the transfer conversion
    is `reclassify_as_transfer` — **system-only**, the single sanctioned
    bypass of the m1.3 field lock; duplicate confirm canonicalizes by source
    precedence (API > import > manual).
  - **Pending inbox API**: additive `status` filter on `GET /transactions` +
    `POST /transactions/bulk-confirm` (1–500 ids, optional `category_id`,
    owner-scoped, idempotent, audited); dismiss reuses m1.3 soft-delete.
  - **m1.6 pending-exclusion delta**: pending rows excluded from F0/F1/F2 and
    every transaction-derived figure; "N movimientos pendientes" + preview
    total on the Panel; m1.6 code touched with numeric tests (§Coordination).
  - **Provider corrections review**: `provider_changed` items (deferred here
    by 08) surfaced read-only in run/item logs; no resolve endpoint in V2.
    **Observability**: super_admin `/admin/sync/health` + cross-owner metadata
    views; metrics derived from `sync_runs`/`sync_items`; log-based alerts;
    retention job (runs 180 d, items 90 d, raw payloads 30 d).
  - **Frontend**: `/connections` shell + connect-flow composition for the
    three providers (slices land in 09/10/11), source detail with runs +
    items logs, pending inbox page, match inbox page, admin `/admin/sync`
    views — Spanish copy, MSW, Vitest, Playwright e2e for connect → sync →
    approve → match (09/10/11 defer their e2e here).
- **Out of scope / deferred:** webhooks (polling only in V2), KMS adapter,
  aggregators (00); **auto-merge beyond exact-reference auto-link** (research
  §11) — 0.80+ non-reference suggestions always require a human click;
  **cross-currency / cross-asset transfers** — rejected by the currency hard
  filter, left `pending` (research §4; crypto fee-tolerance disabled in rule
  v1, open question); category auto-suggester (research §5; the inbox covers
  assignment via per-row PATCH and bulk `category_id`, open question 5);
  multi-hop chains approved one hop at a time (no chain UI); reconciliation
  (m2.6); restore/trash UI; MEXC/banks.

## Dependencies & execution model

- **Requires:** 08 landed (schema 0009, engine, runner, `/sync/**` API,
  secrets) and ≥ 1 Wave-B adapter (09/10/11) for end-to-end flows; m1.3
  transactions (invariants, lock, soft delete, `UNIQUE(owner, source,
  external_id)`); m1.6 dashboards (`TransactionTotalsReader`, `MonthSummary`).
  Enables m2.6 reconciliation and m2.9 net-worth.
- **Frozen contracts:** 08's schema/port/API/audit tables are frozen; this plan
  adds the `transaction_matches` table (research §1's m2.5 sketch, left to
  Wave C) and extends `features/sync/**` — the only feature permitted to
  extend the sync contracts in Wave C; every other shared surface goes through
  *Merge-agent additions* / *Coordination tasks*.
- **Wave C executor:** one agent, atomic commits per task. It owns exactly
  `apps/backend/src/features/sync/**` (matching, inbox, admin, retention),
  `apps/backend/tests/features/sync/**` additions,
  `apps/backend/migrations/0010_matching.sql`, the additive
  transactions/dashboards deltas in *Coordination tasks* (executed, then
  flagged to the 03/06 owners), and the frontend under
  `apps/frontend/src/app/(app)/connections/**`,
  `apps/frontend/src/app/(app)/admin/sync/**`,
  `apps/frontend/src/app/(app)/transactions/pending/page.tsx`,
  `apps/frontend/src/features/sync/**` extensions.
- Wave B slices (`features/connections/<provider>/**`) are **consumed, never
  edited**; changes are filed as open questions against 09/10/11. Reused
  as-is: `SyncSource`, `NormalizedItem`, `sync_match_conflict`, audit
  `sync.match.*` (both reserved for this plan).

## Design

Hexagonal layout inside `features/sync/` (08's module is extended, not
forked): `domain/match.rs` (types + ports), `application/matching.rs`
(suggest/confirm/reject + scorer), `application/inbox.rs` (pending read
model), `application/retention.rs` (purge use case),
`adapters/persistence/match_repository.rs`, and DTOs + handlers added to 08's
`adapters/http` router file.

### Domain (`features/sync/domain/match.rs`)

```text
MatchKind   = Duplicate | InternalTransfer   // duplicate | internal_transfer
MatchStatus = Suggested | Confirmed | Rejected | AutoLinked   // mirrors the CHECK
MatchBand   = Suggested | Low                // derived from confidence (UI only)

Match {
    id, owner_id: Uuid,
    kind: MatchKind, status: MatchStatus,
    confidence: Decimal,             // 0.000–1.000, decimal(4,3)
    rule_version: u16,               // scorer version that produced it
    left_transaction_id, right_transaction_id: Uuid,  // normalized: left < right (UUID bytes)
    canonical_transaction_id: Option<Uuid>,           // set iff confirmed | auto_linked
    evidence: MatchEvidence,
    created_at, updated_at, decided_at: Option<DateTime<Utc>>,
}
MatchEvidence {                  // serialized to the evidence JSON column
    v: u8, day_offset: i32, amount_exact: bool,
    reference: Option<{ value, field: ReferenceField }>,  // external_reference | tx_hash | address | spei_key | wid
    custodians: [Option<String>; 2],
    tokens: Vec<String>,         // ≤10 normalized shared description tokens
    score_parts: { amount_base, day, reference, pair, tokens: Decimal },
}
MatchError = NotFound | Conflict(String) | InvalidPair(String) | Internal
```

Pair normalization (locked invariant): every pair is ordered so
`left_transaction_id < right_transaction_id` by UUID bytes **before** any
lookup/insert, so `(a,b)` and `(b,a)` hit the same `UNIQUE(owner, left, right,
kind)` row. `left/right` carry no from/to meaning; the scorer decides the
debit side from row data.

Ports (async trait, `domain/ports.rs` additions; 08's `Clock`/`AuditSink`
reused):

```rust
pub trait MatchRepository: Send + Sync {
    async fn insert(&self, m: &NewMatch) -> Result<Match, MatchError>;  // unique-key aware
    async fn find_by_id(&self, owner: Uuid, id: Uuid) -> Option<Match>;
    async fn find_pair(&self, owner: Uuid, kind: MatchKind, a: Uuid, b: Uuid) -> Option<Match>;
    async fn list(&self, owner: Uuid, f: &MatchFilter, p: &PageRequest) -> MatchPage;
    async fn live_match_status(&self, owner: Uuid, txn_ids: &[Uuid])
        -> HashMap<Uuid, LiveStatus>;   // suggested/confirmed/auto_linked per row
    async fn decide(&self, owner: Uuid, id: Uuid, d: Decision) -> Result<Match, MatchError>;
}
pub trait CandidateReader: Send + Sync {  // matcher's read-only view of transactions
    async fn candidates(&self, owner: Uuid, window: &DateWindow, shape: CandidateShape)
        -> Vec<CandidateRow>;             // live rows w/ type/amount/currency/custodians/refs
    async fn soft_delete(&self, owner: Uuid, id: Uuid) -> Result<(), MatchError>;
    async fn reclassify_to_transfer(&self, owner: Uuid, debit: Uuid, custodian_to: Uuid)
        -> Result<(), MatchError>;        // system-only writer (see below)
}
```

`CandidateRow` is sync-owned (no transactions-feature import): `id, date, type,
amount, currency, custodian_id, custodian_to_id, external_id,
external_reference, note_tokens, sync_source_id, source, status`. The scored
`external_reference` is the one 09 embeds in the note (` · ref: …`); parsing it
is a sync-domain function, so the matcher never depends on adapter shapes.

### Scoring rule v1 (pure function, `rule_version = 1`)

Hard filters — a pair failing any is **never scored**: both rows live; same
`currency`; exact amount equality; opposite direction + **different, non-NULL
custodians** for `internal_transfer` (same direction for `duplicate`); day
offset ≤ 1 (duplicates) / ≤ 3 (transfers); neither row in a live
`suggested|confirmed|auto_linked` match (rejected does **not** block — a row
may match someone else); the pair itself not already recorded (any status).

Weights (additive, capped at 1.000):

| Component | Weight | Notes |
| --- | --- | --- |
| `amount_base` | 0.30 | passing the hard filters (exact amount + direction/custodian shape) |
| `day` | 0.30 / 0.20 / 0.10 / 0.05 | offset 0 / 1 / 2 / 3 (duplicates only ever see 0/1) |
| `reference` | 0.35 | exact normalized reference match (external_reference, SPEI key, Bitso `wid`, tx hash, address) — **dominant** |
| `pair` | 0.10 | both custodians resolved in the catalog (known pair) |
| `tokens` | 0.10 | ≥ 2 shared normalized tokens (≥ 4 chars, accent-insensitive) |

Bands: `≥ 0.800` → `suggested` (normal inbox); `0.600–0.799` → `suggested`
with `band=low` ("Baja confianza" section, same confirm/reject flow);
`< 0.600` → **discarded, nothing persisted**.

**Auto-link predicate (locked):** exact reference **and** exact amount
**and** same currency **and** day offset 0 **and** (transfers) custodians
differ → written directly as `auto_linked` with the confirm side effects
executed immediately; everything else waits for the user (research §4 step 5,
`00-overview` decision 8). Kill switch `SYNC_AUTO_LINK=0` demotes auto-links
to plain suggestions (open question 1).

### Confirm / reject semantics

**Confirm `internal_transfer`** (one DB transaction): load owner-scoped (must
be `suggested`, else `409 sync_match_conflict`); `reclassify_as_transfer(debit)`
— the **debit row** (the `expense`) becomes `type='transfer'`, `custodian_id`
unchanged (from), `custodian_to_id` = the credit row's `custodian_id`,
`category_id = NULL`, `amount`/`date`/`external_id`/`status` untouched;
**soft-delete the credit row** (it keeps its `(owner, source, external_id)`
unique key, so re-sync hits it as a `duplicate` item, never resurrects it);
match → `confirmed`, `canonical_transaction_id = debit.id`, `decided_at`,
audit `sync.match.confirmed`.

> **m1.3-lock invariant (explicit, system-only):** the conversion above is the
> **only** sanctioned path that mutates `type`/`custodian_to_id`/`category_id`
> on an imported or synced row — a dedicated use case
> (`features/transactions/application/reclassify.rs`, system-called only, no
> HTTP route or DTO reaches it). The m1.3 `PATCH /transactions/{id}` lock
> (`transaction_locked`) is unchanged for users; an integration test asserts
> the lock still fires through PATCH while the system path succeeds. Synced
> rows lock financial fields so a wrong type cannot be silently edited; the
> matcher's explicit, audited, owner-initiated confirmation is the exception
> research §4 sanctions.

**Confirm `duplicate`**: canonical by source precedence API
(`mercadopago|bitso|onchain`) > `import` > `manual`, tie-broken by earlier
`created_at`, then smaller id; **soft-delete the loser**; canonical = winner;
audit; no financial field ever changes. **Reject**: `status='rejected'`,
`decided_at = now`, **zero financial changes**; the unique-key row guarantees
the pair is never suggested again (research §4). Audit `sync.match.rejected`.

**Idempotency after confirm (research §4, locked):** the debit keeps its
`external_id`, so re-syncing hits the (now transfer) row's unique key →
`duplicate` item, no update; the soft-deleted credit keeps its key →
`duplicate` item, no resurrection. Confirmed matches are never re-converted
(status guard); a second decision returns `409 sync_match_conflict`. A row
joins **at most one** live match; chains are approved one hop at a time.

**Trigger and failure isolation:** the runner (08) gains an additive post-run
hook — after cursor + counters commit, if the run created ≥ 1 transaction
item, `suggest_matches(owner, touched_window ± 3d)` executes; a matcher
failure **never fails the run** (it logs `sync.match.error`, code only,
sanitized; the run keeps its status). No scheduled full re-scan in V2;
backfill windows re-touch their dates every run, so a full pass happens
naturally.

### Pending inbox

- `GET /api/v1/transactions?status=pending` (additive m1.3 filter) is the
  inbox: source, date, amount, note, custodian, category (NULL until
  assigned), `sync_source_id` for per-source chips; m1.3 ordering/pagination
  unchanged.
- `POST /api/v1/transactions/bulk-confirm`: body `{ ids: [uuid; 1–500],
  category_id? }`; sets `status='confirmed'` on owner-scoped **live pending**
  rows; `category_id` applies only to rows confirmed now; already-confirmed
  and unknown ids are **skipped** (idempotent — a repeat returns
  `confirmed=0`); audit `transaction.bulk_confirmed` (actor, count, trace
  id). Response `{ confirmed, skipped }`.
- "Descartar" = the existing m1.3 `DELETE` (soft delete); re-sync cannot
  recreate it (03: deleted rows keep the unique key). Financial fields stay
  locked on synced rows (m1.3); `category_id`/`note` stay editable via PATCH —
  with the bulk category this covers assignment without a suggester (deferred;
  open question 5).

### m1.6 pending-exclusion delta (task list in §Coordination)

`TransactionTotalsReader` gains `AND t.status = 'confirmed'` on every
aggregate (F0–F6, F14–F17 become confirmed-only; the
NULL-category-counts-as-spending rule applies to confirmed rows only,
unchanged) and returns `pending_count` + `pending_total` per month;
`MonthSummary`/`MonthlySummaryResponse` carry them; the Panel renders
"N movimientos pendientes" + preview total, linking `/connections/pending`.
Investment figures (F7+) are unaffected (no status column on
`investment_ops`).

### Observability and retention (research §8)

- **Metrics derived from `sync_runs`/`sync_items`** (no metric crate in V2):
  `sync_runs_total{provider,status}`, `sync_items_total{provider,result}`,
  `sync_duration_seconds` (p95), `sync_errors_total{provider,code}`,
  `sync_reauth_sources`, `sync_pending_inbox_size`, `sync_matches{status}` —
  computed by the admin health endpoint and logged on the daily tick.
- **Alerts (log-based, no pager):** 3 consecutive failures; `needs_reauth`; no
  success for 2× interval; run over timeout; stale lease; pending inbox over a
  threshold (default 100); suggestions unreviewed > 14 days. Each emits one
  `tracing::warn!(target: "alert")` with ids, never amounts/notes.
- **Retention job** (daily, extends 08's scheduler tick): delete `sync_items`
  > 90 d; delete `sync_runs` > 180 d (items cascade); null `raw_payload` where
  `raw_expires_at < now()` (enforces 08's 30-day expiry); matches + evidence
  retained indefinitely (audit-grade; open question 3).
- Audit events (12's additions to 08's frozen list):
  `sync.match.suggested|confirmed|rejected|auto_linked` (reserved in 08),
  `transaction.bulk_confirmed`, `transaction.reclassified_transfer`,
  `sync.retention.purged` (counts only). Match events carry actor, match id,
  kind, confidence, rule_version, trace id — never amounts, notes or evidence
  text.

## Data model

### `apps/backend/migrations/0010_matching.sql`

One file, one coordinated change (precedent of `0009`/`0004`): the m2.5 match
table + the matcher's index. Pre-production; no backfill; forward-only.

```sql
create table transaction_matches (
  id                       binary(16) primary key,
  owner_id                 binary(16) not null,
  kind                     varchar(20)  not null,   -- duplicate | internal_transfer
  status                   varchar(20)  not null,   -- suggested|confirmed|rejected|auto_linked
  confidence               decimal(4,3) not null,   -- 0.000–1.000 (rule v1 bands)
  rule_version             smallint     not null default 1,
  left_transaction_id      binary(16)  not null,    -- normalized: left < right (UUID bytes)
  right_transaction_id     binary(16)  not null,
  canonical_transaction_id binary(16)  null,        -- set iff confirmed | auto_linked
  evidence                 json         not null,   -- MatchEvidence; never logged
  created_at               timestamp not null default current_timestamp,
  updated_at               timestamp not null default current_timestamp on update current_timestamp,
  decided_at               timestamp null,
  constraint transaction_matches_owner_fk foreign key (owner_id)
    references users (id) on delete cascade,
  constraint transaction_matches_left_fk foreign key (left_transaction_id)
    references transactions (id) on delete cascade,
  constraint transaction_matches_right_fk foreign key (right_transaction_id)
    references transactions (id) on delete cascade,
  constraint transaction_matches_canonical_fk foreign key (canonical_transaction_id)
    references transactions (id) on delete set null,
  constraint transaction_matches_kind_check
    check (kind in ('duplicate','internal_transfer')),
  constraint transaction_matches_status_check
    check (status in ('suggested','confirmed','rejected','auto_linked')),
  constraint transaction_matches_confidence_check
    check (confidence >= 0 and confidence <= 1),
  constraint transaction_matches_distinct_check
    check (left_transaction_id <> right_transaction_id),
  constraint transaction_matches_canonical_check check (
    (status in ('confirmed','auto_linked') and canonical_transaction_id is not null)
    or (status in ('suggested','rejected') and canonical_transaction_id is null)),
  constraint transaction_matches_uq
    unique (owner_id, left_transaction_id, right_transaction_id, kind),
  index transaction_matches_inbox_idx (owner_id, status, created_at),
  index transaction_matches_left_idx (left_transaction_id, status),
  index transaction_matches_right_idx (right_transaction_id, status)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

alter table transactions
  add index transactions_owner_type_custodian_date_idx
    (owner_id, type, custodian_id, date);
```

**Matcher index additions on `transactions` — verified against 0004 (03) and
0009.** Existing and sufficient (no action): `(owner_id, date)` (duplicate
window scans), `(owner_id, deleted_at, date)` (live predicate), `(owner_id,
type)`, `(owner_id, sync_source_id, date)` (per-source inbox);
`custodian_id`/`custodian_to_id` carry FK indexes from 0004 (the matcher never
probes `custodian_to_id` — a pair's credit side is keyed by `custodian_id`).
The composite index above serves both transfer-matcher probes exactly (debit
side `type='expense' AND custodian_id = A`, credit side `type='income' AND
custodian_id = B` within the ±3-day window). No other table/index changes;
`raw_payload` semantics, `sync_items` and the 0009 unique keys are untouched.
Invariants (locked): pair order normalized before write; one unique row per
`(owner, left, right, kind)` — rejection memory and idempotent suggestion are
the same key; canonical only on decided-positive statuses; `confidence` is
`rule_version`-scoped.

## API

All routes `/api/v1`, authenticated **owner** unless marked; JSON snake_case;
`deny_unknown_fields`; money decimal strings; RFC 3339 UTC. 08's routes stand
unchanged; this table is additive.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| GET | `/api/v1/sync/matches` | auth | inbox; filters `status` (default `suggested`), `kind`, `page`, `limit` (default 50, max 100); items embed both transactions (brief) + `band` |
| POST | `/api/v1/sync/matches/{id}/confirm` | auth | executes §Confirm semantics; `200 MatchResponse` (with `effects`); `409 sync_match_conflict` if decided/rows changed |
| POST | `/api/v1/sync/matches/{id}/reject` | auth | suppression only; `200 MatchResponse`; `409` on already-confirmed/auto_linked |
| GET | `/api/v1/transactions?status=pending` | auth | additive m1.3 filter (`pending`\|`confirmed`; absent = all, current behavior) |
| POST | `/api/v1/transactions/bulk-confirm` | auth | `{ids: 1–500, category_id?}`; idempotent; `200 {confirmed, skipped}`; additive to m1.3 |
| GET | `/api/v1/admin/sync/health` | super_admin | aggregate counters + alert booleans (§Observability) |
| GET | `/api/v1/admin/sync/sources` | super_admin | cross-owner **metadata**: provider, label, status/health, counters, owner_id, error codes — no amounts/notes/external ids |
| GET | `/api/v1/admin/sync/runs` | super_admin | recent runs across owners (status/counters/error code; page/limit); same metadata boundary |

`MatchResponse`: `{ id, kind, status, confidence, rule_version, band, left:
TransactionBrief, right: TransactionBrief, canonical_transaction_id, evidence,
created_at, decided_at, effects: { converted_to_transfer, soft_deleted } |
null }`; `TransactionBrief` reuses m1.3 fields (id, date, type, amount,
currency, source, status, custodian_id, category_id, note) — no secrets, no
`external_id` values in admin views. Stable problem codes (RFC 9457 via
`AppError`): `sync_match_not_found` (404), **`sync_match_conflict` (409 — the
code research §7 and 08 reserve for this plan: already-decided match, or a
side row deleted/changed between suggestion and decision)**,
`validation_error`/`invalid_body` (422, bad filters, empty/>500 ids),
`invalid_reference` (422, unknown bulk `category_id`), `forbidden` (403,
non-super_admin on admin routes), plus the shared `token_*` set. No new 5xx
shapes.

## Security

- **Owner scoping on every match/inbox read/write** (`owner_id = ?`); a
  foreign match id is `404 sync_match_not_found`. **Admin exception (narrow,
  deliberate):** 08 froze "super_admin has no
  cross-owner access". The three `/admin/sync/**` endpoints are a read-only
  **metadata exception** for the ops mandate ("all sources/runs, health"):
  `super_admin` role-guarded server-side, no financial fields (no amounts,
  notes, external ids, references), every call audited (`admin.sync.viewed`),
  owner shown only as a uuid (sanctioned via T-C5; if the 08 owner rejects
  it, the admin UI degrades to the health endpoint only).
- **System-only reclassification:** `reclassify_as_transfer` is reachable only
  from match-confirm (no route, no DTO, no client-held permission); the PATCH
  lock test guards against exposure.
- **No mass assignment:** match status/kind/confidence/rule_version/canonical/
  effects are server-owned; bulk-confirm whitelists ids + category. SQL is
  compile-time checked (`query!`/`query_as!`); candidate query and anti-join
  are static SQL with bound parameters; rate limiting inherits
  `shared/rate_limit.rs` (matching is post-run, no user-triggered scorer
  path). Never log: amounts, notes, descriptions, reference values, evidence
  payloads, credentials (08's rule extended to matching).

## UI (states per research §7)

No color-alone status (text + `aria-live`); Spanish copy, English identifiers;
MSW until stack integration; Wave-B cards are composed as-is.

| State | UI |
| --- | --- |
| Disconnected | "Conectar", provider instructions; no secret echo |
| Validating | Spinner; nothing persisted on failure |
| Connected | "Conectado", last/next sync, "Sincronizar ahora" |
| Syncing | Progress/counts; trigger disabled |
| Partial | Amber "Sincronización parcial", error items list |
| Needs reauth | Red "Reconecta tu cuenta"; schedule paused |
| Error | Code/copy, retry, history |
| Disabled | "Reactivar"; data visible |
| Pending | Inbox: bulk approve, change category, dismiss; "Todo revisado" empty; "Quedan N por revisar" partial; per-source filters; "Aprobar todo lo visible" |
| Match suggested | Card pair with evidence (dates, custodians, reference, band); Confirmar / Descartar (reject) |
| Match low | "Baja confianza" section, same actions, caution copy |
| Match decided | Collapsed "Resueltas" list (last 30) |

Pages (all under `apps/frontend/src/`):

- `app/(app)/connections/page.tsx` — shell: provider groups composing
  `features/connections/{mercadopago,bitso,onchain}` connect cards; status
  badges per the table; "Pendientes (N)" / "Coincidencias (N)" header chips.
- `app/(app)/connections/[source]/page.tsx` — detail: health + config
  (label/interval/enabled), runs log, run detail with items log + `result`
  filter (provider_changed rows visible, read-only), own-address registry
  panel for `provider = onchain` (`/sync/addresses`), disconnect confirm.
- `app/(app)/connections/pending/page.tsx` — pending inbox (status filter +
  bulk-confirm + PATCH/DELETE per row); `app/(app)/connections/matches/
  page.tsx` — match inbox with evidence rendering and `sync_match_conflict`
  recovery.
- `app/(app)/admin/sync/page.tsx` — super_admin: health tiles (alert
  booleans), all sources table, recent runs table (metadata only).
  `features/sync/{domain,api,ui}` extensions: `api/matches.ts`, `api/admin.ts`,
  `api/pending.ts` on 08's adapter base; Zod schemas; MSW handlers incl.
  409/404/idempotent-replay cases.

Route deviation (documented): `navigation-map.md` §3 names `/integrations`,
but Wave B's callback redirects to `/connections?connected=mercadopago` (09)
and 10/11 use the same base — this plan standardizes on **`/connections`**;
the doc update is T-C6.

## Tests (BDD — write first)

Layout: extend 08's subtrees — `apps/backend/tests/features/sync/
{unit,integration}` (`scoring_test.rs`, `matching_test.rs`, `inbox_test.rs`,
`retention_test.rs`) wired from `tests/features.rs`; dashboards delta tests in
`tests/features/dashboards/integration/pending_exclusion_test.rs`; transaction
additions in `tests/features/transactions/integration/bulk_confirm_test.rs`.
Units use a fixed `Clock` + fakes; integration `#[sqlx::test]` (real MySQL,
migrations 0001–0010, no network).

### Unit (scorer + domain, no I/O)

- given equal amount/currency at offset 0 with an exact reference match, when
  scored, then confidence = 0.95, band suggested — the reference dominates
  every other combination.
- given day offsets 0/1/2/3 (transfer pair), then the day component is
  0.30/0.20/0.10/0.05; a no-reference pair at offset 2–3 is discarded (< 0.60).
- given a known custodian pair + ≥ 2 shared tokens at offset 0 without a
  reference, then confidence = 0.80 exactly (suggested boundary); at offset 1,
  0.70 (low band).
- given a same-sign pair (two expenses) for `internal_transfer`, then rejected
  before scoring (hard filter); given different currencies, then rejected
  (cross-currency; stays pending, research §4).
- given either row already in a live `suggested|confirmed|auto_linked` match,
  then the pair never forms (a `rejected` match does not block new pairings);
  given a pair recorded `rejected`, when suggestions regenerate, then it is
  skipped, and the reversed order `(b,a)` is also skipped (normalization).
- given the auto-link predicate inputs, then auto-link fires only with exact
  reference + exact amount + same currency + offset 0 (+ custodians differ for
  transfers); relaxing any input demotes it to a scored suggestion.
- given duplicate pairs, then canonical selection follows the documented
  precedence (API > import > manual) and tie-breaks; given `MatchEvidence`,
  then it round-trips to the JSON column shape with `rule_version` stamped.

### Integration (`#[sqlx::test]`)

- given two synced pending rows (MP expense + Bitso income, same day/amount,
  different custodians) and a run touching the window, then the post-run hook
  writes one `suggested` `transaction_matches` row with evidence, and a
  re-run creates **no second row** (unique key).
- given a suggested internal transfer, when confirm executes, then the debit
  row is `type='transfer'` with `custodian_to_id` set and `category_id = NULL`,
  the credit row is soft-deleted, `canonical_transaction_id` = debit id, the
  match is `confirmed`, and the audit sink saw `sync.match.confirmed` +
  `transaction.reclassified_transfer`.
- given that confirmed pair, when the source re-syncs both external ids, then
  both items are `duplicate`, zero rows created/updated (the debit keeps its
  `external_id`; the soft-deleted credit is not resurrected).
- given a rejected suggestion, then no financial field changes and the next
  pass skips the pair; a second decision on a decided match returns
  `409 sync_match_conflict`, as does a confirm whose credit row was
  soft-deleted in the meantime (nothing changed).
- given an exact-reference duplicate pair (API row + import row) when the
  auto-link predicate holds, then the match is `auto_linked`, the loser
  soft-deleted, canonical = API row, audit saw `sync.match.auto_linked`; with
  `SYNC_AUTO_LINK=0` it stays `suggested`.
- given 500 pending rows, when bulk-confirm runs with 500 ids, then 500 are
  confirmed; with 0 or 501 ids, `422 validation_error`; repeating returns
  `confirmed = 0` (idempotent); unknown/foreign ids count as skipped;
  `category_id` applies only to newly confirmed rows.
- given a debit row with a category (imported), when confirm converts it, then
  the category is cleared and the transfer invariant holds; when PATCH
  attempts the same change via the API, then `409 transaction_locked` (lock
  intact). Given owner A's match, when owner B lists/confirms, then 404 and no
  leak.
- given the m1.6 numeric fixture (confirmed income 24831.00 + confirmed real
  expenses 6950.90 + pending income 500.00 + pending expense 200.00 for
  2026-08), then income = 24831.00, real_spending = 6950.90, surplus =
  17880.10, `pending_count = 2`, `pending_total = 700.00` (Aug-2026 anchor).
- given the retention job with seeded old rows, then items > 90 d and runs
  > 180 d are gone, expired raw payloads are nulled, recent rows survive.

### E2E (Playwright)

Flows over the running stack, seeded via fixtures (providers never called in
CI; the OAuth connect leg is `page.route`-mocked against the authorize/
callback endpoints, per the Wave-B deferral):

- connect → sync → approve → match: seed a source + pending rows + a suggested
  match; the user opens `/connections` ("Conectado"), bulk-approves in
  `/connections/pending` with a category, confirms the transfer suggestion in
  `/connections/matches`, and the Panel then shows pending count 0 with
  excluded-pending figures consistent with the inbox state.
- reject: a rejected suggestion disappears and does not reappear after a
  re-scan; admin: super_admin sees `/admin/sync` tiles; a `user` gets 403.

## Coordination tasks

Executed by this plan (Wave C owns the deltas; flagged to the 03/06 owners);
each is its own atomic commit:

- **T-C1 — m1.6 pending-exclusion (backend).**
  `features/dashboards/domain/summary.rs` (`MonthSummary` + `pending_count`,
  `pending_total`), `application/ports.rs` (`MonthTotals` extension),
  `adapters/persistence/transaction_totals_reader.rs` (`status='confirmed'` on
  every aggregate + pending sub-aggregates; static SQL), `adapters/http/dto.rs`
  (`MonthlySummaryResponse` fields), tests under `tests/features/dashboards/…`,
  `.sqlx/` regen.
- **T-C2 — Panel pending preview (frontend).** `features/dashboards/ui` Panel:
  "N movimientos pendientes" chip + preview total linking
  `/connections/pending`; MSW fixture update; Vitest states.
- **T-C3 — transactions additive surface.** All additive, no behavior change
  for existing callers: `adapters/http/dto.rs` (`status` on
  `ListTransactionsQuery`; `BulkConfirmRequest`), `application/service.rs`
  (`bulk_confirm`), `application/ports.rs` (repository method), new
  `application/reclassify.rs` (system-only), persistence (status predicate +
  bulk update + reclassify update), HTTP handler + router entries, tests
  (lock/soft-delete/invariant tests guard the bypass).
- **T-C4 — roadmap wording (owner action).** Point `m2.4` part 2 / `m2.5` at
  `12-sync-completion.md`, `m2.1`–`m2.3` at 09/10/11, renumber
  `12-reconciliation.md` → `13-reconciliation.md` (and later files); this plan
  does not edit `roadmap.md`.
- **T-C5 — admin cross-owner exception sign-off (owner action).** Record the
  narrow metadata-only `/admin/sync/**` exception against 08's frozen Security
  line (default proceeds, open question 4). **T-C6 — navigation-map doc note
  (owner action).** `/integrations` → `/connections` ("Conexiones"), matching
  Wave B's redirect target.

## Tasks

- [ ] BDD tests first: scorer unit fixtures + matching/inbox integration
      skeletons (red), wired from `tests/features.rs`
- [ ] `0010_matching.sql` (+ matcher index); `cargo sqlx prepare --workspace`;
      commit `.sqlx/`
- [ ] Domain: `match.rs` types, `MatchError`, pair normalization, evidence
      serde, ports (`MatchRepository`, `CandidateReader`)
- [ ] Scorer v1: pure `score_pair` + bands + auto-link predicate + canonical
      selection; kill-switch config (`SYNC_AUTO_LINK`, default on)
- [ ] Application: `suggest_matches` (post-run hook into 08's runner, failure
      isolated), `confirm`, `reject`; system-only reclassification via T-C3
- [ ] Persistence: `match_repository.rs` + candidate/anti-join static SQL
- [ ] HTTP: DTOs, handlers, match/admin routes in
      `features/sync/adapters/http/mod.rs` (no shared router change);
      `From<MatchError> for AppError` (`sync_match_conflict`/404)
- [ ] T-C1 + T-C2 (m1.6 delta, backend + frontend) with numeric tests; T-C3
      (transactions: status filter, bulk-confirm, reclassify) with tests;
      retention job + alert/health use cases; wire into 08's scheduler tick
- [ ] Unit + integration green; `cargo fmt/clippy/test`;
      `SQLX_OFFLINE=true cargo check`
- [ ] Frontend: `/connections` shell + `[source]` detail + `pending` +
      `matches` pages, `/admin/sync`, `features/sync/**` extensions, MSW,
      Spanish copy; nav item via merge agent; Vitest green (adapter + states);
      Playwright e2e suite green
- [ ] Roadmap status update after review (owner action; this plan does not
      edit `roadmap.md`)

## Acceptance criteria

- `0010` applies cleanly after 0009; `transaction_matches` exists with the
  documented CHECKs/FKs/indexes; the composite matcher index exists; `.sqlx/`
  committed, offline check passes; no `sync_*` or 0009 contract changed.
- The scorer matches the weight table exactly (unit fixtures); bands are
  ≥ 0.80 / 0.60–0.79 low / < 0.60 discarded (discarded never persisted);
  auto-link fires **only** on exact reference + amount + currency + date (+
  different custodians for transfers); every other suggestion needs an
  explicit confirm; rejected pairs (either order) are never suggested again.
- Confirming an internal transfer converts the debit row to a one-row transfer
  (`custodian_id` → `custodian_to_id`, category NULL), soft-deletes the credit
  row, links the canonical id, and is idempotent under re-sync; a second
  decision returns `409 sync_match_conflict`. The m1.3 lock is intact for
  users (PATCH still `transaction_locked`); the reclassification is reachable
  only through match confirmation and is audited.
- Pending rows are excluded from income, real spending, surplus, net savings,
  cumulative and category figures; the Panel shows "N movimientos pendientes"
  with the preview total; the numeric fixture passes within ±0.01 MXN.
- Bulk-confirm is owner-scoped, idempotent, 1–500-bounded, audited; dismiss
  reuses m1.3 soft delete and survives re-sync; all match/inbox endpoints are
  owner-scoped; admin endpoints are super_admin-only, metadata-only, audited;
  `deny_unknown_fields` everywhere; unknown/foreign ids are 404/skipped, never
  leaks.
- Retention purges runs 180 d / items 90 d / raw payloads 30 d and leaves
  matches intact; alert events exist per §Observability; no amounts, notes or
  reference values in any log. Frontend: `/connections` shell composes the
  three Wave-B cards; source detail shows runs/items logs; the inboxes
  implement the §UI state table with Spanish copy; `/admin/sync` renders for
  super_admin only; `cargo fmt --check`, `clippy -D warnings`, `cargo test
  --workspace`, Vitest and Playwright green; no `f64`/`f32`; money crosses
  boundaries as decimal strings.

## Merge-agent additions (parallel agents must not edit these)

- Router additions stay **under `features/sync` only**: match/admin routes
  merge into `features/sync/adapters/http/mod.rs` (08's router file);
  `shared/router.rs` needs **no** change. `features/sync/**` extensions are
  12-owned (matching, inbox, retention, admin) — no other agent touches them
  in Wave C.
- `shared/jobs.rs`: extend 08's scheduler spawn with the daily retention tick;
  `shared/config.rs`: `sync_auto_link` (bool, default true; env
  `SYNC_AUTO_LINK`), `sync_pending_alert_threshold` (default 100),
  `sync_retention_days` — redacted-safe, no secrets.
- `tests/features.rs`: add the matching/inbox/retention test files to 08's
  subtree wiring; `.sqlx/`: regenerate and commit. `Cargo.toml`: **no new
  dependencies** (json/decimal/uuid/chrono/sqlx are present). The T-C1/T-C3
  deltas are additive; the 03/06 owners review them at merge; no other feature
  file is touched.
- Frontend shared: `apps/frontend/src/components/organisms/nav-items.ts` —
  Datos item `"Integraciones" → "/integrations"` becomes
  `"Conexiones" → "/connections"` (icon unchanged); `ADMIN_GROUP` gains
  `{ label: "Sync", href: "/admin/sync", adminOnly: true }`; if the shell
  needs registration beyond `nav-items.ts`,
  `apps/frontend/src/app/(app)/layout.tsx` is the only other allowed file.
  Route files are feature-owned, not merge-agent scope:
  `apps/frontend/src/app/(app)/connections/{page.tsx,[source]/page.tsx,
  pending/page.tsx,matches/page.tsx}`,
  `apps/frontend/src/app/(app)/admin/sync/page.tsx`, and
  `apps/frontend/src/app/(app)/transactions/pending/page.tsx`.

## Open questions

1. **Auto-link false-positive measurement** — default: ship exact-reference
   auto-link with the `SYNC_AUTO_LINK` kill switch; measure `auto_linked` vs
   subsequent manual rejections for one month before widening (research §11).
2. **Pending preview totals in dashboards** — default: `pending_count` +
   `pending_total` on `MonthSummary` only; no per-category/source preview in
   V2.
3. **Match evidence retention & suppression permanence** — default: keep
   matches (incl. evidence) indefinitely (small, audit-grade; revisit past
   ~10⁵ rows per owner); rejected-pair suppression is permanent (the unique
   key is the memory; no un-reject UI in V2; a retry is a manual data fix
   plus a `rule_version` bump).
4. **Admin cross-owner exception** — default: proceed with the metadata-only
   `/admin/sync/**` reads (T-C5); if 08's owner rejects the amendment, the
   admin UI ships with health tiles only, no contract churn.
5. **Category suggester for synced rows** — default: deferred; per-row edit +
   bulk `category_id` covers approval; a deterministic suggester lands later
   without schema/API change (research §5 marks it optional).
6. **Crypto fee tolerance in transfer matching** — default: exact amount
   equality in rule v1 (all V2 rows are MXN `Money`); a tolerance band for
   future non-fiat rows is a disabled `rule_version`-2 candidate.
