# 02. Catalogs — Plan

Status: **done** (2026-12-04)
Roadmap ref: `m1.2` — `docs/develop/project/roadmap.md`
Spec inputs: `docs/use-cases-and-research.md` (UC-45, UC-02 read, §3),
`docs/auth.md` (roles/permission matrix), `docs/develop/database/erd.md`,
`docs/develop/UX-UI/UI/navigation-map.md`, and the design-system route docs for
`/admin/catalogs` and `/admin/catalogs/[kind]`.

## Goal

Deliver the three **global** catalogs that feed the rest of Spendly — `assets`,
`categories`, and `custodians` — with `super_admin` create/update/delete and
read-only access for every authenticated `user`. This module makes the app usable
for UC-02 (categorize) and unblocks transactions (m1.3), investments (m1.4) and
prices (m1.5), which all reference these catalogs.

## Scope

- Use cases: **UC-45** (SuperAdmin catalog CRUD), **UC-02** (read categories;
  categorization itself is m1.3).
- In scope: global catalog CRUD (three kinds), validation, duplicate handling,
  delete-in-use protection, audit logging on mutations, backend API + tests, and
  the catalogs frontend slice (routes, guard, adapters, mocks).
- Out of scope:
  - **Catalog entries are global**, not per-user. No `owner_id` on `assets`,
    `categories`, or `custodians` (locked by the ERD and `docs/auth.md`).
  - **No soft-delete** in v1. Catalogs are small and history-bearing; a row that
    is in use is blocked rather than hidden. `custodians.active` exists for
    "retire without deleting"; categories/assets have no active flag.
  - Forecast parameters (UC-45 mentions them) are owned by m1.6 dashboards, not
    this module.
  - The catalog frontend is **not** deferred; this plan includes its slice.
  - **Transactions are untouched.** The transfer-model decision (one row with a
    counterpart vs two linked rows) belongs to m1.3 and is **not relevant here**:
    `0003_catalogs.sql` does not alter `transactions`.

## Dependencies

- Requires: `m1.1` auth (done) — `AuthUser`, `require_role`, problem+json
  `AppError`, request-id/trace logging, migrations pipeline, `.sqlx` offline cache.
- Enables: `m1.3` transactions (categories/custodians), `m1.4` investments
  (assets/custodians), `m1.5` prices (assets).

## Design

### Domain (`features/catalogs/domain/`)

Entities (all global, no `owner_id`):

- `Category { id: Uuid, name: String, counts_as_real_spending: bool,
  created_at, updated_at }`
- `Custodian { id: Uuid, name: String, kind: CustodianType, active: bool,
  created_at, updated_at }`
- `Asset { id: Uuid, symbol: String, class: AssetClass,
  kind: Option<AssetKind>, decimals: u8, created_at, updated_at }`

Enums mirror the DB `CHECK` constraints exactly (DB is the source of truth):

- `CustodianType = Bank | Exchange | Wallet | Cash` (`bank | exchange | wallet |
  cash`)
- `AssetClass = Fiat | Crypto | Commodity | Security` (`fiat | crypto | commodity
  | security`) — the top-level classification used by valuation, liquidity and
  price providers.
- `AssetKind = Coin | Stablecoin | Metal | Stock | Etf | Bond` (`coin |
  stablecoin | metal | stock | etf | bond`) — a refinement of the class, nullable
  for fiat. Locked pairing: crypto → `coin | stablecoin`; commodity → `metal`;
  security → `stock | etf | bond`; fiat → `NULL`. (Stablecoin is a crypto kind,
  not a peer class; gold is a commodity/metal.)
- Each has `as_str()` and `parse(&str) -> Option<Self>` in the same shape as
  `auth::domain::Role` (`apps/backend/src/features/auth/domain/user.rs`).
- `CatalogKind = Categories | Custodians | Assets` for path dispatch; `as_str()`
  returns `categories | custodians | assets`.

Invariants (validated in domain, mirrored client-side, DB `CHECK` where noted):

- `name` is trimmed; non-empty; ≤ 100 chars. Uniqueness is case-insensitive by the
  table collation (`utf8mb4_0900_ai_ci`).
- `symbol` is trimmed and **upper-cased**; 1–20 chars; chars `[A-Z0-9._-]`.
  Unique.
- `decimals` is `0..=8` (the `DECIMAL(24,8)` quantity scale). `AssetClass::Fiat`
  requires exactly `2` (ERD: "2 for fiat"); non-fiat defaults to `8` and allows
  `0..=8`.
- `kind` must be a valid refinement of `class` (the locked pairing above); fiat
  assets must have `kind = NULL`.
- `counts_as_real_spending` defaults to `true` when omitted.
- `active` (custodians) defaults to `true` when omitted.
- `CatalogError` (`thiserror`, no transport deps):
  `NotFound`, `DuplicateName`, `DuplicateSymbol`, `InUse { count: i64 }`,
  `Validation(String)`, `Internal`.

### Application (`features/catalogs/application/`)

Outbound ports in `ports.rs` (async traits, `Arc<dyn …>` injected like auth):

- `CategoryRepository`: `list(filter)`, `find_by_id`, `create`, `update`,
  `delete`, `name_exists`, `usage_count`.
- `CustodianRepository`: same + `type` rename (`kind`).
- `AssetRepository`: same with `symbol_exists`.
- `CatalogFilter { q: Option<String>, active: Option<bool>, limit, offset }`
  (active only applies to custodians).

`CatalogService` use cases (thin orchestration, explicit errors):

- `list_categories(filter)`, `list_custodians(filter)`, `list_assets(filter)`
- `create_category(input)`, `update_category(id, patch)`, `delete_category(id)`
- same six for custodians and assets.
- Validation/normalization helpers: `normalize_name`, `normalize_symbol`,
  `validate_decimals`.
- **Delete-in-use rule (decided: block).** Before deleting, the service asks the
  repository for `usage_count`. If `> 0`, return `CatalogError::InUse { count }`
  and do not delete. Rationale:
  - category/custodian references would otherwise erase or break historical
    attribution; `0004`/`0005` make these FKs `RESTRICT` (MySQL CHECK limitation),
    so the API-level block is mirrored by the database.
  - `investment_ops.asset_id` / `price_snapshots.asset_id` are effectively
    `RESTRICT`, so assets would fail anyway; `balance_snapshots` (m1.4) also
    references assets and custodians and is included in `usage_count` from then on.
  - Blocking is uniform for all three kinds and matches the design-system copy
    "Está en uso en {n} registros." The alternative (explicit confirm + forced
    NULLing) is a data-migration flow, not a catalog action; it is deferred.
  - Deletion is admin-only and rare; the check-then-delete race is accepted for
    v1 (assets still have the FK backstop; categories/custodians rely on the
    application check). If this ever needs to be airtight, the delete becomes a
    conditional `DELETE … WHERE NOT EXISTS (…)` in a transaction.

### Adapters (`features/catalogs/adapters/`)

- `http/`:
  - `dto.rs`: request/response DTOs only (never serialize domain entities).
  - `handlers.rs`: thin handlers — `Path`/`Query`/`Json` → service → DTO.
  - `mod.rs`: routers, `impl From<CatalogError> for AppError`.
  - All writes call `auth.require_role(Role::SuperAdmin)?` (see Merge-agent
    additions; auth currently keeps `require_super_admin` private).
  - Reads use `AuthUser` only (any active role).
- `persistence.rs`: MySQL repositories with compile-time checked `query!` /
  `query_as!`, row structs → domain `TryFrom`, unique violations mapped per repo
  (`is_unique_violation()` → `DuplicateName` / `DuplicateSymbol`). Optional filters
  use a static `query_as!` with a sentinel `q = ""` / `active IS NULL` pattern to
  stay compile-checked; `QueryBuilder` only if the filter set grows.

### Config additions

None. No new environment variables or secrets for this module.

### Merge-agent additions (do not edit shared files inside this slice)

- `apps/backend/src/features/mod.rs`: `pub mod catalogs;`
- `apps/backend/src/shared/state.rs`: add `pub catalogs: Arc<CatalogService>` to
  `AppState`.
- `apps/backend/src/main.rs`: `let catalogs = catalogs::build(pool.clone());`,
  add it to `AppState`.
- `apps/backend/src/shared/router.rs`: merge
  `features::catalogs::adapters::http::router()` into `api_v1()`.
- `apps/backend/src/features/auth/adapters/http/`: expose the role guard, e.g.
  `impl AuthUser { pub fn require_role(&self, role: Role) -> Result<(), AppError> }`
  (extracted from the current private `require_super_admin`), and re-export it.
  Catalogs must **not** duplicate the guard or the `AuthUser` extractor.
- `apps/backend/src/features/catalogs/mod.rs`: `pub fn build(pool: MySqlPool) ->
  Arc<CatalogService>` (feature-owned).
- `apps/backend/Cargo.toml`: **no new dependencies** (uuid, chrono, serde,
  sqlx, async-trait, thiserror are present). No `regex`; symbol validation is a
  char check.
- `.sqlx/`: regenerate/commit the offline cache (`cargo sqlx prepare
  --workspace`); CI already sets `SQLX_OFFLINE=true`.
- Frontend shared surface (see Frontend slice): `lib/api/client.ts` (or an
  exported `request` from the auth client), `components/organisms/admin-template.tsx`,
  `app/(app)/admin/layout.tsx`, `app/403/page.tsx`, MSW + Vitest dev
  dependencies/scripts. These are declared here so parallel agents do not touch
  them.

## Data model

`0003_catalogs.sql` is the module's **only** migration. `0001_init` already
creates the three tables with UUID PKs, unique keys, and the type `CHECK`s, so
this migration is focused: timestamps, the asset `class`/`kind` split, checks and
seeds:

1. Add `updated_at` to all three catalogs, matching the standard
   (`TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP`,
   after `created_at`).
2. **Asset taxonomy (locked):** rename and split the existing `assets.type`:
   `CHANGE COLUMN type class VARCHAR(20) NOT NULL`,
   `ADD COLUMN kind VARCHAR(20) NULL AFTER class`;
   `DROP CHECK assets_type_check`; then add
   `assets_class_check CHECK (class IN ('fiat','crypto','commodity','security'))`
   and a composite
   `assets_kind_check CHECK (
     (class = 'fiat' AND kind IS NULL)
     OR (class = 'crypto' AND kind IN ('coin','stablecoin'))
     OR (class = 'commodity' AND kind = 'metal')
     OR (class = 'security' AND kind IN ('stock','etf','bond')))`.
   No production data exists, so the rewrite is safe.
3. Add `assets_decimals_check CHECK (decimals BETWEEN 0 AND 8)` so the DB mirrors
   the domain invariant.
4. Seed the default global entries from the workbook with fixed UUIDs via
   `UUID_TO_BIN('<uuid>')` and `INSERT IGNORE` (idempotent; unique keys do not
   collide with a user-created row of the same name/symbol):
   - categories: `Necesario`, `Opcional`, `Extraordinario`, `Cultura`
     (`counts_as_real_spending = 1`).
   - custodians: `Revolut` (bank), `Mercado Pago` (wallet), `Bitso` (exchange),
     `Tangem` (wallet), `MEXC` (exchange), `Phantom` (wallet); `active = 1`.
   - assets: `MXN`/`USD` (class `fiat`, kind `NULL`, 2),
     `BTC`/`ETH`/`TRX`/`XLM`/`LINK` (class `crypto`, kind `coin`, 8),
     `USDC`/`USDT` (class `crypto`, kind `stablecoin`, 8),
     `PAXG`/`XAUT` (class `commodity`, kind `metal`, 8).

Notes:

- **No `owner_id` is added** to any catalog (global by design/ERD).
- No change to `transactions` or `investment_ops`; the m1.3 transfer model is out
  of scope. Asset references stay `RESTRICT`; category/custodian references are
  later changed to `RESTRICT` by `0004`/`0005` (MySQL 8.4 forbids CHECK
  constraints on columns with `SET NULL` actions). Delete-in-use is blocked by the
  API either way.
- Seeds mean `#[sqlx::test]` databases already contain the defaults; tests use
  distinct names/symbols (e.g. `Test Category`, `TST`) rather than deleting seeds.

## API

Base: `/api/v1`. JSON, snake_case, RFC 3339 timestamps. `{kind} ∈ {categories,
custodians, assets}` and is registered as three concrete Axum routes (the
design-system `{kind}` placeholder maps 1:1). Unknown paths/kind → framework 404
`not_found`; the frontend renders `/404` for an unknown `[kind]`.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| GET | `/api/v1/categories` | auth (`user`, `super_admin`) | read for forms; filters `q`, `limit`, `offset`; no `usage_count` |
| GET | `/api/v1/custodians` | auth | same + `active=true\|false` |
| GET | `/api/v1/assets` | auth | same; `q` matches `symbol` |
| GET | `/api/v1/admin/catalogs/{kind}` | `super_admin` | admin list; same filters + `active` (custodians only); includes `usage_count` |
| POST | `/api/v1/admin/catalogs/{kind}` | `super_admin` | create; `201` + body; `409` duplicate; `422` validation |
| PATCH | `/api/v1/admin/catalogs/{kind}/{id}` | `super_admin` | partial update; at least one field; `404`/`409`/`422` |
| DELETE | `/api/v1/admin/catalogs/{kind}/{id}` | `super_admin` | `204`; `409 catalog_in_use` when referenced |

**Who consumes which endpoint (planned, by wave):**

- The authenticated read endpoints are for feature forms, not the admin slice:
  Wave 2 transactions UI (`/categories`, `/custodians`), Wave 2 investments UI
  (`/assets`, `/custodians`), and Wave 3 imports UI (`/categories` for bulk
  assignment, plus name resolution for custodians/assets).
- The admin catalogs UI uses `/admin/catalogs/{kind}` because it needs
  `usage_count` and the super_admin aggregate view. The user-facing read views
  intentionally omit `usage_count` so regular users cannot infer other users’
  activity volume.

List contract (all list endpoints):

- Query: `q` (optional, ≤ 100 chars, case-insensitive contains; symbol for
  assets), `active` (custodians only; rejected as `validation_error` for other
  kinds), `limit` (default 100, max 500), `offset` (default 0).
- Order: categories/custodians by `name ASC`; assets by `symbol ASC`.
- Response envelope:
  ```json
  { "items": [ /* views */ ], "total": 11, "limit": 100, "offset": 0 }
  ```
- Read view: `{ id, name|symbol, counts_as_real_spending|type|class|kind|decimals,
  active?, created_at, updated_at }` (custodians expose `type`; assets expose
  `class` and nullable `kind`). Admin view adds `usage_count` (aggregate across all
  users' `transactions` + `investment_ops`, plus `price_snapshots` for assets and
  **`balance_snapshots` once m1.4 lands**; only exposed to `super_admin`, never on
  user reads, to avoid leaking other users' activity volume).

Request bodies (`#[serde(deny_unknown_fields)]` on every DTO):

```json
// POST/PATCH categories
{ "name": "Hogar", "counts_as_real_spending": true }
// POST/PATCH custodians
{ "name": "Nu", "type": "bank", "active": true }
// POST/PATCH assets
{ "symbol": "SOL", "class": "crypto", "kind": "coin", "decimals": 8 }
{ "symbol": "PAXG", "class": "commodity", "kind": "metal", "decimals": 8 }
{ "symbol": "MXN", "class": "fiat", "kind": null, "decimals": 2 }
```

PATCH accepts any subset of the writable fields; omitted fields are unchanged.
Custodian `type` is a reserved word in Rust, so its DTO field is
`custodian_type` with `#[serde(rename = "type")]`. Asset DTOs use explicit
`class` + `kind` (no rename).

Stable problem codes (RFC 9457, via `AppError`):

| Code | Status | When |
| --- | --- | --- |
| `catalog_not_found` | 404 | id does not exist (or was already deleted) |
| `duplicate_catalog_name` | 409 | category/custodian name already exists (case-insensitive) |
| `duplicate_asset_symbol` | 409 | asset symbol already exists (after upper-casing) |
| `catalog_in_use` | 409 | delete blocked; detail includes the usage count |
| `validation_error` | 422 | bad name/symbol/decimals/class/kind (incl. invalid class↔kind pairing), empty PATCH, unsupported filter |
| `forbidden` | 403 | non-`super_admin` on a write/admin route |
| `missing_token` / `invalid_token` | 401 | from `AuthUser` |
| `internal_error` | 500 | opaque; cause logged with `trace_id` |

## Security

- **AuthZ:** reads require an authenticated user (any role); every mutation and
  the admin list call `auth.require_role(Role::SuperAdmin)`. The server is the
  source of truth; hiding buttons is not security.
- **No mass assignment:** one explicit DTO per kind and operation, unknown fields
  rejected. No `serde(flatten)` catch-alls.
- **No cross-user leakage:** catalogs are global, but `usage_count` aggregates
  other users' rows and is therefore returned only on `super_admin` admin lists.
- **Validation:** domain-level normalization/limits; DB `CHECK`s mirror enums;
  duplicate detection relies on unique keys plus friendly mapping, not only
  pre-checks.
- **Errors:** no SQL/stack leaks; `sqlx::RowNotFound` → 404 per standard.
- **Audit log (§8.4):** on each successful mutation, emit a structured event
  `tracing::info!(target: "audit", actor_id = %auth.id, action = "catalog.create|
  update|delete", target_kind, target_id, result = "success", trace_id =
  request_id::current())`. On rejected deletes (`catalog_in_use`) log the same
  fields with `result = "denied"` and the count; never log secrets. **Structured
  logging is the Phase 1 audit trail (locked);** no persistent `audit_log` table
  is added now.
- **Secrets:** none introduced; no new env vars. No catalog data is secret.
- **Rate limiting:** the existing global mutation limiter still applies; no
  per-route limiter is added here.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/catalogs/{unit,integration,e2e}`, wired from
`tests/features.rs` via `#[path]` like auth.

Unit (`unit/` / in-module):

- given `"  Hogar  "`, when creating a category, then the name is stored trimmed
  as `"Hogar"`. (UC-45)
- given an existing name with different case, when creating, then
  `duplicate_catalog_name`. (UC-45)
- given an empty or >100-char name, when creating, then `validation_error`.
- given `" sol "`, when creating an asset, then the symbol is `"SOL"`.
- given symbols like `BTC`, `USDT.TRC20`, `BTC-USD`, `WBTC_ETH` (the locked
  `[A-Z0-9._-]` charset), then they are accepted; a symbol with any other
  character or length outside 1–20 → `validation_error`.
- given `class = "fiat", kind = "coin"` or `kind = "stablecoin"` on a
  non-crypto class, then `validation_error` (locked pairing); given
  `class = "fiat", decimals = 8`, then `validation_error`; given
  `decimals = 9`, then `validation_error`. (UC-45)
- given `counts_as_real_spending` omitted, then it defaults to `true`.
- given an unknown `CustodianType`/`AssetClass`/`AssetKind` string, then `parse` returns
  `None` (mirrors the DB `CHECK`).
- given `usage_count > 0`, when deleting, then `CatalogError::InUse` and the
  repository delete is not called.
- given an asset/custodian referenced only by `balance_snapshots` (wired when
  m1.4 lands), when deleting, then `409 catalog_in_use` and the row remains; the
  usage aggregate query includes `balance_snapshots`.

Integration (`#[sqlx::test(migrations = "./migrations")]`):

- given a `user`, when calling each admin catalog write, then `403 forbidden`;
  when reading `/api/v1/{kind}`, then `200`. (UC-45)
- given a `super_admin`, when creating a category/custodian/asset, then `201`
  and the row is persisted. (UC-45)
- given a duplicate name (case-insensitive), when creating, then `409
  duplicate_catalog_name`; duplicate symbol → `409 duplicate_asset_symbol`.
- given a partial PATCH, when updating, then only the supplied fields change.
- given an unused catalog row, when deleting, then `204` and it is gone.
- given a category referenced by a `transactions` row, when deleting, then `409
  catalog_in_use` and the row remains. Same for a custodian referenced by
  `transactions`/`investment_ops`, and an asset referenced by `investment_ops`
  (or `price_snapshots`). (UC-45)
- given `q`, `active`, `limit`, `offset`, when listing, then filtering,
  ordering, and the envelope (`items`, `total`, `limit`, `offset`) are correct;
  user reads omit `usage_count`.
- given a non-existent id, when PATCH/DELETE, then `404 catalog_not_found`.
- given seeded catalogs, when listing, then the defaults are present and totals
  include them.

E2E (Playwright): **deferred until the frontend slice integrates in Wave 4**
(state it in the roadmap; no Playwright flow in this module's first pass).

Frontend tests (Vitest; see Frontend slice): schema normalization, error→copy
mapping, and MSW-backed list/create/update/delete + 403 + in-use 409 states.

## Tasks

- [ ] Write failing BDD tests (unit + integration) for the scenarios above.
- [ ] Add `0003_catalogs.sql` (updated_at, decimals check, seeds).
- [ ] Domain: entities, enums (`CustodianType`, `AssetClass`, `AssetKind`,
      `CatalogKind`),
      invariants, `CatalogError`.
- [ ] Application: ports (`Category/Custodian/AssetRepository`, `CatalogFilter`)
      and `CatalogService` use cases.
- [ ] Persistence: MySQL repositories with `query!`/`query_as!`, unique mapping,
      usage counts, list filters.
- [ ] HTTP: DTOs (`deny_unknown_fields`), handlers, routers,
      `From<CatalogError> for AppError`, `require_role(SuperAdmin)`.
- [ ] Audit log events on mutations/rejected deletes.
- [ ] Run `cargo sqlx prepare --workspace`, commit `.sqlx/`.
- [ ] Green unit + integration tests against real MySQL.
- [ ] Merge-agent additions (mod/state/main/router/guard export).
- [ ] Frontend slice: routes, guard, api adapter, domain schemas, UI, MSW tests.
- [ ] Update roadmap `m1.2` status; conventional commits on `develop`.

## Acceptance criteria

- `0003_catalogs.sql` applies cleanly on top of `0001`/`0002`, is idempotent for
  seeds, and does **not** add `owner_id` to catalogs or alter `transactions`.
- `user` reads all three catalogs (`200`); every write returns `403`.
- `super_admin` can create, list, update, and delete all three kinds.
- Duplicate names/symbols return `409` with the stable codes; delete-in-use
  returns `409 catalog_in_use` and never silently NULLs references.
- Admin list returns `usage_count`; user lists do not.
- No SQL/stack traces leak; problem+json codes match the table above.
- `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` green;
  `SQLX_OFFLINE=true cargo check` works with committed `.sqlx/`.
- Frontend: `/admin/catalogs` and `/admin/catalogs/[kind]` render for
  `super_admin`, show the `/403` page for `user`, and pass Vitest + MSW tests.
- Transfer-model decisions remain untouched.

## Frontend slice

Contracts are defined by the API table above; the API adapter is typed from it and
uses MSW mocks until the Wave-4 backend integration.

### Routes and guard

- `apps/frontend/src/app/(app)/admin/layout.tsx` — `AdminLayout`: while auth is
  loading show `SplashGate`; if `user.role !== "super_admin"`, render the `/403`
  page (no silent redirect, per navigation-map §1); otherwise wrap children in
  `AdminTemplate`.
- `apps/frontend/src/app/(app)/admin/catalogs/page.tsx` — `Catálogos` landing:
  `PageHeader` + `Tabs` (Categorías / Custodios / Activos) that deep-link to
  `[kind]`; default tab `categories`.
- `apps/frontend/src/app/(app)/admin/catalogs/[kind]/page.tsx` — one catalog:
  validates `kind` against `CATALOG_KINDS`, renders `/404` for unknown kinds;
  otherwise `PageHeader`, `Breadcrumb`, `CatalogTable` and the create/edit
  `CatalogForm` (Dialog on desktop, Drawer on mobile).
- `apps/frontend/src/app/403/page.tsx` — `ErrorPageTemplate` + Spanish copy
  ("No tienes permiso para ver esta sección."), used by the admin guard.
- Add the admin nav entry only for `super_admin` (already present in
  `components/organisms/nav-items.ts`; ensure the shell filters by role).

### Feature module

```text
apps/frontend/src/features/catalogs/
  domain/
    catalog.ts        // CatalogKind, entity types, labels, guards
    schemas.ts        // zod: names/symbols/decimals/enums, Spanish messages
  api/
    types.ts          // request/response DTOs mirroring the API table
    client.ts         // typed fetch: read + admin CRUD (uses shared request)
    errors.ts         // problem code → Spanish copy
    msw.ts            // MSW handlers (tests/Wave-4 mocks)
  ui/
    catalog-page.tsx
    catalog-table.tsx // CatalogTable
    catalog-form.tsx  // CatalogForm
    catalog-kind-tabs.tsx
    catalog-delete-dialog.tsx
    catalog-copy.ts
```

- `api/client.ts` calls `GET /api/v1/{kind}` for user reads and
  `/api/v1/admin/catalogs/{kind}` for admin list/CRUD; it is the only place that
  knows the HTTP shape. It reuses the shared fetch/`ApiError` helper (Merge-agent
  addition) so 401 refresh/session handling stays consistent with auth.
- `domain/schemas.ts` mirrors backend validation (trim, name ≤ 100, symbol
  upper-case 1–20 with `[A-Z0-9._-]`, decimals 0–8 and fiat = 2, enum values) with
  Spanish messages. The backend stays authoritative.
- UI composes existing shadcn primitives and shared atoms/molecules:
  `AdminTemplate` (new shared organism/template), `PageHeader`, `Tabs`,
  `DataTable`, `DropdownMenu`, `Dialog`, `Drawer`, `ConfirmDialog`,
  `AlertDialog`, `Button`, `Field`, `Input`, `Select`, `Toast`, `Skeleton`,
  `EmptyState`, `ErrorState`.
- Delete UX: `CatalogTable` shows `usage_count` from the admin list and disables
  "Eliminar" when `> 0`; if the server still returns `409 catalog_in_use`, the
  `ConfirmDialog`/toast shows "Está en uso en {n} registros."
- Guard behavior for API errors: `403` from a write shows a permission toast and
  leaves data untouched; `401` falls back to the existing session-refresh flow.
- Mock strategy: MSW handlers in `api/msw.ts` cover list (including seeded
  defaults), create/update/delete, duplicate `409`, in-use `409`, and `403`.
  Vitest unit/integration tests use them; no runtime env flag ships to production.

## Deviations

- Backend HTTP integration tests use `tower` as a **dev-dependency** for
  `Router::oneshot`; no runtime dependency was added.
- `AuthUser::require_role` (a small role-guard helper) was added to the auth
  extractor; auth behaviour is unchanged.
- The admin users view shows “Creado —”: the current auth `UserResponse` does not
  expose `created_at`. That is an auth-feature follow-up, out of m1.2.
- Delete confirmation uses a feature-local `CatalogDeleteDialog` (AlertDialog)
  because the shared `ConfirmDialog` cannot disable its confirm action; behaviour
  (impact count + blocked when in use) matches the design.
- The admin catalogs UI calls `/api/v1/admin/catalogs/{kind}` only (it needs
  `usage_count`). The user-facing read endpoints are consumed from Wave 2 on by
  the transactions/investments forms, and in Wave 3 by the imports UI.
- `/403` ships at the top-level route per the navigation route table; the
  suggested tree’s `forbidden/page.tsx` naming is not used.
- Playwright e2e remains deferred to Wave 4.

## Decisions (resolved before execution)

1. **Delete-in-use = block (409)**, not force-delete. Preserves historical
   category/custodian attribution; assets are `RESTRICT`, and m1.3/m1.4 make the
   category/custodian FKs `RESTRICT` too for the CHECK constraint to exist.
2. **Reads at `/api/v1/{kind}`; admin CRUD at `/api/v1/admin/catalogs/{kind}`.**
   Keeps user-facing forms on a simple read contract and keeps aggregate
   `usage_count` behind `super_admin`.
3. **Seed the default workbook catalogs in `0003`** with fixed UUIDs and
   `INSERT IGNORE`, so a fresh install is usable and UC-02 works immediately.
4. **Global catalogs, no `owner_id`, no soft-delete.** Locked by the ERD and
   `docs/auth.md`; custodians retire via `active`.
5. **No new deps/config.** Reuse auth's extractor/guard and the existing stack.
6. **Asset taxonomy (locked):** two-level `class` + `kind` with DB `CHECK`s (see
   Design). `type` is renamed to `class` and `kind` is added in `0003`; stablecoin
   is a crypto kind and gold is a commodity/metal. No production data, safe
   rewrite.
7. **Seed list and decimals (locked):** categories `Necesario`, `Opcional`,
   `Extraordinario`, `Cultura`; custodians `Revolut` (bank), `Mercado Pago`
   (wallet), `Bitso`/`MEXC` (exchange), `Tangem`/`Phantom` (wallet); assets
   `MXN`/`USD` (fiat, 2), `BTC`/`ETH`/`TRX`/`XLM`/`LINK` (crypto/coin, 8),
   `USDC`/`USDT` (crypto/stablecoin, 8), `PAXG`/`XAUT` (commodity/metal, 8).
   Decimal rule: fiat 2, everything else 8.
8. **Category spending flags (locked):** all four seed categories ship with
   `counts_as_real_spending = 1`.
9. **Audit = structured logging (locked).** Phase 1 emits `tracing` audit events;
   no persistent `audit_log` table is added.
10. **`usage_count` is extended for `balance_snapshots` (locked).** From m1.4 on,
    asset/custodian usage counts include `balance_snapshots`; coordinate the SQL in
    m1.4 (catalog persistence owns the aggregate query, no cross-feature adapter
    reach-in).
11. **Admin catalogs UX = design-system tabs (locked):** `/admin/catalogs` with
    tabs deep-linking to `/admin/catalogs/{kind}` (default `categories`).
12. **Asset symbol charset (locked):** `[A-Z0-9._-]`, 1–20 chars, upper-cased
    (symbols have varied shapes; this set covers them).

## Open questions

None blocking before execution. All items previously listed here are resolved
above.
