# 00. Platform — Plan

Status: **done** (2026-12-02)
Roadmap ref: `m0.4` (feature-based restructure), `m0.5` (problem+json errors),
`m0.6` (quality gates) — `docs/develop/project/roadmap.md`

## Goal

Turn the current scaffold into the locked architecture and wiring that every later
feature will use, and install the quality gates before the first real feature
(auth) lands. After this plan, adding a feature means: create `features/<name>/`,
follow the dependency rule, and inherit fmt/clippy/deny/hooks/CI for free.

## Scope

- Use cases covered: none directly (platform). UC work starts with m1.1.
- Out of scope (deferred to): auth (`01-auth.md`), SQLx offline cache (lands with
  the first `query!`), Jenkins deploy stages (infra, `docs/provision.md` §7.4),
  docker-compose test/prod stacks.

## Dependencies

- Requires: existing scaffold (backend routes, MySQL migration, frontend shell).
- Enables: everything in Phase 1.

## Design

### Target backend layout (after m0.4)

```text
apps/backend/src/
  features/
    mod.rs
    health/
      mod.rs
      adapters/
        mod.rs
        http.rs          # GET /health, GET /health/db
  shared/
    mod.rs
    config.rs            # moved from src/config.rs
    db.rs                # moved from src/db.rs (pool + migrations)
    state.rs             # moved from src/state.rs
    error.rs             # rewritten for problem+json (m0.5)
    jobs.rs              # background worker loop (placeholder for sync/prices)
  lib.rs
  main.rs
```

Decisions:
- `health` becomes the first `feature/`, showing the shape: a feature is a folder
  with `domain/` + `application/` + `adapters/` when it needs them. Health only
  has an HTTP adapter (no domain logic) — that is allowed and documented.
- The placeholder `Transaction` model moves to
  `features/transactions/domain/transaction.rs` (owned by its future feature, not
  by a global `domain/`). It stays unused until the transactions plan.
- `jobs.rs` lives in `shared/` as cross-cutting infrastructure until the sync
  engine (m2.4) owns real jobs.
- No feature may import another feature's internals; only `shared/` types.

### Error mapping (m0.5)

`shared/error.rs` rewritten around a single discriminated shape. All handlers
return `Result<_, AppError>`; `AppError` owns status + stable `code` and renders
RFC 9457 `application/problem+json`.

Variants:
- `Validation { message }` → 422 `validation_error`
- `NotFound { code, message }` → 404 (caller-supplied stable code)
- `Unauthorized { code, message }` → 401
- `Forbidden { code, message }` → 403
- `Conflict { code, message }` → 409
- `Database(#[from] sqlx::Error)` → 500 `internal_error` (logged, body is opaque)

Response body (LOCKED shape from `docs/development-standard.md` §3):

```json
{
  "type": "https://spendly.local/problems/<code>",
  "title": "<short title>",
  "status": 422,
  "detail": "<safe message>",
  "code": "validation_error"
}
```

Rules: server errors log the cause and never leak internals; `sqlx::Error::RowNotFound`
maps to 404 `not_found`; content type is `application/problem+json`.
`From<AuthError>` is added by the auth plan, not here.

### Quality gates (m0.6)

- `[workspace.lints]` in `Cargo.toml` (inherited by members): deny
  `clippy::unwrap_used` / `clippy::expect_used` in non-test code (tests use
  `#[expect(..., reason = "...")]`).
- `clippy.toml` with `disallowed-types = ["f64", "f32"]` — enforces the money rule
  at compile time (`docs/development-standard.md` §5).
- `.editorconfig` (LF, UTF-8, 2-space for web files, 4-space for Rust).
- `lefthook.yml`:
  - `pre-commit`: `cargo fmt` on staged files (auto-fix, re-stage) + `cargo clippy`
    on touched workspace members.
  - `commit-msg`: Conventional Commits check.
  - `pre-push`: `cargo test --workspace`.
  - Install step documented in README (`cargo install lefthook && lefthook install`).
- `deny.toml`: advisories (deny warnings), licenses allow-list (MIT, Apache-2.0,
  BSD-2/3, ISC, Unicode-3.0, MPL-2.0), duplicate-version warnings for
  workspace-local crates only.
- `Jenkinsfile` skeleton at repo root: stages `checkout`, `backend-ci`
  (fmt/clippy/test/deny), `frontend-ci` (lint, `tsc --noEmit`, build). Deploy
  stages (`deploy-test`, `deploy-prod`) are stubbed as `TODO` — they land with the
  infra work, per `docs/provision.md` §7.4.

## Data model

None. No migration in this plan.

## API

No new endpoints. `/health` and `/health/db` keep their contracts; `/health/db`
error responses change shape to problem+json.

## Security

- Error responses must not expose SQL, stack traces or internal messages (§3).
- `Database` errors are logged with `tracing::error!` server-side only.

## Tests (BDD — write first)

Unit (in-module, `shared/error.rs`):

- given a `Database` error, when converted to a response, then status 500,
  content type `application/problem+json`, code `internal_error`, detail opaque.
- given `sqlx::Error::RowNotFound`, when converted, then status 404, code
  `not_found`.
- given `Validation("amount must be positive")`, when converted, then 422 with
  code `validation_error` and the safe message in `detail`.
- given a `Conflict { code: "email_taken" }`, when converted, then 409 and the
  same stable `code` on the wire.

E2E smoke (existing):

- given the app running with MySQL, when GET `/health`, then `{"status":"ok"}`;
  when GET `/health/db`, then `{"status":"ok","database":"ok"}`.

## Tasks

- [ ] Create `features/` + `shared/`; move `config`, `db`, `state`, `jobs`; move
      `health` into `features/health/`; delete `src/routes/`, `src/domain/`
- [ ] Move `Transaction` draft to `features/transactions/domain/transaction.rs`
- [ ] Rewrite `shared/error.rs` (problem+json) + unit tests
- [ ] Add `[workspace.lints]`, `clippy.toml` (f64/f32 disallowed), `.editorconfig`
- [ ] Add `lefthook.yml` + install instructions in README
- [ ] Add `deny.toml`
- [ ] Add `Jenkinsfile` skeleton (CI stages only)
- [ ] `cargo fmt` + fix clippy; all gates green locally
- [ ] Update README (layout + hooks) and roadmap statuses (`m0.4–m0.6`)

## Acceptance criteria

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` all pass.
- No `f64`/`f32` compiles in workspace code.
- Error responses are problem+json with stable codes (unit-tested).
- Repo layout matches `docs/development-standard.md` §1 (features/ + shared/).
- lefthook hook installs and runs; commit-msg rejects non-Conventional subjects.
- `cargo deny check` passes with the allow-list (requires `cargo-deny` installed).

## Open questions

1. `trace_id` in problem+json — **resolved: implemented now** via a task-local
   request-id middleware (`x-request-id` echoed on the response).
2. `unwrap_used`/`expect_used` — **resolved: `deny` workspace-wide; tests opt out
   with `#[expect(clippy::unwrap_used, reason = "...")]`.**

## Deviations

- Added `shared/router.rs` (not in the original sketch) as the single place that
  merges feature routers and applies the request-id + trace layers.
- `shared/db.rs` sets the session time zone to UTC on connect so `DateTime<Utc>`
  round-trips correctly with MySQL `TIMESTAMP`.
- `cargo-deny` and `lefthook` are configured but not installed in this environment;
  `cargo deny check` and hook execution must be validated where those tools exist
  (Jenkins image).
