# 01. Auth & identity — Plan

Status: **done** (2026-12-03)
Roadmap ref: `m1.1` — `docs/develop/project/roadmap.md`
Spec: `docs/auth.md` is the source of truth for behaviour; this plan is the
execution contract and does not restate it in full.

## Goal

Multi-user identity for Spendly: register, login, refresh, logout, me, change
password; roles `user` and `super_admin`; JWT access token + rotating refresh
token; admin user management; bootstrap of the first super_admin. Fulfils the
rubric security context [1] (login, input validation, role validation, tokens).

## Scope

- Use cases: **UC-40** (secure access), **UC-46** (manage users and roles).
- **Multi-user is in scope and central**: every account is a distinct `user` with
  its own scoping (`owner_id`); `super_admin` manages users/roles and catalogs.
- API-only in this module: the frontend auth UI is **deferred** (no design system
  or color palette yet).
- Out of scope (deferred, `docs/auth.md` §11): MFA, password reset, email
  verification, and *one user holding several roles* (`user_roles` join table —
  v1 keeps a single role per account). Also out of scope: catalog CRUD
  (`02-catalogs`), and the frontend auth slice.

## Dependencies

- Requires: `00-platform` (features/shared layout, `AppError` problem+json,
  request-id middleware, quality gates).
- Enables: `02-catalogs` (super_admin CRUD), and every user-owned feature.

## Design

### Domain (`features/auth/domain/`)

- `User { id, email, password_hash, role, active, token_version }`
- `Role` enum `User | SuperAdmin` (single role per user in v1)
- `RefreshToken { id, user_id, family_id, token_hash, expires_at, revoked_at,
  replaced_by }`
- `AuthError` (business errors; mapped to `AppError` in the HTTP adapter — the
  `From<AuthError>` impl belongs to this plan)
- Invariants: email normalised to lowercase and unique; password ≥ 12 chars;
  the last active `super_admin` cannot be demoted or deactivated.

### Ports (`features/auth/application/ports.rs`)

- `UserRepository`, `RefreshTokenRepository` (async traits)
- `PasswordHasher` (Argon2id), `TokenIssuer` (JWT HS256), `Clock` (injectable for
  deterministic tests)

### Application (`features/auth/application/service.rs`)

`AuthService` use cases: `register`, `login`, `refresh` (rotation + family reuse
detection), `logout`, `me`, `change_password`, `authenticate` (for the extractor),
`bootstrap_admin`, `list_users`, `update_user` (role/active with last-super-admin
guard).

### Adapters (`features/auth/adapters/`)

- `persistence/`: MySQL repositories, compile-time checked `query!`/`query_as!`.
- `security/`: `Argon2Hasher`, `JwtIssuer`, refresh-token generation and SHA-256
  hex hashing.
- `http/`: routes, DTOs, `AuthUser` extractor (validate JWT → load user → check
  `active` + `token_version`), `require_role(SuperAdmin)` guard, refresh cookie
  (`HttpOnly; Secure; SameSite=Strict; Path=/api/v1/auth`), CSRF double-submit
  (`spendly_csrf` cookie + `X-CSRF-Token` header) on refresh/logout.
- **Rate limiting is middleware** (`shared/rate_limit.rs`), applied to the
  `/api/v1/auth/*` paths, not inlined in handlers.

### Config additions (`shared/config.rs`)

`JWT_SECRET` (required), `SPENDLY_BOOTSTRAP_ADMIN_EMAIL` /
`SPENDLY_BOOTSTRAP_ADMIN_PASSWORD` (optional, bootstrap), `ACCESS_TOKEN_TTL_SECS`
(default 900), `REFRESH_TOKEN_TTL_SECS` (default 604800).

## Data model

`0002_auth.sql`: `users` + `refresh_tokens` (MySQL 8.4, `BINARY(16)` ids,
`CHAR(64)` token hash). DDL in `docs/auth.md` §7 — do not fork it.

## API

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/auth/register` | public | creates `user` |
| POST | `/api/v1/auth/login` | public | rate-limited |
| POST | `/api/v1/auth/refresh` | cookie + CSRF | rotates refresh |
| POST | `/api/v1/auth/logout` | auth + CSRF | revokes refresh |
| GET | `/api/v1/auth/me` | auth | profile |
| POST | `/api/v1/auth/password` | auth | bumps `token_version` |
| GET | `/api/v1/admin/users` | `super_admin` | list users |
| PATCH | `/api/v1/admin/users/{id}` | `super_admin` | set role / active |

Errors: RFC 9457 with stable codes per `docs/auth.md` §5
(`invalid_credentials`, `token_invalid`, `token_expired`, `refresh_invalid`,
`forbidden`, `email_taken`, `account_inactive`, `last_super_admin`, …).

## Security

Per `docs/auth.md` §6/§9: 15-min access token, 7-day refresh, algorithm pinned
(`HS256`, reject `alg: none`), `iss`/`aud`/`exp`/`nbf` validated, **no role claim**
(role read from DB per request), tokens in memory only (never `localStorage`),
generic `invalid_credentials` (no user enumeration), CSRF double-submit, tokens
redacted from logs.

## Tests (BDD — write first)

Unit (in-module): Argon2 hash/verify; JWT issue → verify → expired → wrong
secret; role parse; password policy; refresh hashing.

Integration (`#[sqlx::test]` + real MySQL) — from `docs/auth.md` §10:

- given valid credentials, when login, then access token + refresh cookie.
- given a wrong password, when login, then `invalid_credentials` and no token.
- given a rotated refresh token, when reused, then the family is revoked.
- given a `user`, when calling admin endpoints, then 403.
- given a password change, when the old access token is used, then 401.
- given no super_admin exists, when the app boots with env credentials, then
  exactly one is created.
- given registration with an existing email (case-insensitive), then
  `email_taken`.

E2E (Playwright) is **deferred with the UI** — it lands when the frontend auth
slice and design system exist.

## Tasks

- [ ] Add deps (argon2, jsonwebtoken, rand, sha2, hex, async-trait, axum-extra
      cookie, time) and `0002_auth.sql` migration
- [ ] Domain types + `AuthError`; ports
- [ ] Persistence adapters (MySQL) + security adapters (Argon2/JWT/random)
- [ ] `AuthService` + `bootstrap_admin`
- [ ] HTTP layer: DTOs, `AuthUser` extractor, role guard, handlers, cookies,
      CSRF, `From<AuthError> for AppError`
- [ ] Config + `AppState.auth` + main wiring
- [ ] SQLx offline cache: install `sqlx-cli`, `cargo sqlx prepare --workspace`,
      commit `.sqlx/`, `SQLX_OFFLINE=true` in the Jenkinsfile
- [ ] Rate-limiter **middleware** on the auth paths
- [ ] Unit + integration tests green against a real MySQL container
- [ ] README (env vars) + roadmap status update; commits on `develop`
- [ ] (Deferred) frontend auth UI + Playwright e2e, once a design system exists

## Acceptance criteria

- All BDD scenarios above pass (unit + integration).
- Refresh reuse revokes the token family; password change invalidates old access
  tokens and revokes refresh tokens.
- A `user` gets 403 on admin endpoints; `super_admin` passes.
- Bootstrap creates exactly one active super_admin when none exists, and refuses
  to remove the last one.
- `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` green;
  `.sqlx/` committed so `SQLX_OFFLINE=true cargo check` works without a DB.
- Wire responses use the stable problem codes from `docs/auth.md` §5.

## Deviations

- Auth UI was initially deferred; it landed after the design system: login,
  register and the app shell earlier, then settings/security and admin user
  management in Wave 1 (2026-12-04). Playwright e2e remains deferred to Wave 4.
- Rate limiting shipped as `shared/rate_limit.rs` middleware applied to
  `/api/v1/auth/*`, with a fixed-window per-IP limiter (20/min).
- Integration tests live under `apps/backend/tests/features/auth/integration/`,
  wired from `tests/features.rs` via `#[path]`; `#[sqlx::test]` creates temporary
  databases, so the test run needs a MySQL user allowed to create databases
  (e.g. `root`).
- JWT stays HS256 single-issuer; `.sqlx/` is committed and the Jenkinsfile sets
  `SQLX_OFFLINE=true`.

## Decisions (resolved before execution)

1. **Frontend auth UI is deferred** — no design system or color palette yet. This
   plan is API-only; e2e waits for the UI.
2. **Rate limiting lives in middleware** (`shared/rate_limit.rs`), applied to the
   auth paths, not inside handlers.
3. **JWT stays `HS256`, single issuer** for v1; `RS256`/JWKS only if a second
   verifier ever appears.
