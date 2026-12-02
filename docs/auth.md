# Authentication & Authorization — Spendly

Status: **locked v1** (2026-12-01)
Scope: multi-user auth, roles, and the permission matrix. Implements the security
context required by `docs/evaluation_criteria.md` [1] and the auth rules in
`docs/development-standard.md` §8.

---

## 1. Decisions (locked)

| Area | Decision |
| --- | --- |
| Roles | **`user`** and **`super_admin`** (minimum 2, option A) |
| Credential | email + password, hashed with **Argon2id** |
| Tokens | **JWT** access token (15 min) + opaque rotating **refresh token** |
| Authorization | role check + `owner_id` scoping in the application layer |
| User storage | `users` table, one role per user for v1 |
| Catalogs | global catalogs (`assets`, `categories`, `custodians`) managed by `super_admin` |

Passkeys are a future addition, not part of v1. The JWT layer is unchanged if
passkeys are added later.

**Explicitly out of scope for v1 (will be added later):** MFA / second factor,
password reset, and email verification at registration.

---

## 2. Roles

| Role | Purpose |
| --- | --- |
| `user` | Owns and manages their own financial data; reads global catalogs. |
| `super_admin` | Manages users/roles and the global catalogs that "feed" the app. |

Rules:
- Every account has exactly one role in v1 (`users.role ENUM('user','super_admin')`).
  Multi-role (a `user_roles` join table) is a future change; the permission checks
  are written so that migration is local.
- `super_admin` does **not** read other users' transactions, investments or
  balances. It manages identity and catalogs, not other people's money data.
- At least one active `super_admin` must always exist (enforced by bootstrap and by
  refusing to demote/deactivate the last one).

---

## 3. Permission matrix

Legend: ✅ allowed · 👁 read-only · ❌ denied · **own** = only rows with
`owner_id = current user`.

| Module / action | `user` | `super_admin` |
| --- | --- | --- |
| Auth: register, login, refresh, logout, me, change password | ✅ | ✅ |
| Transactions: list/create/read/update/delete | ✅ **own** | ✅ **own** |
| Investments / portfolio | ✅ **own** | ✅ **own** |
| Dashboards, insights, forecasts | ✅ **own** | ✅ **own** |
| Forecast parameters | ✅ **own** | ✅ **own** |
| Imports / sync sources | ✅ **own** | ✅ **own** |
| Assets catalog (read) | 👁 | ✅ read |
| Assets catalog (create/update/delete) | ❌ | ✅ |
| Categories catalog (read) | 👁 | ✅ read |
| Categories catalog (create/update/delete) | ❌ | ✅ |
| Custodians catalog (read) | 👁 | ✅ read |
| Custodians catalog (create/update/delete) | ❌ | ✅ |
| Users: list, assign role, activate/deactivate | ❌ | ✅ |
| Audit log | ❌ | ✅ |

This matrix is the "módulos funcionales repartidos entre roles" the rubric asks
for: `user` gets the finance modules, `super_admin` gets the admin modules.

---

## 4. Authentication flows

### 4.1 Register
`POST /api/v1/auth/register` → `201` with the public user profile.
- Email normalized to lowercase, unique. Password validated (min 12 chars).
- New accounts get role `user`.
- Public registration can be disabled later without changing the model.

### 4.2 Login
`POST /api/v1/auth/login` → `200`:
- verifies the password with Argon2id,
- returns `{ access_token, token_type: "Bearer", expires_in }`,
- sets the refresh cookie (see §6).

### 4.3 Refresh
`POST /api/v1/auth/refresh` (refresh cookie) → new access token + **rotated**
refresh token. Reuse of an already-rotated token revokes the whole token family.

### 4.4 Logout
`POST /api/v1/auth/logout` (auth + refresh cookie) → revokes the refresh token and
clears the cookie.

### 4.5 Me / change password
- `GET /api/v1/auth/me` → current profile (`id`, `email`, `role`).
- `POST /api/v1/auth/password` → verifies the old password, sets the new hash,
  bumps `users.token_version`, revokes all refresh tokens.

### 4.6 Bootstrap the first super_admin
On startup, if no active `super_admin` exists, create one from
`SPENDLY_BOOTSTRAP_ADMIN_EMAIL` / `SPENDLY_BOOTSTRAP_ADMIN_PASSWORD` (Jenkins
credentials / instance env). Never hard-code it. This satisfies the "SuperAdmin"
requirement without allowing self-promotion.

---

## 5. Endpoints

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/auth/register` | public | create `user` |
| POST | `/api/v1/auth/login` | public | rate-limited |
| POST | `/api/v1/auth/refresh` | cookie | rotates refresh |
| POST | `/api/v1/auth/logout` | auth | revokes refresh |
| GET | `/api/v1/auth/me` | auth | profile |
| POST | `/api/v1/auth/password` | auth | change password |
| GET | `/api/v1/categories` | auth | list catalog |
| POST/PATCH/DELETE | `/api/v1/categories/{id?}` | `super_admin` | catalog CRUD |
| GET | `/api/v1/custodians` | auth | list catalog |
| POST/PATCH/DELETE | `/api/v1/custodians/{id?}` | `super_admin` | catalog CRUD |
| GET | `/api/v1/assets` | auth | list catalog |
| POST/PATCH/DELETE | `/api/v1/assets/{id?}` | `super_admin` | catalog CRUD |
| GET | `/api/v1/admin/users` | `super_admin` | list users |
| PATCH | `/api/v1/admin/users/{id}` | `super_admin` | set role / active |
| — | `/api/v1/transactions`, `/investments`, … | auth | `owner_id`-scoped |

All errors use RFC 9457 `application/problem+json` with a stable `code`
(`invalid_credentials`, `token_invalid`, `token_expired`, `forbidden`,
`email_taken`, …).

---

## 6. Tokens

### 6.1 Access token (JWT)
- Algorithm **HS256**, secret from env (`SPENDLY_JWT_SECRET`), never committed.
- Lifetime **15 minutes**.
- Claims: `sub` (user id), `jti`, `tv` (token version), `iat`, `exp`,
  `iss = spendly`, `aud = spendly-web`.
- **No role claim.** The role and `active` flag are read from the database by the
  auth extractor, so a role change takes effect immediately and role data cannot go
  stale in a token.
- Verification pins the algorithm, checks signature/`exp`/`nbf`/`iss`/`aud` and a
  small clock skew; rejects `alg: none`.
- Held in frontend memory only — never `localStorage`/`sessionStorage`.

### 6.2 Refresh token
- Opaque random 256-bit value (base64url); only its **SHA-256 hash** is stored.
- Lifetime 7 days; **rotated on every refresh**; `replaced_by` links the chain.
- Stored in `refresh_tokens` with `family_id`, `expires_at`, `revoked_at`; reuse of
  a rotated token revokes the family.
- Delivered as `HttpOnly; Secure; SameSite=Strict; Path=/api/v1/auth` cookie.
- Logout and password change revoke it.

### 6.3 Revocation
Short access-token TTL is the primary control. `users.token_version` and the
`refresh_tokens` table provide explicit revocation (password change, logout,
admin deactivation).

---

## 7. Data model (MySQL)

```sql
CREATE TABLE users (
  id            BINARY(16) PRIMARY KEY,
  email         VARCHAR(255) NOT NULL UNIQUE,
  password_hash VARCHAR(255) NOT NULL,
  role          ENUM('user','super_admin') NOT NULL DEFAULT 'user',
  active        TINYINT(1) NOT NULL DEFAULT 1,
  token_version INT NOT NULL DEFAULT 0,
  created_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

CREATE TABLE refresh_tokens (
  id          BINARY(16) PRIMARY KEY,
  user_id     BINARY(16) NOT NULL,
  family_id   BINARY(16) NOT NULL,
  token_hash  CHAR(64) NOT NULL UNIQUE,
  expires_at  TIMESTAMP NOT NULL,
  revoked_at  TIMESTAMP NULL,
  replaced_by BINARY(16) NULL,
  created_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- audit_log: actor_id, action, target, result, trace_id, created_at
```

`owner_id BINARY(16) NOT NULL` is added to every user-owned table (transactions,
investment_ops, balance_snapshots, adjustments, sync_sources, forecast_params).

---

## 8. Enforcement (where the checks live)

1. **Identity** — an `AuthUser` HTTP extractor validates the JWT, loads the user,
   checks `active` and `token_version`, and yields `{ id, role }`.
2. **Role** — a `require_role(Role::SuperAdmin)` guard runs in the handler/route
   layer for admin endpoints, and the application use case re-checks it for
   defense in depth.
3. **Ownership** — every repository query filters by `owner_id = auth.id`; write
   queries include `owner_id` in the predicate. Missing/foreign rows return `404`
   or `403`, never a global read.
4. **UI** — the frontend hides what a role cannot do, but the server is the source
   of truth. Never rely on hiding buttons.

---

## 9. Security controls (auth-specific)

- Passwords: Argon2id (`argon2` crate), OWASP parameters (≥ 19 MiB, t=2, p=1);
  min length 12; reject empty/known-breached if a check is added later.
- No user enumeration: login returns the same error and comparable timing for
  unknown email and wrong password.
- Rate limit login/register/refresh per IP + email (e.g. 5/min) with backoff.
- CSRF: `SameSite=Strict` + a CSRF token on the refresh/logout endpoints.
- Redact `Authorization` and cookies from all logs; never log tokens or passwords.
- Audit log: login success/failure, refresh reuse, logout, role change,
  activate/deactivate, password change — actor, action, result, trace id.
- Tokens are never returned in `problem+json` errors or included in URLs.

---

## 10. Testing (TDD + BDD)

Scenarios to write before implementation (per `docs/development-standard.md` §7):

- **UC-40:** given valid credentials, when I log in, then I receive an access token
  and a refresh cookie; given a wrong password, then `invalid_credentials` and no
  token.
- **Refresh:** given a rotated refresh token, when it is reused, then the token
  family is revoked and the request is rejected.
- **Roles:** given a `user`, when they call catalog write/admin endpoints, then
  `403`; given a `super_admin`, then allowed.
- **Ownership:** given user A, when they request user B's transaction id, then
  `404`/`403` and no data leaks.
- **Revocation:** given a password change, when an old access token is used past
  `token_version`, then `401`.
- **Bootstrap:** given no super_admin exists, when the backend starts, then exactly
  one is created from env.

---

## 11. Deferred (future work)

Out of scope for v1, to be integrated later without changing the JWT model:

1. **Email verification** at registration.
2. **Password reset** flow (email token or admin-assisted).
3. **MFA / passkeys** as a second factor.
4. Multi-role users (`user_roles` join table) — v1 keeps one role per user.
