# Spendly

Personal finance app: a Rust backend (Axum + SQLx + MySQL) and a PWA frontend.
See [`docs/use-cases-and-research.md`](docs/use-cases-and-research.md) for the product
scope, use cases, data model and research topics. Engineering conventions are in
[`docs/development-standard.md`](docs/development-standard.md), infrastructure and
deployment in [`docs/provision.md`](docs/provision.md), and auth/roles in
[`docs/auth.md`](docs/auth.md).

The app is read-only with respect to money: it records and analyses, it never moves funds.

## Repository layout

```text
apps/
  backend/            Rust/Axum API (feature-based + hexagonal per feature)
    migrations/       SQLx migrations
    src/
      features/       one folder per feature (health, transactions, ...)
        <feature>/
          domain/       entities, value objects, errors, ports
          application/  use cases
          adapters/     http, persistence (and other I/O)
      shared/         cross-cutting kernel: config, db, state, error, jobs
      lib.rs
      main.rs         binary edge
  frontend/           Next.js (App Router) PWA
    public/           Manifest, icons, service worker, offline fallback
    src/app/          App Router pages, layout and metadata
    src/components/   PWA registration and install prompt
docs/                 Standards, provision runbook, auth, roadmap and plans
```

## Prerequisites

- Rust (stable, edition 2024)
- MySQL 8.4 (or Docker)
- Node.js 20+ and pnpm
- `sqlx-cli` (optional, for managing migrations manually)

## Getting started

### Backend

```bash
cp .env.example .env
docker compose up -d          # start MySQL
cargo run -p spendly-backend  # runs migrations on startup
```

The API listens on `http://localhost:8080`.

```bash
curl localhost:8080/health      # {"status":"ok"}
curl localhost:8080/health/db   # {"status":"ok","database":"ok"}
```

### Frontend

```bash
cd apps/frontend
cp .env.example .env
pnpm install
pnpm dev                        # http://localhost:3000
```

The frontend is a Next.js App Router PWA. The service worker only runs in a
production build (`pnpm build && pnpm start`); see
[`apps/frontend/README.md`](apps/frontend/README.md) for PWA details.

### Run both applications

```bash
tools/dev.sh          # start MySQL (Docker), the API and the web app
tools/dev.sh --no-db  # skip MySQL startup and use an existing database
```

The script creates `.env` files from the examples when missing, runs the API on
`:8080` and the frontend on `:3000`, and stops both on Ctrl-C. If either port is
already taken, it picks the next free one and prints the chosen URL; override
with `BACKEND_PORT` / `FRONTEND_PORT`. MySQL is left running for the next start.

### Auth API

The auth API is implemented, and the frontend serves the sign-in and sign-up
screens at `/login` and `/register`.

- Required env: `JWT_SECRET` (see `.env.example`).
- Optional `SPENDLY_BOOTSTRAP_ADMIN_EMAIL` / `SPENDLY_BOOTSTRAP_ADMIN_PASSWORD`
  create the first `super_admin` on startup when none exists.
- Endpoints under `/api/v1`: `POST /auth/register`, `/auth/login`,
  `/auth/refresh`, `/auth/logout`, `GET /auth/me`, `POST /auth/password`, and
  `GET|PATCH /admin/users` (`super_admin` only).
- The frontend calls these through the Next.js `/api` rewrite, keeping requests
  same-origin so the `HttpOnly` refresh cookie is sent. Set
  `NEXT_PUBLIC_API_URL` to the backend origin (default `http://localhost:8080`).
- Registration signs the new account in automatically and opens the dashboard
  at `/`, which is protected by a client-side session gate.

## Development

```bash
cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Integration tests use `#[sqlx::test]`, which creates temporary databases, so
point `DATABASE_URL` at a MySQL user allowed to create them (e.g. `root`):

```bash
DATABASE_URL=mysql://root:root@localhost:3306/spendly cargo test --workspace
```

The SQLx offline cache is committed in `.sqlx/`; use `SQLX_OFFLINE=true` for
builds without a database.

Frontend:

```bash
cd apps/frontend
pnpm lint
pnpm build
```

### Git hooks

Local hooks are managed by [lefthook](https://github.com/evilmartians/lefthook)
(fmt + clippy on commit, Conventional Commits check, tests on push). Install once
per clone:

```bash
cargo install lefthook
lefthook install
```

CI (Jenkins) remains the source of truth; bypass hooks only in emergencies.

## Migrations

Migrations live in `apps/backend/migrations` and are applied automatically on startup.
To add one, create a new `NNNN_description.sql` file (e.g. `0002_add_sync_tables.sql`).
