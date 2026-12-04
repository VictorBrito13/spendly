# Architecture (system design) — Proposal

Status: **proposed** (2026-12-03). Architecture and contracts only; visual design is
deferred (see `docs/develop/project/plans/01-auth.md`).

Sources: `docs/navigation-map.md` (routes, roles, global states),
`docs/use-cases-and-research.md` (use cases, data model draft, research topics).

> **Assumptions.** The repo documents `docs/develop/project/roadmap.md`,
> `docs/auth.md` and `docs/development-standard.md` were not available while writing
> this. Anything that depends on them is marked **(assumption)** and should be checked
> against those files. Decisions that are still open are collected in §15.

Conventions (same as the navigation map):
- Routes, code identifiers, API fields and database names are **English**; user-facing
  copy is **Mexican Spanish**.
- Phase tags `V2` / `V3` follow the roadmap. Unmarked items are Phase 1 (MVP).
- Money is always an exact decimal (`rust_decimal` in Rust, `NUMERIC` in PostgreSQL,
  decimal strings on the wire). Never `f64`.

---

## 1. Goals and constraints

| Goal | Consequence for the design |
| --- | --- |
| Replace the Google Sheets workbook "Gastos" | The calculation engine must reproduce the workbook's indicators (golden tests, §10). |
| Read-only access to Mercado Pago, Bitso and public wallet addresses | Sync runs in a **separate worker**; credentials are encrypted and never leave the server; no write scopes are ever requested. |
| Installable mobile-first PWA | App shell is cacheable; offline fallback in Phase 1, queued writes in V2 (as in the navigation map). |
| Rust backend, Next.js frontend | Strict API contract between them (OpenAPI), generated TypeScript types. |
| Private app, roles `user` and `super_admin` | Every query is scoped by `user_id`; admin routes are guarded server-side. |
| Small team, low operating cost | One VPS, one PostgreSQL, two Rust processes. No message broker, no Kubernetes. |

Non-goals for now: native apps, multi-tenant organizations, any money movement,
real-time collaboration.

---

## 2. Architecture overview

```mermaid
flowchart LR
  subgraph Client["Client: installable PWA"]
    UI["Next.js app<br/>shadcn/ui"]
    SW["Service worker<br/>Serwist"]
    IDB[("IndexedDB<br/>cache + write queue")]
    UI --- SW
    UI --- IDB
  end
  subgraph Server["Server: Docker"]
    Proxy["Reverse proxy<br/>HTTPS"]
    API["Rust API<br/>Axum /api/v1"]
    Worker["Rust worker<br/>scheduled sync"]
    DB[("PostgreSQL")]
    Proxy --> API
    API --> DB
    Worker --> DB
  end
  UI -->|"HTTPS + Bearer"| Proxy
  API -.->|"sync now"| Worker
  Worker -->|"read-only"| MP["Mercado Pago"]
  Worker -->|"read-only, IP allowlist"| Bitso["Bitso"]
  Worker -->|"public addresses"| Chains["Explorers / RPC"]
  Worker --> Prices["Price + FX providers"]
```

### 2.1 Runtime components

| Component | Responsibility | Phase |
| --- | --- | --- |
| **Frontend (Next.js, App Router)** | UI, client-side routing guards, API client, offline UX. | 1 |
| **API service (Rust, Axum)** | Auth, CRUD, imports, calculations, admin. Stateless; horizontally scalable in principle. | 1 |
| **PostgreSQL** | Single source of truth. Also stores the job queue (see worker). | 1 |
| **Worker (Rust)** | Scheduled and on-demand syncs, price and FX refresh, recurring reminders. Same codebase as the API, different entry point. | 2 |
| **Reverse proxy** | TLS, compression, security headers, static caching. | 1 |
| **Secrets store** | Encrypted columns (envelope encryption) holding provider credentials. | 2 |
| **Push service** | Web Push (VAPID) for reminders. | 2 |

The worker is **not** a separate product: it is a second binary target of the same
Cargo workspace. The "sync now" button writes a job row; the worker picks it up
(`SELECT … FOR UPDATE SKIP LOCKED`). This avoids a broker while keeping API latency
independent from provider latency.

---

## 3. Backend structure (Rust workspace)

```text
apps/backend/
  Cargo.toml                 # workspace
  crates/
    domain/                  # pure logic: money, calculations, rules. No I/O.
    db/                      # SQLx queries, migrations, repositories
    api/                     # Axum routes, extractors, DTOs, OpenAPI (utoipa)
    integrations/            # provider adapters behind a common trait
    worker/                  # scheduler, job runner, sync orchestration
    shared/                  # config, errors, tracing, crypto helpers
```

Dependency direction: `api` and `worker` → `db`, `integrations`, `domain`, `shared`.
`domain` depends on nothing but `rust_decimal` and `chrono`. This keeps every financial
rule unit-testable without a database.

### 3.1 Domain modules

| Module | Owns | Phase |
| --- | --- | --- |
| `auth` | users, sessions, password hashing, roles | 1 |
| `catalogs` | categories, custodians, assets (global, admin-managed) | 1 |
| `transactions` | income / expense / transfer records | 1 |
| `investments` | operations, cost basis, PNL | 1 |
| `portfolio` | balances per asset and custodian, valuation | 1 |
| `insights` | monthly savings, KPIs, forecast | 1 |
| `imports` | upload, parse, preview, dedupe, confirm | 1 |
| `integrations` | sync sources, credentials, runs | 2 |
| `reconciliation` | calculated vs real balances, adjustments | 2 |
| `recurring` | subscriptions, reminders | 2 |
| `exports` | CSV, encrypted backup | 2 |
| `budgets`, `goals`, `comparison`, `capture` | per the use-case table | 3 |

---

## 4. API design

REST over HTTPS, JSON, base path `/api/v1`.

### 4.1 Conventions

| Topic | Rule |
| --- | --- |
| Auth | `Authorization: Bearer <access token>`; refresh via httpOnly cookie. |
| Errors | `application/problem+json` with a stable machine `code` (for example `email_taken`, `last_super_admin`) and a human `detail`. The frontend maps `code` to Spanish copy. |
| Pagination | Cursor-based: `?limit=50&cursor=…`; response `{ items, next_cursor }`. |
| Filtering | Query params on list endpoints (`from`, `to`, `category`, `source`, `q`). |
| Money | Decimal strings (`"1234.50"`) plus an explicit `currency`. |
| Dates | ISO 8601 (`YYYY-MM-DD` for dates, UTC timestamps otherwise). The UI formats for `es-MX`. |
| Idempotency | `Idempotency-Key` header on `POST` create endpoints, required for queued offline writes (V2). |
| Versioning | URL prefix; breaking changes create `/v2`. |
| Contract | OpenAPI generated from the Rust handlers (`utoipa`); TypeScript types generated from it in CI so the two sides cannot drift. |
| Rate limiting | Per IP on `/auth/*`; per user elsewhere. 429 includes `Retry-After`. |

### 4.2 Endpoints

**Auth**

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/auth/register` | Create a `user` account. |
| POST | `/auth/login` | Email and password → access token + refresh cookie. |
| POST | `/auth/refresh` | Rotate refresh cookie, issue a new access token. |
| POST | `/auth/logout` | Revoke the current session **(assumption)**. |
| POST | `/auth/password` | Change password; revokes all sessions. |
| GET | `/auth/me` | Current user and role **(assumption)**. |

**Personal finance**

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/dashboard?month=YYYY-MM` | One aggregate payload for the Panel. |
| GET, POST | `/transactions` | List with filters; create. |
| GET, PATCH, DELETE | `/transactions/{id}` | Detail, edit, delete. |
| GET | `/investments/portfolio` | Holdings by asset and by custodian, valuation, PNL. |
| GET, POST | `/investments/operations` | List; create. |
| GET, PATCH, DELETE | `/investments/operations/{id}` | Detail, edit, delete. |
| GET | `/insights/savings?from&to` | Monthly savings table, 6- and 12-month summaries. |
| GET | `/insights/kpis` | KPI set from the workbook's Insights tab. |
| GET, PUT | `/insights/forecast-params` | Editable forecast parameters. |
| GET | `/insights/forecast` | Three scenarios and the 12-month projection. |
| GET | `/catalogs/{kind}` | Read-only catalogs (`categories`, `custodians`, `assets`). |
| GET, PATCH | `/me/preferences` | Base currency, month start. |

**Imports**

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/imports` | Multipart upload; returns the import with parsed rows. |
| GET | `/imports` | History. |
| GET | `/imports/{id}` | Preview: rows, duplicates, rejects. |
| PATCH | `/imports/{id}/rows` | Bulk category / skip decisions. |
| POST | `/imports/{id}/confirm` | Commit; returns totals. |
| DELETE | `/imports/{id}` | Discard a pending import. |

**Administration** (`super_admin` only)

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/admin/users` | List users. |
| PATCH | `/admin/users/{id}` | Change role, activate or deactivate. Returns 409 `last_super_admin` if it would remove the last active super admin. |
| GET, POST | `/admin/catalogs/{kind}` | List; create. |
| PATCH, DELETE | `/admin/catalogs/{kind}/{id}` | Edit; delete (409 with usage count when in use). |

**V2 / V3** (shape only; detailed when scheduled)

| Method | Path | Phase |
| --- | --- | --- |
| GET | `/integrations` | 2 |
| GET, PUT, DELETE | `/integrations/{source}` (credentials are write-only) | 2 |
| POST | `/integrations/{source}/sync` | 2 |
| GET | `/integrations/{source}/runs` | 2 |
| GET, POST | `/reconciliation`, `/reconciliation/adjustments` | 2 |
| GET, POST, PATCH, DELETE | `/recurring`, `/recurring/{id}` | 2 |
| POST, GET | `/exports`, `/exports/{id}` | 2 |
| GET, POST, PATCH, DELETE | `/budgets`, `/goals` | 3 |
| GET | `/comparison` | 3 |
| POST | `/captures` | 3 |
| POST, DELETE | `/me/push-subscriptions` | 2 |

---

## 5. Data model

The draft in `docs/use-cases-and-research.md` §3 is the starting point. Changes needed
to match the navigation map and roles:

- **`categories`, `custodians`, `assets` are global catalogs** managed by `super_admin`
  (the map has `/admin/catalogs`). Users read them but cannot edit them. Everything else
  carries a `user_id`.
- Add `users`, `refresh_tokens`, `imports`, `import_rows`, `push_subscriptions`,
  `audit_log`.
- `forecast_params` and `adjustments` are per user.

```mermaid
erDiagram
  USERS ||--o{ REFRESH_TOKENS : has
  USERS ||--o{ TRANSACTIONS : owns
  USERS ||--o{ INVESTMENT_OPS : owns
  USERS ||--o{ BALANCE_SNAPSHOTS : owns
  USERS ||--o{ ADJUSTMENTS : has
  USERS ||--o{ IMPORTS : uploads
  USERS ||--o{ SYNC_SOURCES : configures
  USERS ||--o{ FORECAST_PARAMS : sets
  CATEGORIES ||--o{ TRANSACTIONS : classifies
  CUSTODIANS ||--o{ TRANSACTIONS : holds
  CUSTODIANS ||--o{ INVESTMENT_OPS : holds
  CUSTODIANS ||--o{ BALANCE_SNAPSHOTS : at
  ASSETS ||--o{ INVESTMENT_OPS : traded
  ASSETS ||--o{ BALANCE_SNAPSHOTS : counted
  ASSETS ||--o{ PRICE_SNAPSHOTS : priced
  IMPORTS ||--o{ IMPORT_ROWS : contains
  SYNC_SOURCES ||--o{ SYNC_RUNS : executes
  USERS {
    uuid id PK
    text email UK
    text password_hash
    text role "user | super_admin"
    bool active
  }
  TRANSACTIONS {
    uuid id PK
    uuid user_id FK
    date date
    text type "income | expense | transfer"
    numeric amount
    text currency
    uuid category_id FK
    uuid custodian_id FK
    text source
    text external_id "UNIQUE with user_id and source"
    text status "pending | confirmed"
  }
  INVESTMENT_OPS {
    uuid id PK
    uuid user_id FK
    date date
    uuid asset_id FK
    text type "buy | sell | transfer"
    numeric quantity
    numeric fiat_amount
    numeric price_usd
    numeric fee_usd
    uuid custodian_id FK
  }
```

### 5.1 Data rules

| Rule | Reason |
| --- | --- |
| `UNIQUE (user_id, source, external_id)` on `transactions` and `investment_ops` | Makes every sync and import idempotent. |
| Transfers are their own `type` and are excluded from spending, income and savings rate | Matches the navigation map ("never counted as spending") and avoids double counting between custodians. |
| Asset sales are not income | Matches the workbook ("El ingreso no incluye ventas de activos"). |
| Soft state, not soft delete, for imports | A discarded import keeps its audit row; transactions are hard-deleted after confirmation in the UI. |
| Catalog rows in use cannot be deleted silently | The server returns the usage count; the UI asks for confirmation. |
| Every user-owned query filters by `user_id` | Enforced in the repository layer and covered by tests; consider PostgreSQL row-level security as defense in depth. |
| Prices and FX are stored as snapshots | Past valuations stay reproducible even if a provider later changes. |

---

## 6. Key flows

### 6.1 Boot and session refresh

The access token lives **in memory only** (navigation map §4.1), so every cold start
begins with a refresh.

```mermaid
sequenceDiagram
  participant B as Browser (PWA)
  participant A as API
  B->>A: POST /auth/refresh (httpOnly cookie)
  alt refresh cookie valid
    A-->>B: 200 access token + rotated cookie
    Note over B: token kept in memory only
    B->>A: GET /auth/me
    A-->>B: user, role
    B->>B: render app shell
  else missing or invalid
    A-->>B: 401
    B->>B: redirect to /login?next=path
  end
```

While this resolves, the app shows the splash gate ("Booting" state in the map).

### 6.2 Sync run (V2)

```mermaid
sequenceDiagram
  participant T as Scheduler or user
  participant W as Worker
  participant P as Provider (read-only)
  participant D as Database
  T->>W: trigger sync(source)
  W->>D: open sync_run, load cursor, decrypt secret
  W->>P: fetch items since cursor
  P-->>W: raw items
  W->>W: normalize to transactions / investment_ops
  W->>D: upsert by (user, source, external_id)
  W->>D: flag transfer candidates, mark status pending
  W->>D: close sync_run (new, errors), save cursor
```

Imported rows arrive as `status = pending` so the user approves categories in bulk
(use case UC-14). Transfer candidates (a Bitso withdrawal and the matching deposit)
are proposed, not applied automatically (UC-15).

### 6.3 Import review (Phase 1)

1. `POST /imports` stores the file transiently, parses it, and creates `imports` plus
   `import_rows` with a per-row status: `new`, `duplicate`, `invalid`.
2. The UI shows the preview at `/imports/[id]`; the user adjusts categories in bulk.
3. `POST /imports/{id}/confirm` inserts the accepted rows in one transaction. A second
   confirm is a no-op (idempotent).
4. The response carries totals and rejected rows for the confirmation screen.

The raw file is deleted after confirm or discard; only the parsed rows and counts are
kept.

### 6.4 Offline write (V2)

1. The form saves to the IndexedDB queue with a client-generated `Idempotency-Key`.
2. On `online` or app foreground, the queue flushes in order.
3. The server stores the key with the result for 24 hours, so a retry returns the
   original response instead of creating a duplicate.
4. A failed item stays in the queue with an error badge; the user can edit or discard.

Phase 1 shows the offline banner and the `/offline` fallback only, as in the map.
Background Sync is not relied upon; flushing on app open and `online` events works on
every platform.

---

## 7. Calculation engine

Lives in `crates/domain`, pure and deterministic.

| Indicator | Source in the workbook | Notes |
| --- | --- | --- |
| Real spending | Dash-Ahorro | Excludes savings, investment and reconciliation adjustments. |
| Surplus and surplus rate | Dash-Ahorro | Per month; 6- and 12-month aggregates. |
| Cumulative net worth | Dash-Ahorro | Includes the reconciliation adjustment. |
| Weighted average cost, realized and unrealized PNL | Filters-for-dashboard | Per asset. |
| Average purchase price of dollars | Filters-for-dashboard | Weighted by amount. |
| Liquidity vs volatile ratio | Filters-for-dashboard | Stablecoins + MXN against crypto + gold. |
| Forecast scenarios | Dash-Forecast | Plan, Histórico, Conservador with editable parameters. |

Rules of engagement:
1. **Formulas first.** Only workbook *values* were read so far, so the exact formulas
   must be extracted before implementation (research topic 9).
2. **Golden tests.** For a fixed snapshot of the workbook, each indicator is asserted
   to equal the workbook's value (tolerance defined per indicator).
3. **Explainability.** Each indicator carries a `definition` string returned by the API
   so the UI can show it in the help drawer (navigation map §4.2, `/insights`).

---

## 8. Integrations design (V2)

A common trait keeps providers interchangeable:

```text
trait SourceAdapter {
    fn kind(&self) -> SourceKind;                         // mercadopago | bitso | onchain
    async fn fetch(&self, ctx: &SyncContext, cursor: Option<Cursor>)
        -> Result<Batch<RawItem>>;                        // read-only by construction
    fn normalize(&self, item: RawItem) -> Normalized;     // Transaction | InvestmentOp | Balance
}
```

| Concern | Design |
| --- | --- |
| Credentials | Write-only endpoint. Encrypted with envelope encryption; the master key is outside the database. Never returned, never logged. |
| Cursor | Stored per source; a failed run does not advance it. |
| Dedupe | `external_id` from the provider, unique per `(user, source)`. |
| Rate limits | Per-adapter token bucket; HTTP 429 and `Retry-After` honored. |
| Failures | Retries with backoff; the run is closed with errors and shown in `/integrations/[source]`. |
| Time boxing | One run per source at a time (advisory lock). |
| Provider specifics | Mercado Pago: reports API or CSV fallback. Bitso: HMAC auth, needs a fixed outbound IP if the key is IP-restricted. On-chain: public addresses only. Details and open questions live in `docs/use-cases-and-research.md` §5. |

Hosting choice must provide a **static egress IP** if the Bitso key is restricted by IP.

---

## 9. Frontend architecture

### 9.1 Rendering model

The app is private and the access token is in memory, so the server cannot render
personalized data. Therefore:

- Auth pages and static shells render on the server; **data pages are client
  components** that fetch with the in-memory token.
- Route guards run on the client (`(app)/layout.tsx`) plus the API's own 401/403. A
  server middleware cannot see the token, so it only handles redirects based on the
  presence of the refresh cookie (assumption; confirm against `docs/auth.md`).
- Route groups `(auth)` and `(app)` as in the navigation map §7.

### 9.2 Libraries

| Concern | Choice | Why |
| --- | --- | --- |
| UI primitives | **shadcn/ui** (components copied into the repo) | Owned code, accessible, Tailwind-based. Full mapping in `docs/design-system/components.md`. |
| Server state | TanStack Query | Caching, retries, optimistic updates, offline-aware. |
| Forms and validation | `react-hook-form` + `zod` | Client validation mirrors the server. |
| Tables | TanStack Table (shadcn Data Table pattern) | Sorting, filtering, column visibility. |
| Charts | shadcn Chart (Recharts-based; verify when installing) | Consistent theming. |
| URL state | Query params for filters, month and tabs | Shareable, back-button friendly. |
| API client | Generated from OpenAPI | Types cannot drift. |
| Dates and numbers | `Intl` with `es-MX`; a single `formatMoney` helper | Consistent display. |
| Offline storage | IndexedDB (`idb`) | Write queue and cached reads (V2). |

### 9.3 PWA

Based on the Next.js PWA guide (updated 2026-11-23):

| Piece | Approach |
| --- | --- |
| Manifest | `app/manifest.ts` (built into Next.js). |
| Service worker | **Serwist** for caching and the offline fallback; Next.js documents it as one option for full service-worker caching. |
| Offline UX | Next.js also ships an experimental `useOffline` hook for connectivity-aware UI; evaluate it, but do not depend on an experimental API for the core offline banner. |
| Install | Rely on the browser's own prompt. Next.js does not recommend `beforeinstallprompt`, which does not work on iOS Safari; show a short manual hint for iOS instead. |
| Push (V2) | Web Push with VAPID keys. Supported on iOS 16.4+ **only for apps installed to the home screen**. |
| Service worker headers | Serve `sw.js` with `Cache-Control: no-cache` and a strict CSP, per the guide. |

Caching strategy:

| Resource | Strategy |
| --- | --- |
| App shell, JS, CSS, fonts, icons | Precache, versioned. |
| `/api/v1/*` GET | Network-first with short timeout; **never** cache `/auth/*`. |
| `/offline` | Precached fallback for failed navigations. |
| User data in IndexedDB | Cleared on logout and on session loss. |

---

## 10. Security

| Area | Design |
| --- | --- |
| Passwords | Argon2id; minimum 12 characters (matches the register page). |
| Access token | Short-lived JWT, memory only, never in `localStorage`. |
| Refresh | Opaque token in an httpOnly, Secure, SameSite cookie, **rotated on every use**; reuse of an old token revokes the family. |
| Session revocation | Password change revokes all sessions (as in the map). |
| CSRF | SameSite plus a required custom header on `/auth/refresh` and `/auth/logout`. |
| Authorization | Role checked in the API for `/admin/**`; `user` gets 403, rendered as a dedicated page, never a silent redirect. |
| Data isolation | `user_id` filter in every repository function; integration tests that try to read another user's rows. |
| Provider secrets | Envelope encryption, write-only, never logged; keys must be read-only wherever the provider allows it. |
| Transport | HTTPS everywhere; HSTS at the proxy. |
| Headers | CSP, `X-Content-Type-Options`, `Referrer-Policy`, frame protection. |
| Abuse | Rate limiting on auth routes; generic "Credenciales inválidas" (no user enumeration). |
| Audit | `audit_log` for role changes, credential changes, imports, exports, and failed logins. |
| Backups | Encrypted, tested restore, retention defined. |
| Logs | Structured; scrubbed of tokens, secrets and full amounts where possible. |

---

## 11. Observability and operations

| Topic | Approach |
| --- | --- |
| Logging | `tracing` with JSON output and a request ID propagated to the worker. |
| Metrics | Request latency, error rate, sync success rate, job queue depth. |
| Health | `/healthz` (liveness) and `/readyz` (database reachable). |
| Sync visibility | `sync_runs` table surfaced in `/integrations/[source]`. |
| Alerts | Failed sync, repeated auth failures, backup failure. |
| Errors in the client | Capture unhandled errors with context (route, release), no PII. |

---

## 12. Deployment

```text
docker compose
  proxy      Caddy (automatic HTTPS, security headers)
  frontend   Next.js (standalone build)
  api        Rust API
  worker     Rust worker (V2)
  postgres   PostgreSQL with a persistent volume
```

| Topic | Decision |
| --- | --- |
| Environments | `local`, `staging` (optional), `production`. Config via environment variables, no secrets in the repo. |
| Static egress IP | Required only if the Bitso key is IP-restricted. |
| Migrations | SQLx migrations applied at deploy, before the new API version takes traffic. |
| Frontend hosting | Node standalone behind the proxy by default. A static export is possible because all data comes from an external API, but it removes server-side redirects and headers (the Next.js guide notes headers must then move to the proxy). Open decision, see §15. |
| CI | Rust: fmt, clippy, tests. Frontend: lint, type-check, unit tests, build. Contract check: regenerate TypeScript types and fail on drift. |
| Backups | Nightly `pg_dump`, encrypted, stored off the server; periodic restore drill. |

---

## 13. Testing strategy

| Layer | Tooling | What it proves |
| --- | --- | --- |
| Domain | Rust unit tests | Every indicator equals the workbook's golden values. |
| Repositories and API | Integration tests against a real PostgreSQL | CRUD, filters, idempotency, **cross-user isolation**. |
| Adapters | Recorded fixtures | Normalization and dedupe without hitting providers. |
| Contract | OpenAPI → generated types in CI | Frontend and backend cannot diverge. |
| Components | Vitest + Testing Library | Forms, validation messages in Spanish, states. |
| End to end | Playwright | Login, create a movement, import and confirm, admin guard (403). |
| Accessibility | Automated checks in e2e | Forms and navigation reachable by keyboard. |
| Security | Auth tests | Refresh rotation and reuse detection, role guards, rate limits. |

---

## 14. Phase mapping

| Phase | Backend | Frontend | Infra |
| --- | --- | --- | --- |
| **1** | auth, catalogs, transactions, investments, portfolio, insights, imports, admin | shell, auth pages, Panel, Movimientos, Inversiones, Análisis, Importar, Ajustes, Administración, `/offline`, 403, 404 | proxy, API, PostgreSQL, CI, backups |
| **2** | worker, integrations, reconciliation, recurring, exports, push | Conexiones, Conciliación, Recurrentes, Exportar, offline write queue, install and push UX | worker process, secrets key management, static egress IP if needed |
| **3** | budgets, goals, comparison, capture | Presupuestos, Metas, Comparativa, Captura | provider for vision or OCR if chosen |

---

## 15. Decisions and open questions

| # | Question | Proposed default |
| --- | --- | --- |
| 1 | PostgreSQL or SQLite? | **PostgreSQL**: roles, concurrent worker and API, `SKIP LOCKED` queue. SQLite would simplify a strictly single-user deployment. |
| 2 | Job queue: table in PostgreSQL or an external broker? | Table in PostgreSQL. |
| 3 | Frontend hosting: Node standalone or static export? | Node standalone (keeps redirects and headers server-side). |
| 4 | Should `/offline` live outside `(app)`? | **Yes.** The map lists it as public, but the suggested tree puts it under `(app)`, which is behind the auth guard. Move it to a top-level route so it works signed out. |
| 5 | 403 route: `/403` or `/forbidden`? | The route table says `/403`, the tree says `forbidden/page.tsx`. Pick one and rewrite to the other. |
| 6 | Offline writes in Phase 1 or V2? | **V2**, as in the map. The use-case document listed offline entry (UC-01) as MVP; reconcile one of the two documents. |
| 7 | Should catalogs also allow per-user custom categories? | No for now: admin-managed global catalogs, per the map. Revisit if the workbook's categories prove too rigid. |
| 8 | Row-level security in PostgreSQL? | Add it as defense in depth after the repository-level filters are in place. |
| 9 | Date display format in the UI? | `dd/MM/yyyy` (es-MX). The workbook stores `m/d/yyyy`; only the importer needs to care. |
| 10 | Auto-login after register? | Redirect to `/login` (map default). |
| 11 | Exact formulas of the workbook | Extract before implementing `domain` (research topic 9). |
