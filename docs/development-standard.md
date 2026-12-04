# Spendly — Development Standard

Status: **locked v1** (2026-12-01)
Scope: backend (Rust/Axum/SQLx/MySQL) and frontend (Next.js now, with a
long-term migration path to vanilla JS + HTML). Deployment runs on Docker Compose
on a single EC2 instance behind an nginx container that is part of the Compose
stack, driven by Jenkins.
This document is the source of truth for engineering conventions. Extend it in
place; do not fork it into separate standards. Anything marked **LOCKED** needs a
deliberate decision to change, recorded as an ADR under `docs/adr/`.

---

## 0. Decision register (locked)

| Area | Decision |
| --- | --- |
| Architecture | Feature-based (top level) + hexagonal (inside each feature) |
| Layers per feature | `domain` / `application` / `adapters` with a strict dependency rule |
| Frontend | **Next.js** (React, TypeScript) now; long-term migration to vanilla JS + HTML. Components follow **Atomic Design**; business code stays framework-agnostic |
| Errors | Explicit, distinguishable typed errors; RFC 9457 problem+json at the HTTP edge |
| Users | **Multi-user from day one**; every owned row is user-scoped |
| Roles | `user` and `super_admin`; matrix in `docs/auth.md` |
| Auth | Email + password (Argon2id) → **JWT** access + rotating refresh (see `docs/auth.md`) |
| Money | `rust_decimal::Decimal` only; `f64`/`f32` are compile errors |
| SQL | `sqlx::query!` / `query_as!` compile-time checked, offline cache committed |
| Git branches | `main` (initial only), `develop`, `test`, `prod` (see §9) |
| Hooks | lefthook pre-commit formats + lints; CI is the final gate |
| Commits | Conventional Commits |
| Testing method | **TDD** (red → green → refactor) + **BDD** (Given/When/Then) |
| Test levels | unit + integration + e2e, per feature |
| Test layout | `apps/<app>/tests/features/<feature>/{unit,integration,e2e}` (Feature-Based Architecture) |
| CI/CD | Jenkins (build, test, image build/push, deploy) |
| Deployment | Docker images via a **separate `Dockerfile` per app** (frontend, backend) + Compose; deployed on EC2 behind an nginx **container** |
| Network topology | `backend_net` = backend + database; `frontend_net` = frontend; the `nginx` container joins both as the only edge (see §11) |

---

## 1. Repository layout

```text
apps/
  backend/                 Rust/Axum API (hexagonal per feature)
    migrations/            SQLx migrations (immutable once applied)
    src/
      features/            one directory per feature (the "top level")
        transactions/
          domain/          entities, value objects, domain errors, port traits
          application/     use cases orchestrating ports
          adapters/
            http/          inbound: Axum handlers + request/response DTOs
            persistence/   outbound: SQLx implementations of ports
          mod.rs
        health/
        ...
      shared/              cross-feature kernel (no feature may depend on another
        domain/            feature's internals; use shared ports/events instead)
        application/
        adapters/          pool, config, tracing, error → HTTP mapping
      main.rs              binary edge (anyhow allowed here)
      lib.rs
    Dockerfile             backend image (own Dockerfile, separate from frontend)
    tests/                 FBA test root (see §7)
      features/<feature>/{unit,integration,e2e}
      common/              fixtures, builders, DB helpers
  frontend/                Next.js (App Router, TypeScript) PWA; vanilla-JS migration path
    app/                   routes, layouts, server/client boundaries (App Router)
    features/              feature modules, mirror backend features
      transactions/
        domain/            framework-agnostic: parsing, formatting, invariants
        api/               outbound adapter: typed fetch client for the feature
        ui/                presenters composing Atomic Design components
    components/
      ui/                  shadcn/ui primitives (Radix + Tailwind v4, generated)
      atoms/               smallest app primitives (wrappers around ui/)
      molecules/           small groups (SearchField, AmountInput)
      organisms/           self-contained sections (TransactionTable)
      templates/           page-level layouts without data
    lib/                   cn() + small utilities
    styles/tokens.css      design tokens (reference: docs/develop/UX-UI/UI/design-system)
    public/
    Dockerfile             frontend image (own Dockerfile, separate from backend)
    tests/                 FBA test root (see §7)
      features/<feature>/{unit,integration,e2e}
      common/              render helpers, fixtures, Given steps
docs/
  development-standard.md  this file
  use-cases-and-research.md
  evaluation_criteria.md   rubric the project must satisfy
  provision.md             EC2 / Docker / nginx / Jenkins / MySQL runbook
  auth.md                  roles, permission matrix, JWT auth
  develop/                 roadmap, per-module plans, database ERD, UX/UI
  adr/                     Architecture Decision Records
  glossary.md              Spanish term → canonical code identifier
```

**Locked rules**

- A *feature* is the top-level unit. It owns its domain, application and adapters.
- Features communicate through explicit interfaces (ports / shared types), not by
  reaching into each other's `application` or `adapters`.
- `shared/` holds only genuinely cross-cutting primitives (Money, UserId, errors
  that span features, config, pool). It must not become a dumping ground.
- Each `mod.rs` re-exports the feature's public surface; everything else stays private.

---

## 2. Hexagonal architecture (per feature)

**Dependency rule (LOCKED, enforced by review and, where possible, by visibility):**

```text
adapters ──> application ──> domain
   │              │
   └──────────────┴──> shared (kernel only)
```

- `domain/`: entities, value objects, invariants, domain error enums, and **port
  traits** (e.g. `TransactionRepository`). No I/O, no `axum`, no `sqlx`, no `serde`
  on domain types unless a type is a deliberate boundary type (encode via
  adapters instead). No async runtime concerns beyond trait signatures.
- `application/`: use cases (`CreateTransaction`, `ListTransactions`, …) that
  orchestrate ports. Depends on `domain` only. Returns application/domain errors
  explicitly. No SQL, no HTTP types.
- `adapters/`: implement inbound and outbound ports.
  - `adapters/http`: Axum handlers, path/query/body extraction, DTO mapping,
    status codes. Handlers stay thin — parse, call a use case, map the result.
  - `adapters/persistence`: SQLx queries, row → domain mapping.
- Ports are defined next to the layer that consumes them (outbound ports in
  `domain` or `application`; inbound "ports" are just public use-case functions).

**Why this combination:** feature-based keeps boundaries local and deletable;
hexagonal keeps the domain free of Axum/SQLx so the *same* domain and use cases can
serve the Next.js frontend (and, later, the vanilla-JS/HTML frontend) over HTTP and
other inbound adapters (CLI, background jobs, imports) later. The HTTP API is the
sole integration boundary for the frontend, so replacing Next.js with vanilla JS
is a frontend-only change and never touches the domain. Adapters let either side
evolve without domain churn.

**Frontend mirror (lighter):** Next.js is the current UI framework, not a permanent
constraint — keep it swappable.
- `features/<name>/domain/` is framework-agnostic (no DOM, no `fetch`, no React):
  parsing, formatting and client-side invariants.
- `features/<name>/api/` is the outbound adapter (typed `fetch` client) and is the
  only place that knows the HTTP API.
- `features/<name>/ui/` is the presenter; it composes **Atomic Design** components
  from `components/{atoms,molecules,organisms,templates}` and must not leak into
  `domain/`.
- The frontend never owns business rules the backend also enforces: the backend is
  authoritative; frontend domain code exists for validation, formatting and UX.
- To keep the vanilla-JS migration realistic, avoid framework-specific logic in
  `domain/` and `api/`; confine Next.js/React usage to `app/`, `ui/` and
  `components/`.
- **UI primitives come from shadcn/ui** (Radix base, Tailwind CSS v4, configured
  in `components.json`). Add them with
  `pnpm dlx shadcn@latest add <component>`; they land in `components/ui/` and are
  treated as vendored primitives, not hand-rolled ones. App-specific composition
  stays in `features/<name>/ui` and the atomic folders.

---

## 3. Errors (explicit and distinguishable)

- Use `thiserror` for typed error enums. One enum per concern: `DomainError`,
  `ApplicationError`, and `AppError` at the HTTP edge.
- `anyhow` is allowed **only at the binary edge** (`main.rs`, `jobs.rs`, startup,
  migrations). It must never appear in a handler's return type or in
  `AppError`/domain/application errors. (The current `AppError::Internal(#[from]
  anyhow::Error)` is removed.)
- No `unwrap`/`expect` in request paths. Allowed only in tests and
  provably-infallible initialization; prefer `#[expect(...)]` to silence a lint
  and explain why.
- Errors must be **distinguishable by clients**: the wire error carries a stable,
  machine-readable discriminator, not just a prose string.

**HTTP mapping (LOCKED):** every handler returns `Result<_, AppError>`. `AppError`
owns the status mapping and renders RFC 9457 `application/problem+json`:

```json
{
  "type": "https://spendly.local/problems/transaction-not-found",
  "title": "Transaction not found",
  "status": 404,
  "detail": "No transaction with id ...",
  "instance": "/api/v1/transactions/...",
  "code": "transaction_not_found",
  "trace_id": "..."
}
```

Rules:
- `code` + `type` are stable identifiers; clients branch on them, not on `detail`.
- Never leak SQL, stack traces or internal messages. Log the cause with `trace_id`.
- Mapping guidance: not found → 404, validation → 422 (or 400 for malformed), unique
  violation → 409, auth → 401/403, everything unexpected → 500 with an opaque body.
  `sqlx::Error::RowNotFound` maps to 404, not 500.

---

## 4. HTTP & API conventions

- Versioned: `/api/v1/...`.
- JSON only; fields `snake_case`.
- IDs are UUIDs generated in the application (MySQL has no `gen_random_uuid()`
  default) and stored as `BINARY(16)` — SQLx maps `uuid::Uuid` to binary.
- Request/response DTOs live in `adapters/http/dto` — never serialize domain
  entities directly.
- Timestamps on the wire are RFC 3339 UTC; calendar dates are `YYYY-MM-DD`.
- Mutating endpoints require authentication (see §8) before they are exposed.
- Unknown/extra fields in requests are rejected (deny-by-default) unless a use case
  explicitly supports partial updates.

---

## 5. Money & domain rules (LOCKED)

- `rust_decimal::Decimal` everywhere for money. `f64`/`f32` are banned and enforced
  in `clippy.toml`:

  ```toml
  disallowed-types = ["f64", "f32"]
  ```

- A `Money { amount: Decimal, currency: Currency }` newtype is the only value
  passed across boundaries. Bare `Decimal` does not cross module or layer
  boundaries.
- Cross-currency arithmetic is forbidden without an explicit conversion carrying a
  rate and a date. No implicit "just add them".
- Scale: fiat standard is 2 dp; crypto/stablecoin per `assets.decimals`; the DB
  stores `DECIMAL(24, 8)`. Rounding is done in the **domain layer** with a
  documented strategy per indicator (see research Topic 9), e.g.
  `round_dp_with_strategy`. Never round in adapters.
- Sign convention and transfer semantics: transfers between custodians are internal
  and do **not** count as spending or income; use `categories.counts_as_real_spending`
  for reporting. Codify transfer rules in the domain, not only in SQL.
- Enums mirror DB `CHECK` constraints. The DB is the source of truth; a value that
  cannot exist in the DB must not exist in the Rust enum and vice versa.

---

## 6. Database & migrations

- **MySQL 8.4 LTS** via SQLx (`mysql` feature, not `postgres`). Types:
  `TIMESTAMP`/`DATETIME` for time, `DECIMAL` for money, `TINYINT(1)` for booleans,
  `BINARY(16)` for UUIDs (`uuid::Uuid`, generated in the app), `CHECK` constraints
  for enums (enforced from MySQL 8.0.16).
- SQLx with embedded migrations. **One logical change per migration file.** An
  applied migration is never edited — add a new one.
- Add `sqlx::query!` / `query_as!` compile-time checked queries. Commit the
  `.sqlx/` offline cache (`cargo sqlx prepare --workspace`) and set
  `SQLX_OFFLINE=true` in CI. Unchecked `query(...)` is a last resort for dynamic
  SQL and must be reviewed; prefer `QueryBuilder` for dynamic filters.
- `updated_at` is maintained by the column itself
  (`TIMESTAMP ... ON UPDATE CURRENT_TIMESTAMP`) so callers cannot forget it; use a
  trigger only when the rule must be shared across tables. Already applied to
  `transactions` and `investment_ops`.
- Timestamps are stored in UTC (`TIMESTAMP`); `DATE` columns are the user's
  **local calendar date** and must never be pushed through UTC conversion.
- Money/quantities are `NOT NULL`; currency is explicit (`default 'MXN'`).
- Add indexes alongside the query that needs them, in the same logical change.
- The DB is the source of truth for allowed enum values and constraints.

---

## 7. Testing — TDD + BDD (LOCKED)

**Method.** TDD drives the loop; BDD describes the behaviour.

- **TDD:** red → green → refactor. A failing test exists *before* the behaviour
  code. Exceptions are pure scaffolding and timeboxed spikes — they must be either
  deleted or retro-tested before merge. No production code merges without tests
  that would fail if the behaviour regressed.
- **BDD:** every test expresses one behaviour as **Given / When / Then**, in
  business language from `docs/glossary.md`. Scenarios reference the use case
  (`UC-xx` from the research doc) where one applies. Describe behaviour, not
  implementation.
- Tests are part of the change, not an afterthought: a PR without the tests that
  prove its behaviour is incomplete.

**Three levels (all required per feature):**

| Level | Scope | Backend | Frontend |
| --- | --- | --- | --- |
| **unit** | one domain rule / use case; no I/O, no network, no DB | `domain`, `application` | `features/*/domain` (parsing, formatting, invariants) |
| **integration** | adapters against real collaborators | `adapters/persistence` and `adapters/http` with `#[sqlx::test]` | `api` adapter and component integration |
| **e2e** | real user flows over the running stack | HTTP flow against real backend + MySQL | Playwright against the running stack |

**Layout — Feature-Based Architecture (LOCKED).** Test roots are at the application
root and mirror the app's features:

```text
apps/backend/tests/
  features/
    transactions/
      unit/           <module>_test.rs
      integration/    <module>_test.rs
      e2e/            <flow>_flow_test.rs
    health/
      unit/  integration/  e2e/
  common/             fixtures, builders, DB helpers, Given steps

apps/frontend/tests/
  features/
    transactions/
      unit/           <module>.test.ts
      integration/    <module>.test.ts
      e2e/            <flow>.e2e.ts
    ...
  common/             render helpers, fixtures, Given steps
```

Rules:
- Each feature owns its own `unit/`, `integration/` and `e2e/` subtree. A test may
  use helpers from `tests/common/` but **never** imports another feature's tests.
- Inside each type folder, split by module. One behaviour per test file/scenario;
  BDD files describe the behaviour (Given/When/Then), not the functions.
- **Rust note:** only top-level files under `tests/` become test targets, so the
  nested FBA tree must be wired explicitly — either `[[test]]` entries in
  `Cargo.toml` or a thin aggregator file per feature/level that `mod`-includes the
  subtree. Private-symbol unit tests may stay in-module via `#[cfg(test)]`; the
  root `tests/` unit layer covers behaviour through the public surface.
- **Frontend:** Vitest for unit/integration, Playwright for e2e. Optionally
  Cucumber `.feature` files for Gherkin scenarios; the `.feature` text is the
  source of truth and step definitions live beside it.
- **Naming reads as a sentence:** backend
  `given_<state>_when_<action>_then_<outcome>`; frontend
  `describe("given <state>")` / `it("when <action> then <outcome>")`.

**Execution rules:**
- Integration tests use `#[sqlx::test]` (isolated DB + migrations per test);
  `testcontainers` is an acceptable fallback. Integration tests **may write** in
  their isolated database — read-only applies only to shared/development databases.
- Every business formula from the workbook (`docs/examples/Gastos.xlsx`, research
  Topic 9) has a numeric test with explicit expected fixtures; never assert on
  implicit rounding without documenting the strategy.
- No network in unit or integration tests. Inject a clock into use cases instead of
  reading `Utc::now()` inside domain code.
- E2E tests are read-only against their own stack by default; seed and tear down
  their data, and never point at shared/staging data.

Commands:

```bash
cargo test --workspace
cargo clippy --all-targets -- -D warnings
cargo fmt --check
# frontend
npm --prefix apps/frontend run test        # unit + integration
npm --prefix apps/frontend run test:e2e    # Playwright
```

---

## 8. Security & multi-user (LOCKED)

### 8.1 Identity, authentication, authorization

- **Multi-user from day one.** A `users` table exists from the first migration set.
  Every user-owned table carries `owner_id uuid NOT NULL REFERENCES users(id)`.
  Every query is scoped by the authenticated user; there are no unscoped
  "list all" queries in application code.
- **AuthN:** email + password (Argon2id only, never fast hashes) → JWT access +
  rotating refresh token. Passkeys are a future addition. JWT is the token format,
  not the credential.
- **Roles:** `user` and `super_admin`. The full permission matrix, flows and data
  model live in `docs/auth.md`.
- **AuthZ** is enforced in the application layer against the owning user. A
  missing/foreign resource returns 404/403, never a silent global access. Write
  queries include `owner_id` in the predicate, not just in the WHERE of reads.
- Auth is designed and tested *before* any mutating endpoint is exposed.

### 8.2 JWT model (LOCKED)

- **Access token:** short-lived JWT (10–15 min). Verified statelessly. Held in
  memory by the frontend — **never** `localStorage`/`sessionStorage`.
- **Refresh token:** opaque, high-entropy, rotated on every use, stored **hashed**
  in a `refresh_tokens` table with `user_id`, `expiry`, `revoked_at`,
  `replaced_by`. Reuse of a rotated token revokes the whole token family.
- Delivery: refresh token in an `HttpOnly; Secure; SameSite=Strict;
  Path=/api/v1/auth` cookie; access token in the response body. Same-origin behind
  nginx means no cross-site CORS. Logout/credential change revokes refresh tokens.
- **Claims & validation:** pin the algorithm (reject `alg: none` and header-driven
  algorithm changes), verify signature, `exp`, `nbf`, `iss`, `aud`, and a clock-skew
  tolerance. `sub` = user id, `jti` = token id. Never place secrets or sensitive
  PII in a JWT (it is readable).
- **Signing keys:** strong secret from env for the single issuer (`HS256` is
  acceptable here); support key rotation via `kid` and keep the previous key valid
  only for the overlap window. A per-user `token_version` invalidates all access
  tokens on password/key change.
- **Revocation:** short TTL is the primary control; the refresh-token table plus
  `token_version` provide explicit revocation. No "forever" tokens.
- Never log tokens; redact `Authorization` and cookies from all logs/traces.

### 8.3 Transport, headers, browsers

- TLS only at nginx; redirect HTTP → HTTPS; send HSTS.
- Security headers: `Content-Security-Policy` (no inline scripts; nonce/hash for
  Next.js), `X-Content-Type-Options: nosniff`, `Referrer-Policy`,
  `frame-ancestors 'none'`, `Permissions-Policy`.
- CSRF: `SameSite=Strict` for the refresh cookie plus a CSRF token on
  cookie-authenticated state-changing calls. CORS is same-origin only; if a
  cross-origin client is ever added, use an explicit allowlist, never `*` with
  credentials.
- The refresh cookie path is scoped to the auth endpoints; the access token is
  never persisted by the browser.

### 8.4 Data, secrets, operations

- Secrets come from environment only; never logged, never serialized into
  responses. `.env` is git-ignored; `.env.example` documents the shape only.
- API keys / sensitive fields are encrypted at rest in V2; no secret material in
  responses or structured logs.
- Database is on `backend_net`; port 3306 is published on the host **only because
  the rubric requires it**. Connections use a least-privilege app user (no
  superuser, no `root`) and parameters via SQLx (no string-built SQL).
- No mass assignment: explicit request DTOs per use case; unknown fields rejected.
- Error responses follow §3 — never expose SQL, stack traces, or internal messages.
- **Audit log** for auth events (login success/failure, refresh reuse, logout) and
  mutations: actor user id, action, target, result, trace id — never secrets.
- Rate-limit and back off on auth endpoints and mutations; protect against brute
  force and token spraying.
- Supply chain: `cargo-deny` and `npm audit`/lockfile review in the Jenkins gate.
- The app is **read-only with respect to money**: it records and analyses, it never
  initiates payments or writes to external financial systems.
- Backups: database volume backed up off-instance; restore is tested, not assumed.

---

## 9. Git workflow (LOCKED for now; extend later)

Branches (all long-lived branches are protected):

| Branch | Role |
| --- | --- |
| `main` | **Initial upload only.** Receives the project once, then is frozen. Never receives further work. |
| `develop` | Integration branch; the active default for work. Feature/fix/chore branches PR here. |
| `test` | Promoted from `develop` via PR; deploys the test environment. QA/UAT sign-off happens here. |
| `prod` | Promoted from `test` via PR; deploys production. |

Promotion path (per the rubric): `main` (once) → `develop` → `test` → `prod`, each
step a PR. Work branches are short-lived and PR into `develop`:
`feat/<scope>`, `fix/<scope>`, `chore/<scope>`, `docs/<scope>`, `test/<scope>`,
`ci/<scope>`, `refactor/<scope>`.

Rules:
- `main` is frozen after the initial upload. No direct pushes to `test` or `prod`;
  `develop` accepts PR merges only.
- PRs are required even for solo work on non-trivial changes; CI must pass and the
  change must be self-reviewed before merge.
- Merge strategy: **rebase-merge** into `develop` to keep atomic commits and linear
  history; promotions `develop → test → prod` use merge commits so release
  boundaries are explicit.
- Delete the work branch after merge.

**Conventional Commits (LOCKED):** `type(scope): imperative subject`, subject
≤ 72 chars. Types: `feat`, `fix`, `chore`, `docs`, `test`, `ci`, `refactor`,
`perf`, `build`. Scopes: `backend`, `frontend`, `db`, `docker`, `docs`, `ci`,
`test`, `auth`, `deps`. The body explains **why**, not what. Breaking changes use
`!` and a `BREAKING CHANGE:` footer.

---

## 10. Formatting, lints & hooks

- `cargo fmt` (rustfmt) is mandatory and enforced in CI (`cargo fmt --check`).
- `cargo clippy --all-targets -- -D warnings` in CI. No `#[allow]` without a
  reason; prefer `#[expect(lint, reason = "...")]` so stale suppressions fail.
- `cargo-deny` for advisories, licenses, duplicate deps and sources (`deny.toml`).
- `.editorconfig` is committed and authoritative for whitespace/newlines.
- **Git hooks (LOCKED):** use `lefthook` (not `cargo-husky`) with:
  - `pre-commit`: `cargo fmt` (auto-apply, re-stage) + `cargo clippy` on the
    touched workspace members (fast path).
  - `commit-msg`: Conventional Commits validation.
  - `pre-push`: `cargo test --workspace` (skippable with `LEFTHOOK=0` in
    emergencies, never as a habit).
  Hooks must stay fast; CI remains the final gate and the source of truth.

Workspace-level lint config lives in `Cargo.toml` (`[workspace.lints]`) so every
member inherits the same rules.

---

## 11. CI/CD & deployment (Jenkins + Docker)

**Pipeline (Jenkins, LOCKED).** Jenkins is the CI/CD system. On every PR and on
push to `develop`/`test`/`prod` the pipeline runs:

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --workspace` (with a MySQL service for integration tests)
- `cargo deny check`
- SQLx offline cache present and used (`SQLX_OFFLINE=true`)
- frontend: lint, `tsc --noEmit`, frontend tests, and the production build.

Behaviours:
- Builds are cached; failures block promotion. `main` is the frozen initial upload.
- `test` branch → test environment; `prod` branch → production. Each deploy is a
  Jenkins job gated by the matching credentials/approvals.
- Images are built from **separate Dockerfiles per app**
  (`apps/frontend/Dockerfile`, `apps/backend/Dockerfile`); the database uses the
  upstream `mysql:8.4` image.
- **No container registry:** Jenkins builds the images on the EC2 and keeps them
  locally. Images are tagged immutably with the git SHA; deployments use that SHA
  (never `latest`). Rollback = redeploy the previous local SHA.

**Runtime: Docker Compose.** Compose is the single definition of the runtime
topology, used locally and on the server.

| Network | Members | Exposure |
| --- | --- | --- |
| `backend_net` | `backend`, `mysql`, `nginx` | `mysql` publishes **3306** (rubric) |
| `frontend_net` | `frontend`, `nginx` | internal only |
| `edge` (external) | `nginx` + projects 2/3 | shared edge for the 3 apps |

- Backend and MySQL share `backend_net`; the frontend is isolated on
  `frontend_net` and does **not** share a Docker network with backend or MySQL.
- `nginx` is attached to **both** networks and is the only HTTP edge: it reaches
  the frontend on `frontend_net` and the backend on `backend_net`, but backend and
  frontend still never talk to each other directly.
- Ports published on the host: `nginx` 80/443, `mysql` 3306, `jenkins` 8080.
  `frontend` and `backend` are not published.

**EC2 + nginx (LOCKED).** The EC2 hosts all three projects. nginx runs in its own
Docker Compose **edge stack** (`/opt/edge`), not inside the app stack, so it
survives app redeploys and routes all three projects by `server_name`. It:

- terminates TLS (certificates mounted into the container),
- proxies `/` → frontend container (over `frontend_net`),
- proxies `/api` → backend container (over `backend_net`),
- applies request limits and forwards `X-Forwarded-*` headers.

Operational rules:
- Migrations run on backend startup (`db::run_migrations`), not as a separate
  one-off step, and must be safe to re-run.
- Each service declares a healthcheck; the deploy job verifies health before
  declaring success and rolls back to the previous local SHA on failure.
- Secrets (database URL/password, JWT secret, TLS material) come from Jenkins
  credentials or the instance environment, never from committed files.
- Full runbook: `docs/provision.md`.

---

## 12. Documentation

- `docs/` holds product/spec/research; `docs/development-standard.md` (this file)
  holds engineering standards; `README.md` holds run instructions only.
- ADRs in `docs/adr/` for every irreversible decision (DB choice, auth model,
  hosting, branch collapse, encryption-at-rest). Format: context → decision →
  consequences.
- `docs/glossary.md` maps Spanish product terms (from the workbook) to canonical
  code identifiers. **Code and identifiers are English; user-facing strings are
  Spanish.** Never mix Spanish identifiers into Rust/JS symbols.
- Keep this document current; a rule that is not here is not enforced.

---

## 13. Enforced today vs. adopted as the surface grows

Adopted now (blocking): fmt, clippy `-D warnings`, disallowed float types, typed
errors, feature/hex layout, multi-user scoping, compile-time SQL, commit/PR
workflow, hooks, **TDD + BDD** with the `tests/features/<feature>/{unit,
integration,e2e}` layout, Next.js + Atomic Design on the frontend, per-app
Dockerfiles, the Compose network split (`backend_net` / `frontend_net`),
EC2 + nginx topology, Jenkins as the CI/CD gate.

Planned, do not merge code that violates them: problem+json migration for all
handlers, `updated_at` triggers, `cargo-deny` config, full Jenkins pipeline,
auth before mutating endpoints, encryption at rest (V2), and the eventual
Next.js → vanilla-JS/HTML migration (frontend-only, same HTTP API).
