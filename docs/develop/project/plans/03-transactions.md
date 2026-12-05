# 03. Transactions — Plan

Status: **done** (2026-12-04)
Roadmap ref: `m1.3` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/use-cases-and-research.md` (UC-01/02/03, §1 sheet
semantics, Topic 9 formulas), `docs/develop/database/erd.md` (transactions
entity and deltas), `docs/auth.md` (roles/ownership), `docs/development-standard.md`
(§§1–8), `docs/develop/UX-UI/UI/` (navigation map + design system).

## Goal

Deliver the transactions feature that replaces the **Data** tab of the workbook:
record income/expense/transfer, categorize, edit, delete, and search/filter by
date, category, text, source and type. Transfers between custodians are internal
movements and must never be counted as spending or income. The backend is the
authority for ownership, validation and transfer rules; the frontend slice
(`/transactions`, `/transactions/new`, `/transactions/[id]`) mirrors the contract.

## Scope

- Use cases: **UC-01** (record an expense/income), **UC-02** (assign a category;
  automatic note→category suggestion is not required and is deferred),
  **UC-03** (edit, delete, search/filter).
- **Transfer semantics (in scope):** one row per transfer using
  `custodian_id` (from) + `custodian_to_id` (to), both required and different;
  transfers are internal and excluded from spending/income reporting. The rule is
  codified in the domain, not only in SQL.
- Owner-scoped CRUD/search with explicit per-use-case DTOs, typed errors and
  problem+json codes.
- **Soft delete (locked):** `DELETE` sets `deleted_at`; every live read/filter
  excludes soft-deleted rows; the row is retained for audit and import
  idempotency. A restore endpoint/UI is deferred.
- Frontend Phase-1 slice: list/filter/create/edit/delete + transfer from/to
  custodian fields, MSW mocks until Wave-4 integration.
- **Out of scope / deferred:**
  - Offline **queued writes** → `m2.12` (see scope note below).
  - Integrations/sync (`m2.1`–`m2.5`), CSV/Sheets import (`m1.7`), reconciliation
    (`m2.6`), recurring (`m2.8`), exports (`m2.10`) and investment operations
    (`m1.4`).
  - Dashboard aggregates (`m1.6`); this module only guarantees the classification
    predicate and numeric tests they will reuse.
  - Category auto-suggestion from prior notes (UC-02 nice-to-have).
  - Trash/restore **UI** (soft-delete semantics and the `deleted_at` column are
    in scope; a dedicated restore screen is deferred).

### Scope reconciliation — UC-01 offline entry

UC-01 mentions offline entry, but `navigation-map.md` §6 and the roadmap put the
PWA offline queue in **V2** (`m2.12`), and the design-system README flags the same
conflict. **Phase 1 decision:** online entry only, with the global offline banner
and disabled submit while `navigator.onLine === false`; no local queue, no
optimistic server write, no client-generated ids. Queued writes land in `m2.12`
without changing this feature's API contract.

## Dependencies

- **Requires:** `m1.1` auth (JWT `AuthUser`, `owner_id`, roles) and `m1.2`
  catalogs (`categories`, `custodians`) for read-only references.
- **Enables:** `m1.6` dashboards (spending/income classification), `m1.7` imports
  (`source`/`external_id` idempotency), future sync (`m2.x`) and offline queue
  (`m2.12`).
- **Forward hook for m1.7 (coordinate at Wave-2 merge):** expose transaction
  creation as a reusable application entry point (e.g. a public
  `create_from_import`/`create_with_source` use case) so m1.7's
  `TransactionWriter` adapter can force `source=import`/`status=confirmed` without
  duplicating the domain invariants. Do not implement the import feature here;
  just keep the use case free of HTTP concerns so it can be called from a port.
  The shared `TransactionWriter` trait is owned by `07-imports.md`.

## Design

### Domain (`apps/backend/src/features/transactions/domain/`)

Files: `transaction.rs`, `error.rs`, `mod.rs`.

```text
Transaction {
    id: Uuid,
    owner_id: Uuid,
    date: NaiveDate,                 // user-local calendar date, never UTC-converted
    transaction_type: TransactionType,
    money: Money,                    // shared::money::Money { amount, currency }
    category_id: Option<Uuid>,
    note: Option<String>,
    custodian_id: Option<Uuid>,      // from (transfer) / holding custodian
    custodian_to_id: Option<Uuid>,   // NEW: to (transfer only)
    source: TransactionSource,
    external_id: Option<String>,
    status: TransactionStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>, // soft delete: NULL = live
}
```

Enums mirror the DB `CHECK` values exactly:

- `TransactionType`: `Income | Expense | Transfer`
  → `income | expense | transfer`.
- `TransactionSource`: `Manual | MercadoPago | Bitso | Onchain | Import`
  → `manual | mercadopago | bitso | onchain | import`.
- `TransactionStatus`: `Pending | Confirmed` → `pending | confirmed`.

Money: `shared::money::Money` (merge-agent addition) is the **only** money type
crossing layer/module boundaries: `Money { amount: Decimal, currency: Currency }`.
`Currency` is fixed to `MXN` for the MVP; `Money.currency` and the DB `currency`
column are kept so other currencies can be enabled later without a schema change.
Multi-currency (and a user-selectable base/display currency **in Settings**) is
deferred to `m1.5` FX. Parsing/formatting lives in `Money`, never in adapters. The
DB stores `amount DECIMAL(24,8)` + `currency VARCHAR(10) DEFAULT 'MXN'`; MXN
requires at most 2 decimal places at the domain boundary (the extra DB scale is
reserved for future non-fiat/FX).

**Invariants (validated on create *and* on the fully patched entity):**

1. `money.amount > 0`; zero and negative are invalid. Currency is `MXN` in the
   MVP (the column is retained for a future multi-currency extension).
2. `income`/`expense`: `custodian_to_id` **must be `None`**; `custodian_id` and
   `category_id` are optional.
3. `transfer`: `custodian_id` **and** `custodian_to_id` are `Some` and **differ**;
   `category_id` **must be `None`**.
   - **Decision:** transfers exclude categories because a category drives
     `counts_as_real_spending`; attaching one would let a transfer masquerade as
     spending or income. The UI hides the category field for transfers.
   - `custodian_to_id` is meaningless outside a transfer, so it is rejected for
     income/expense (keeps the row self-describing).
4. Classification (codified in the domain, reused by reporting):
   - `is_transfer()` → `transaction_type == Transfer`.
   - `counts_as_income()` → `transaction_type == Income`.
   - `counts_as_spending(category_flag: Option<bool>)` → `transaction_type ==
     Expense && category_flag.unwrap_or(true)`; **transfers always false**.
     `None` (uncategorized expense) counts as spending by default (conservative,
     avoids under-counting pending imports).
5. `note`: trimmed; empty → `None`; max 1000 characters.
6. `date` is required and is the user's local date; no timezone conversion.
7. `source`/`external_id`/`status` on API-created rows are server-owned:
   `source = manual`, `external_id = NULL`, `status = confirmed`. Imported/synced
   rows may be `pending` in later modules.
8. `id` generated in the application; `owner_id` always comes from `AuthUser`,
   never from the request body.
9. Enum values cannot exist in Rust without existing in the DB and vice versa.

`TransactionError` (thiserror, no transport dependencies):
`NotFound`, `InvalidTransfer(String)`, `Validation(String)`, `Locked`,
`DuplicateExternalId`, `InvalidReference`, `Internal`.

### Application (`apps/backend/src/features/transactions/application/`)

Files: `ports.rs`, `service.rs`, `mod.rs`.

Ports:
- `TransactionRepository` (async trait): `create`, `find_by_id(owner_id, id)`,
  `update(owner_id, &Transaction)`, `delete(owner_id, id)`,
  `list(owner_id, &TransactionFilter, &PageRequest)`.
- `Clock`: injectable time source (used for audit event timestamps; DB keeps
  `created_at`/`updated_at` so tests stay deterministic).
- `AuditSink`: records mutation events (`transaction.created|updated|deleted`,
  actor, target id, result, trace id). Phase 1 implementation emits structured
  `tracing` events; a persistent `audit_log` table is a later/shared addition.

Domain input types (no serde, no HTTP): `NewTransaction`, `TransactionChanges`,
`TransactionFilter`, `PageRequest`.

`TransactionService` use cases:
- `create(owner_id, NewTransaction) -> Transaction` — build id, apply server-owned
  fields, validate invariants, persist, audit.
- `get(owner_id, id) -> Transaction` — owner-scoped; missing/foreign → `NotFound`.
- `list(owner_id, filter, page) -> TransactionPage` — owner-scoped filters:
  `from`/`to`, `category_id`, `source`, `q` (note), `type`; page-based pagination.
- `update(owner_id, id, TransactionChanges) -> Transaction` — load owner-scoped,
  apply an explicit whitelist, re-validate, persist, audit. Immutable via API:
  `id`, `owner_id`, `source`, `external_id`, `status`, `created_at`. For imported
  rows (`source != manual`) `date`, `amount`, `type`, `custodian_id` and
  `custodian_to_id` are **locked** → `Locked` (`transaction_locked`); only
  `category_id` and `note` remain editable.
- `delete(owner_id, id) -> ()` — **soft delete**: sets `deleted_at` for a live
  owner-scoped row (audit); an already-deleted or foreign row → `NotFound`.
- Transfer validation is a domain function invoked by create/update; the
  application does not duplicate the rule.

Filter/validation rules: `from <= to`; `q` ≤ 100 chars; `page` ≥ 1; `limit` 1–100
(default 50); order `date DESC, id DESC`.

### Adapters

**HTTP (`adapters/http/`):** `dto.rs`, `handlers.rs`, `mod.rs` (router +
`From<TransactionError> for AppError`). All handlers use the existing `AuthUser`
extractor (never a body-supplied owner). Thin handlers: parse DTO → call service →
map to response. `deny_unknown_fields` on every request DTO; JSON rejection is
mapped to `422 invalid_body` by a small feature-local `JsonBody<T>` extractor so
errors stay problem+json.

Explicit DTOs (no mass assignment):
- `CreateTransactionRequest`: `type`, `amount` (decimal **string**), `currency`
  (optional; must be `MXN` in the MVP), `date`, `category_id`, `custodian_id`,
  `custodian_to_id`, `note`.
- `UpdateTransactionRequest`: only the editable fields as optional patch values;
  nullable fields use an explicit `Patch<T>`/`Option<Option<T>>` so “absent” and
  “set to null” differ. Unknown fields (including `owner_id`, `source`,
  `external_id`, `status`) are rejected.
- `TransactionResponse`: `id`, `type`, `amount` (string), `currency`, `date`,
  `category_id`, `custodian_id`, `custodian_to_id`, `note`, `source`,
  `external_id`, `status`, `created_at` (RFC 3339 UTC), `updated_at`.
- `ListTransactionsQuery`: `from`, `to`, `category_id`, `source`, `q`, `type`,
  `page`, `limit`.
- `TransactionPageResponse`: `{ items: [TransactionResponse], page, limit,
  total }`.

**Persistence (`adapters/persistence/`):** MySQL repository implementing
`TransactionRepository`. Static queries use `sqlx::query!`/`query_as!`; the
dynamic filter uses `sqlx::QueryBuilder` (reviewed exception per standard §6)
with **bound parameters only**. Every read/write predicate includes
`owner_id = ?`; all live reads additionally require `deleted_at IS NULL`;
inserts always set `owner_id` and `deleted_at = NULL`. Row mapping:
`amount`+`currency` → `Money`; `CHECK` strings → enums (unknown → `Internal`).
Error mapping: unique violation → `DuplicateExternalId`; FK violation →
`InvalidReference`; `RowNotFound`/0 rows → `NotFound`.

## Data model

### `apps/backend/migrations/0004_transactions.sql` (this module owns exactly one)

Pre-production delta on the existing `transactions` table (`0001_init`). No
production data exists, so there is nothing to backfill; developers with local
rows reset their dev DB (a row cannot be backfilled with a correct `owner_id`).
Forward-only, consistent with the repo's migration policy.

The migration makes one coordinated change to **one table**; grouping is
documented and intentional. **Decision: one file, not `0004a`/`0004b`.** If review
prefers, split as (a) identity + unique + indexes and (b) transfer columns +
`CHECK`s; this plan executes the single file.

1. `ADD COLUMN owner_id BINARY(16) NOT NULL AFTER id` +
   `FK owner_id → users(id) ON DELETE CASCADE`.
2. `ADD COLUMN custodian_to_id BINARY(16) NULL AFTER custodian_id` +
   `FK custodian_to_id → custodians(id) ON DELETE RESTRICT` (locked transfer
   model). The existing `category_id`/`custodian_id` FKs are re-created as
   `RESTRICT` too: MySQL 8.4 forbids a `CHECK` on a column whose FK uses
   `SET NULL`. Catalog deletion is already blocked when in use, so this is
   behaviourally equivalent.
3. Drop `transactions_source_external_uq`; add
   `UNIQUE (owner_id, source, external_id)` (`transactions_owner_source_external_uq`).
   MySQL allows multiple rows with the same `(owner_id, source, NULL)`, so manual
   entries are unaffected; idempotent sync is per owner.
4. Replace global filter indexes with owner-scoped ones:
   - drop `transactions_date_idx`, `transactions_category_idx`;
   - add `(owner_id, date)` (date range + ordering; InnoDB appends `id`),
     `(owner_id, category_id)`, `(owner_id, source)`, `(owner_id, type)`;
   - keep/create an index on `custodian_id` and add `custodian_to_id` for the FKs.
5. `CHECK`s (MySQL 8.4 enforces them):
   - `transactions_amount_positive_check (amount > 0)`;
   - `transactions_transfer_check`:
     `(type = 'transfer' AND custodian_id IS NOT NULL AND
       custodian_to_id IS NOT NULL AND custodian_id <> custodian_to_id AND
       category_id IS NULL)
      OR (type <> 'transfer' AND custodian_to_id IS NULL)`.
6. `ADD COLUMN deleted_at TIMESTAMP NULL AFTER updated_at` + index
   `(owner_id, deleted_at, date)` for live-row listing. **Soft delete is the
   policy (locked):** a delete sets `deleted_at`; live queries filter it out.
   Deleted rows keep their `(owner_id, source, external_id)` values, so a
   re-import of the same row is still detected as a duplicate (no resurrection);
   restore is an explicit future action, not a side effect of import.

No change to `type`/`source`/`status` `CHECK`s (already mirror the Rust enums), and
`currency` keeps `DEFAULT 'MXN'`.

## API

All routes are under `/api/v1`. Role for every row: authenticated **owner**
(`user` and `super_admin` both manage only their own rows). Dates `YYYY-MM-DD`;
timestamps RFC 3339 UTC; money is a decimal string.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/transactions` | auth (owner) | create; 201; server sets `source=manual`, `external_id=null`, `status=confirmed`; `Idempotency-Key` deferred to V2 |
| GET | `/api/v1/transactions` | auth (owner) | filters `from`, `to` (inclusive), `category_id`, `source`, `q`, `type`; `page`, `limit` (default 50, max 100); order `date DESC, id DESC`; returns `{items,page,limit,total}` |
| GET | `/api/v1/transactions/{id}` | auth (owner) | 200; foreign/missing → `transaction_not_found` |
| PATCH | `/api/v1/transactions/{id}` | auth (owner) | explicit partial update; re-validates transfer/type rules; imported rows lock `amount`/`date`/`type`/custodians |
| DELETE | `/api/v1/transactions/{id}` | auth (owner) | **soft delete** (`deleted_at`); 204; already-deleted/foreign → 404 |

Stable problem codes (RFC 9457): `transaction_not_found` (404),
`invalid_transfer` (422), `validation_error` (422), `invalid_body` (422),
`invalid_reference` (422, unknown category/custodian),
`transaction_locked` (409, imported `amount`/`date`/`type`/custodians),
`duplicate_external_id`
(409), `forbidden` (403, defense in depth), `internal_error` (500),
`token_invalid`/`token_expired` (401 from the auth extractor).

Query rules: `q` is a case-insensitive `LIKE` on `note` with `%`/`_` escaped;
`from`/`to` are inclusive; an invalid enum/date/UUID is `validation_error`;
`from > to` is `validation_error`.

## Security

- **Authentication required** on all five endpoints via `AuthUser`; no public
  transaction route.
- **Owner scoping on reads and writes:** every `SELECT`, `UPDATE` and `DELETE`
  contains `owner_id = ?`; inserts set it from `AuthUser.id`. There is no
  unscoped “list all”.
- Foreign or nonexistent ids both return **404 `transaction_not_found`**, so the
  API is not an existence oracle. `super_admin` gets no cross-owner access
  (`docs/auth.md` §2–3).
- Catalog ids are global and read-only to `user`; referencing an unknown
  category/custodian fails with `422 invalid_reference` (FK).
- No mass assignment: `owner_id`, `source`, `external_id`, `status`, `id` are not
  accepted on create/update. `deny_unknown_fields` rejects extras.
- Validation: exact decimal parsing (no floats), `amount > 0`, MXN scale ≤ 2
  (future: fiat ≤ 2 / non-fiat ≤ 8), note length, transfer from/to required and
  different, category forbidden on transfers.
- **Audit:** every mutation emits `transaction.created|updated|deleted` with
  actor user id, target id, result and trace id. Do **not** log the note or raw
  amount (financial data).
- Rate limiting inherits `shared/rate_limit.rs`; no new secrets/env vars.
- SQL is parameterized; no string-built SQL except the reviewed `QueryBuilder`
  filter with bound parameters.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/transactions/{unit,integration,e2e}` wired
from `tests/features.rs`. Unit tests use a fake repository; integration tests use
`#[sqlx::test]` (real MySQL, migrations per test, no network).

### Unit (domain/application, no I/O)

- given an expense of `100.00 MXN`, when created, then valid and
  `counts_as_spending(Some(true)) == true` (UC-01).
- given `amount = 0` or negative, when created, then `Validation` (UC-01).
- given an amount with more than 2 decimals for MXN, when created, then
  `Validation`; given `"145.00"`, when parsed by `Money`, then it round-trips as
  `"145.00"` (no float).
- given a transfer missing `custodian_to_id`, or with the same from/to custodian,
  when created, then `InvalidTransfer` (transfer rule).
- given a transfer with a `category_id`, when created, then `InvalidTransfer`.
- given an income/expense with `custodian_to_id`, when created, then
  `Validation`.
- given a transfer, when classification runs, then it counts as neither income
  nor spending, even with a category flag available.
- given an imported row (`source != manual`), when updating `amount`, `date`,
  `type` or a custodian, then `Locked`; updating `category_id`/`note` succeeds
  (UC-03).
- given a patch that would break a type invariant, when applied, then rejected
  before persistence.
- given unknown JSON fields, when deserialized, then rejected (`invalid_body`).
- given a `Clock` double, when a mutation is audited, then the audit timestamp is
  deterministic.

### Integration (`#[sqlx::test]`)

- given owner A, when creating income/expense/transfer, then the row persists
  with `owner_id = A` and `source/status` server-set (UC-01).
- given seeded rows, when listing with `from`/`to`, then only the inclusive range
  is returned; same for `category_id`, `source`, `type` and `q` (UC-03).
- given > `limit` rows, when paging by page number, then pages are disjoint and
  complete and the order is `date DESC, id DESC`.
- given owner A's row, when A updates/deletes it, then it changes; foreign owner
  B gets 404 on get/update/delete and does not see it in list (cross-owner
  isolation).
- given a live row, when A soft-deletes it, then it disappears from list/get
  (`404`) and from m1.6 aggregates, but the row remains with `deleted_at` set;
  deleting it again returns `404` (no double-delete side effects).
- given a soft-deleted imported row, when the same `(owner, source, external_id)`
  is imported again, then it is still detected as a duplicate (row is not
  resurrected).
- given the same `(owner, source, external_id)`, when inserted twice, then
  `duplicate_external_id`; the same `external_id` under another owner is allowed;
  multiple manual rows with `external_id = NULL` are allowed.
- given an unknown `category_id`/`custodian_id`, when creating, then
  `invalid_reference`.
- **transfer not counted as spending:** seed a flag-true category, one expense,
  one income and one transfer; the real-spending predicate
  (`type = 'expense' AND category.counts_as_real_spending = 1`, NULL category
  treated as true) excludes the transfer and the income. This numeric fixture is
  the contract reused by `m1.6`.
- given no/invalid bearer token, when calling any transaction endpoint, then 401
  problem+json.

### E2E

Playwright flows (create → list/filter → edit → delete) are **deferred to
Wave 4**, when the frontend slice and test stack land; the API contract above is
the stable target. Until then, the frontend uses MSW mocks.

## Numeric / formula notes (Topic 9 — reused by `m1.6`)

- `real_spending(from,to) = Σ expense.amount` where
  `category.counts_as_real_spending = 1` (or `category_id IS NULL`), MXN.
- `income(from,to) = Σ income.amount`.
- `surplus = income − real_spending`; `savings_rate = surplus / income`
  (guard `income = 0`).
- **Transfers contribute to neither side** (moving money between custodians does
  not change net worth); they never appear in spending or income totals.
- No rounding occurs in adapters. Storage keeps the exact `DECIMAL(24,8)` value;
  display rounds MXN to 2 dp in the domain/formatting layer with a documented
  strategy (final Topic-9 rounding strategy is an open item for `m1.6`).

## Tasks

- [ ] `0004_transactions.sql`: owner_id + FK, custodian_to_id + FK, `deleted_at`
      + live-listing index, owner unique key, owner-scoped indexes, amount/transfer
      `CHECK`s (single documented file)
- [ ] `shared::money::{Money, Currency}` (merge agent) and domain entity/enums +
      `TransactionError` + invariants + classification
- [ ] Application ports (`TransactionRepository`, `Clock`, `AuditSink`) and
      `TransactionService` use cases
- [ ] Persistence adapter with owner-scoped static queries + reviewed
      `QueryBuilder` filter; error mapping
- [ ] HTTP DTOs (`deny_unknown_fields`, decimal strings, `Patch<T>`), handlers,
      router, `From<TransactionError> for AppError`, `JsonBody<T>`
- [ ] Wire `AppState.transactions` + router + `transactions::build` (merge agent)
- [ ] Unit + integration tests green (BDD scenarios above)
- [ ] `cargo sqlx prepare --workspace`; commit `.sqlx/`; verify
      `SQLX_OFFLINE=true cargo check`
- [ ] Frontend slice (below): schemas, typed API adapter, MSW mocks, routes,
      `TransactionForm`/list/filters, states/copy
- [ ] Update roadmap status when the module lands (owner action; this plan does
      not edit `roadmap.md`)

## Acceptance criteria

- All BDD unit + integration scenarios pass; transfer invariants are enforced in
  the **domain** and mirrored by the DB `CHECK`.
- Creating, listing/filtering, updating and deleting are owner-scoped on both
  reads and writes; foreign resources return 404 and never leak.
- A transfer is never counted as spending or income; an expense in a
  `counts_as_real_spending = 0` category is excluded; the numeric fixture passes.
- `0004_transactions.sql` applies cleanly from an empty DB after `0002`, adds
  `owner_id`/`custodian_to_id`/`deleted_at`, the owner unique key and the required
  indexes; `UNIQUE(owner_id, source, external_id)` allows manual NULL rows.
- `DELETE` soft-deletes (sets `deleted_at`); deleted rows disappear from live
  reads/aggregates but remain in the DB for audit/import idempotency.
- All responses/errors are snake_case; money crosses boundaries only as `Money`
  (wire value is a decimal string); no `f64`/`f32`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` green; `.sqlx/` committed and offline check passes.
- Frontend list/new/detail work against MSW per the contract, with loading,
  empty, filtered-empty and error states; transfer form shows from/to and hides
  category; Spanish copy.

## Frontend slice

Routes: `apps/frontend/src/app/(app)/transactions/{page.tsx,new/page.tsx,[id]/page.tsx}`.
Feature module: `apps/frontend/src/features/transactions/{domain,api,ui}`.
Atomic Design components live in `src/components/{atoms,molecules,organisms}`;
existing atoms/molecules to reuse: `MoneyText`, `CategoryBadge`, `SourceBadge`,
`StatusBadge`, `AmountInput`, `TransactionRow`, `FilterBar`, `EmptyState`,
`ErrorState`; new organisms `TransactionList` and `TransactionForm`.

- **`domain/`** (framework-agnostic): `types.ts`, `schemas.ts` (Zod mirrors:
  amount > 0, MXN ≤ 2 dp, date required, transfer requires distinct from/to and
  hides category), `format.ts` (es-MX money/date formatting, exact decimal
  strings). Validation is UX-only; the backend is authoritative.
- **`api/`**: typed adapter `listTransactions`, `getTransaction`,
  `createTransaction`, `updateTransaction`, `deleteTransaction`; serializes
  filters (`from,to,category_id,source,q,type,page,limit`) and decimal strings.
  Uses a shared typed fetch/`ApiError` client (see merge-agent additions) and the
  auth access token in memory; no other feature imports. `mocks.ts` exports MSW
  handlers for all five endpoints (seeded list, pagination, transfer, 404, 401)
  used until Wave-4 integration.
- **`ui/`**:
  - list: `ListPageTemplate` + `PageHeader` + `FilterBar` (search, date range,
    category, source, type), responsive table/cards, page-based pagination
    controls (prev/next) with the total count; loading skeletons, empty
    (“Registrar movimiento”), filtered-empty (“Sin resultados” + “Limpiar
    filtros”), error retry; pending banner; transfers visually distinct and never
    styled as spending.
  - new: `FormPageTemplate` + `TransactionForm`; type toggle
    Gasto/Ingreso/Transferencia; `?type=` prefill; transfer shows **Desde/Hacia**
    custodian selects and hides category; source badge “Manual”; save / save-and-
    add; inline validation; offline banner disables submit.
  - detail: `DetailPageTemplate` + edit form + delete `ConfirmDialog`;
    loading skeleton; 404 state; imported-row lock hint (amount/date/type/
    custodians read-only, category/note editable); toast on save/delete.
- **URL state:** filters live in the query string so a filtered view is shareable
  and survives reload.
- **i18n:** identifiers English, user-facing copy Spanish (es-MX), matching the
  design-system route docs.
- **Tests:** Vitest unit (schemas/format/money parsing) + integration (API adapter
  against MSW, form states); Playwright e2e deferred to Wave 4.

## Merge-agent additions (parallel agents must not edit these)

- `apps/backend/src/shared/money.rs` + `apps/backend/src/shared/mod.rs`
  (`pub mod money;`).
- `apps/backend/src/shared/state.rs`: add
  `pub transactions: Arc<TransactionService>`.
- `apps/backend/src/shared/router.rs`: merge
  `features::transactions::adapters::http::router()` into `api_v1()`.
- `apps/backend/src/main.rs`: build the service
  (`features::transactions::build(pool.clone())`) and add it to `AppState`.
- `apps/backend/src/features/mod.rs`: already exports `transactions`; only touch
  if the module wiring changes.
- `Cargo.toml`: no new runtime deps expected (`rust_decimal` already has
  `serde-with-str`; page-based pagination needs none). Any new dep goes through
  the merge agent.
- Frontend shared files: extract the generic typed fetch + `ApiError` from
  `features/auth/api/client.ts` into `src/lib/api-client.ts` (so transactions
  does not import another feature's internals); add `msw`/Vitest devDependencies
  and the test script to `apps/frontend/package.json`; any change to the app
  shell/nav (`nav-items.ts`, `(app)/layout.tsx`) — `/transactions` already exists,
  so no nav change is expected.
- `apps/frontend/src/app/(app)/transactions/**` is feature-owned; the merge agent
  only resolves conflicts in shared files above.

## Deviations

- **FK actions:** `0004` re-creates `category_id`/`custodian_id` and adds
  `custodian_to_id` as `ON DELETE RESTRICT` instead of `SET NULL` because MySQL
  8.4 forbids `CHECK` constraints on columns with `SET NULL`. Catalog deletion is
  already blocked when in use, so behaviour is unchanged.
- **Pagination** is page-based (`page`/`limit`/`total`, default 50/max 100), as
  reflected in the API table; the earlier cursor idea was dropped.
- The HTTP layer resolves `Arc<TransactionService>` from `AppState.transactions`
  (wired at merge); no per-request service construction.
- Frontend: the detail 404 is rendered in-page (access token is memory-only, so
  fetching is client-side); mobile filters are inline instead of a Sheet; missing
  shared templates/dialog compositions live in `features/transactions/ui`.
- Playwright e2e remains deferred to Wave 4.

## Open questions

All Phase-1 decisions are resolved; remaining items are explicitly deferred.

1. ~~Hard delete vs retention~~ **Resolved: soft delete (locked).** `deleted_at`
   is added in `0004`; live reads exclude deleted rows; a restore UI is deferred.
2. **Imported-row edit lock — Resolved.** For imported rows (`source != manual`)
   the editable identity/values are locked: `amount`, `date`, `type`,
   `custodian_id` and `custodian_to_id` are read-only → `transaction_locked`
   (409). `category_id` and `note` stay editable. An explicit
   `transaction_locked` code is the desired UX.
3. **Uncategorized expenses — Resolved.** A NULL `category_id` on an expense
   counts as real spending (confirmed for the `m1.6` dashboards).
4. **Pagination — Resolved.** Phase 1 uses page-based pagination
   (`page`/`limit`, default 50, max 100) instead of cursor/keyset. Order stays
   `date DESC, id DESC`; the response carries the page metadata (`page`, `limit`,
   `total`).
5. **Multi-currency — Resolved: MVP MXN-only, extensible later.** Phase 1 records
   transactions in MXN and reports totals in MXN. The `currency` column is
   retained so other currencies can be enabled later, with the base/display
   currency **selectable in Settings**; FX conversion is deferred to `m1.5`.
   Candidate open FX sources for that extension: **Frankfurter**
   (`api.frankfurter.dev` — no key, open source, 228 currencies, history back to
   1948, exposes Banxico among providers) or **ExchangeRate-API open access**
   (`open.er-api.com` — no key, daily, attribution). **Google Finance has no
   public API** (shut down in 2012; `GOOGLEFINANCE()` is a Sheets-only formula,
   not callable or redistributable), so it is not an option. `05-prices.md`
   already owns USD/MXN via CMC with a CoinGecko fallback.
6. **Category suggestion (UC-02) — Resolved/deferred.** No suggestion in Phase 1.
   It can land later without a schema change; the simplest non-AI approach is
   deterministic matching against the owner's past note→category history
   (normalized token match, optionally a small TF-IDF/trigram similarity),
   falling back to the most-used category. Embeddings/LLM are optional later.
7. **Transfer note/vocabulary — Resolved.** Transfers may carry a note; no
   dedicated “Transferencia” category or badge is shown. The UI uses the type
   badge, and no badge is rendered when `category_id IS NULL`.
8. **Currency scale — Resolved.** MVP accepts MXN only, rejecting more than 2
   decimal places. When other currencies are enabled later, fiat currencies stay
   at 2 decimals and non-fiat/crypto may use up to the DB's 8 (`DECIMAL(24,8)`
   supports both).
