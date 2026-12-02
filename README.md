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
  backend/            Rust/Axum API
    migrations/       SQLx migrations
    src/
      config.rs       Environment configuration
      db.rs           Connection pool + migrations
      error.rs        Shared error type and HTTP mapping
      state.rs        Shared application state
      routes/         HTTP handlers (health, versioned API)
      domain/         Domain models (exact decimals, never f64)
      jobs.rs         Background worker loop (sync/prices later)
  frontend/           Next.js (App Router) PWA
    public/           Manifest, icons, service worker, offline fallback
    src/app/          App Router pages, layout and metadata
    src/components/   PWA registration and install prompt
docs/                 Product research and specs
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

## Development

```bash
cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Frontend:

```bash
cd apps/frontend
pnpm lint
pnpm build
```

## Migrations

Migrations live in `apps/backend/migrations` and are applied automatically on startup.
To add one, create a new `NNNN_description.sql` file (e.g. `0002_add_sync_tables.sql`).
