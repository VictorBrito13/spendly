# Database ERD — Proposal

Status: **proposed** (2026-12-02) — for review before module plans execute.
Sources: `docs/use-cases-and-research.md` §3 (data model draft) and `docs/auth.md`
§7 (auth tables). This diagram is the proposal for the database entities,
properties and cardinality; migrations are delivered **per module** as the roadmap
builds them.

Conventions (locked in `docs/development-standard.md`):

- All ids are `BINARY(16)` (`uuid::Uuid`, generated in the application).
- Money/quantities are `DECIMAL(24, 8)` — never floats.
- Timestamps are `TIMESTAMP` in UTC; `DATE` columns are the user's local calendar date.
- Enums are `VARCHAR` + `CHECK` constraints; the DB is the source of truth.
- Assets use a **two-level taxonomy (locked):** `class ∈ {fiat, crypto,
  commodity, security}` and nullable `kind` constrained per class — `coin |
  stablecoin` (crypto), `metal` (commodity), `stock | etf | bond` (security);
  `NULL` for fiat. `class` drives valuation/liquidity/pricing; `kind` refines it.
- Every user-owned row carries `owner_id NOT NULL` (multi-user from day one).

---

## Diagram

```mermaid
erDiagram
    USERS ||--o{ REFRESH_TOKENS : "has sessions"
    USERS ||--o{ TRANSACTIONS : "owns"
    USERS ||--o{ INVESTMENT_OPS : "owns"
    USERS ||--o{ BALANCE_SNAPSHOTS : "owns"
    USERS ||--o{ ADJUSTMENTS : "owns"
    USERS ||--o{ SYNC_SOURCES : "owns"
    USERS ||--o{ FORECAST_PARAMS : "owns"
    CATEGORIES |o--o{ TRANSACTIONS : "categorizes (nullable)"
    CUSTODIANS |o--o{ TRANSACTIONS : "holds (nullable)"
    CUSTODIANS |o--o{ INVESTMENT_OPS : "holds (nullable)"
    CUSTODIANS ||--o{ BALANCE_SNAPSHOTS : "reports"
    ASSETS ||--o{ INVESTMENT_OPS : "is traded as"
    ASSETS ||--o{ PRICE_SNAPSHOTS : "priced by"
    ASSETS ||--o{ BALANCE_SNAPSHOTS : "balances of"
    SYNC_SOURCES ||--o{ SYNC_RUNS : "produces"
    REFRESH_TOKENS |o--o| REFRESH_TOKENS : "replaced_by (self)"

    USERS {
        uuid id PK
        varchar email UK "unique, lowercased"
        varchar password_hash "argon2id"
        varchar role "user | super_admin"
        bool active
        int token_version
        timestamp created_at
        timestamp updated_at
    }
    REFRESH_TOKENS {
        uuid id PK
        uuid user_id FK
        uuid family_id "token family for reuse detection"
        char64 token_hash UK "sha-256 hex of the raw token"
        timestamp expires_at
        timestamp revoked_at "nullable"
        uuid replaced_by FK "nullable, self-reference"
        timestamp created_at
    }
    ASSETS {
        uuid id PK
        varchar symbol UK "MXN, USD, BTC, ETH, USDC, ..."
        varchar class "fiat | crypto | commodity | security"
        varchar kind "nullable: coin | stablecoin | metal | stock | etf | bond"
        int decimals "2 for fiat, 8 for everything else"
        timestamp created_at
    }
    CATEGORIES {
        uuid id PK
        varchar name UK "Necesario, Opcional, Extraordinario, Cultura"
        bool counts_as_real_spending
        timestamp created_at
    }
    CUSTODIANS {
        uuid id PK
        varchar name UK "Revolut, Mercado Pago, Bitso, Tangem, MEXC, Phantom"
        varchar type "bank | exchange | wallet | cash"
        bool active
        timestamp created_at
    }
    TRANSACTIONS {
        uuid id PK
        uuid owner_id FK
        date date "user-local calendar date"
        varchar type "income | expense | transfer"
        decimal amount "DECIMAL(24,8)"
        varchar currency "default MXN"
        uuid category_id FK "nullable"
        text note "nullable"
        uuid custodian_id FK "nullable"
        varchar source "manual | mercadopago | bitso | onchain | import"
        varchar external_id "nullable"
        varchar status "pending | confirmed"
        timestamp created_at
        timestamp updated_at
    }
    INVESTMENT_OPS {
        uuid id PK
        uuid owner_id FK
        date date
        uuid asset_id FK
        varchar type "buy | sell | transfer | bonus | yield | adjustment | conversion_in | conversion_out"
        decimal quantity "DECIMAL(24,8); signed only for adjustment"
        decimal fiat_amount "nullable"
        varchar fiat_currency "default MXN; MVP accepts MXN only"
        decimal price_usd "nullable"
        decimal fee_usd "default 0; excluded from PNL, reported separately"
        uuid custodian_id FK "nullable"
        uuid custodian_to_id FK "nullable; transfers only"
        uuid conversion_id "nullable; links conversion_out/in"
        text note "nullable; required reason for adjustment"
        varchar source "manual | mercadopago | bitso | onchain | import"
        varchar external_id "nullable"
        timestamp created_at
        timestamp updated_at
    }
    BALANCE_SNAPSHOTS {
        uuid id PK
        uuid owner_id FK
        date date
        uuid custodian_id FK
        uuid asset_id FK
        decimal quantity
        varchar source "api | manual"
    }
    PRICE_SNAPSHOTS {
        uuid id PK
        date date
        uuid asset_id FK
        decimal price_usd
        decimal price_mxn "nullable"
        varchar provider
    }
    ADJUSTMENTS {
        uuid id PK
        uuid owner_id FK
        date month "first day of month"
        decimal amount "replaces 'Ajuste de conciliación'"
        varchar reason
    }
    SYNC_SOURCES {
        uuid id PK
        uuid owner_id FK
        varchar type "mercadopago | bitso | wallet"
        text encrypted_config "never returned by the API"
        timestamp last_sync "nullable"
        varchar status
    }
    SYNC_RUNS {
        uuid id PK
        uuid source_id FK
        timestamp started_at
        timestamp finished_at "nullable"
        int new_items
        int errors
        text details "nullable, what failed and why"
    }
    FORECAST_PARAMS {
        uuid id PK
        uuid owner_id FK
        decimal planned_monthly_savings
        decimal conservative_haircut
        decimal annual_change_volatiles
        decimal annual_yield_stables
    }
```

---

## Cardinality

| Relationship | Cardinality | FK side | Notes |
| --- | --- | --- | --- |
| users → refresh_tokens | 1 : 0..N | required | one row per issued token |
| refresh_tokens → refresh_tokens | 0..1 : 0..1 | nullable, self | rotation chain; reuse revokes the family |
| users → transactions / investment_ops / balance_snapshots / adjustments / sync_sources / forecast_params | 1 : 0..N | required | every query is owner-scoped |
| categories → transactions | 0..1 : 0..N | nullable | `ON DELETE RESTRICT` (see note) |
| custodians → transactions | 0..1 : 0..N | nullable | `ON DELETE RESTRICT` (see note) |
| custodians → investment_ops | 0..1 : 0..N | nullable | `ON DELETE RESTRICT` (see note) |
| custodians → balance_snapshots | 1 : 0..N | required | balance per custodian |
| assets → investment_ops | 1 : 0..N | required | `ON DELETE RESTRICT` |
| assets → price_snapshots | 1 : 0..N | required | price history per asset/day |
| assets → balance_snapshots | 1 : 0..N | required | balance per asset |
| sync_sources → sync_runs | 1 : 0..N | required | run log per source |

**FK note (MySQL 8.4):** a `CHECK` constraint may not reference a column whose FK
uses `ON DELETE SET NULL`/`CASCADE`. Because the transfer/amount `CHECK`s cover
`category_id`/`custodian_id`/`custodian_to_id`, those FKs use `ON DELETE RESTRICT`
in `0004`/`0005`. Catalog deletion is already blocked when in use (409), so the
API behaviour is unchanged; `0001`'s `SET NULL` actions are superseded for these
columns.

---

## Keys & constraints

| Entity | Unique / special |
| --- | --- |
| `users` | `email` unique (lowercased) |
| `refresh_tokens` | `token_hash` unique |
| `assets` / `categories` / `custodians` | `symbol` / `name` / `name` unique (global catalogs) |
| `transactions` | `UNIQUE(owner_id, source, external_id)` — idempotent sync |
| `investment_ops` | `UNIQUE(owner_id, source, external_id)` — idempotent sync |
| `price_snapshots` | `UNIQUE(date, asset_id, provider)` |
| enums | `CHECK` constraints mirror the Rust enums |

---

## Entity → module mapping

| Entity | Module | Phase |
| --- | --- | --- |
| `users`, `refresh_tokens` | m1.1 auth | Phase 1 |
| `assets`, `categories`, `custodians` | m1.2 catalogs | Phase 1 |
| `transactions` | m1.3 transactions | Phase 1 |
| `investment_ops`, `balance_snapshots` | m1.4 investments | Phase 1 |
| `price_snapshots` | m1.5 prices | Phase 1 |
| `forecast_params` | m1.6 dashboards | Phase 1 |
| `adjustments` | m2.6 reconciliation | Phase 2 |
| `sync_sources`, `sync_runs` | m2.4 sync engine | Phase 2 |

Phase 3 modules (capture, budgets, goals, comparison) may add entities later;
they will extend this diagram, not fork it.

---

## Deltas vs the database today

1. `0001_init` (applied) has **no `owner_id`** on `transactions` / `investment_ops`
   — the multi-user decision landed after it. The owning modules (m1.3, m1.4) add
   `owner_id BINARY(16) NOT NULL` and switch the unique key to
   `(owner_id, source, external_id)` in their migrations. No production data
   exists, so this is a cheap, safe change.
2. `users` / `refresh_tokens` arrive with m1.1 (this auth plan, `0002_auth.sql`).
3. `balance_snapshots`, `adjustments`, `sync_sources`, `sync_runs`,
   `forecast_params` do not exist yet; each module creates its own tables with the
   types above.
