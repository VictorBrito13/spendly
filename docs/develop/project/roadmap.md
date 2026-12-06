# Spendly — Development Roadmap

Status: **v1 implemented — Phase 1 complete** (2026-12-05)
This is the source of truth for **what we build and in which order**. Each module
gets one plan under `docs/develop/project/plans/` before any code is written.

Use case IDs refer to `docs/use-cases-and-research.md` §2.

---

## How this works

1. Every module below has exactly one plan: `plans/<NN>-<module>.md`.
2. Status values: `planned` · `in-progress` · `done` · `deferred`.
3. No module starts coding before its plan exists and has been reviewed.
4. Each plan specifies its BDD scenarios (TDD first) before implementation, per
   `docs/development-standard.md` §7.
5. Backend module `mX.Y` maps to `apps/backend/src/features/<module>`; the plan
   includes the matching frontend slice (`apps/frontend/features/<module>`) when it
   has UI.
6. Feature order inside a phase is also the suggested build order.

---

## Phase 0 — Platform (mostly done)

| Module | What | Depends on | Plan | Status |
| --- | --- | --- | --- | --- |
| m0.1 | Backend scaffold: workspace, Axum + SQLx, health routes | — | — (done before roadmap) | done |
| m0.2 | MySQL migration: schema `0001_init`, pool, migrations-on-startup | m0.1 | — | done |
| m0.3 | Frontend shell: Next.js App Router PWA (manifest, service worker) | — | — | done |
| m0.4 | Feature-based restructure of the backend (`features/`, `shared/`) | m0.1 | `00-platform.md` | done |
| m0.5 | Problem+json errors with stable codes (RFC 9457) + typed `AppError` | m0.4 | `00-platform.md` | done |
| m0.6 | Quality gates: lefthook hooks, `deny.toml`, Jenkinsfile skeleton | — | `00-platform.md` | done |

Notes:
- m0.4/m0.5 are folded into `00-platform.md` and executed together with m1.1
  (auth is the first real feature to exercise the layout).
- Config already carries `DATABASE_URL`/`PORT`/`ENVIRONMENT`; the auth plan adds
  JWT/bootstrap settings.

---

## Phase 1 — MVP (replace the sheet)

Goal: everything needed to stop using the Google Sheets workbook.

| Module | What | UCs | Depends on | Plan | Status |
| --- | --- | --- | --- | --- | --- |
| m1.1 | **Auth & identity**: register/login/refresh/logout/me/change-password, `user` + `super_admin` roles, JWT access + rotating refresh, admin user management, bootstrap super_admin | UC-40, UC-46 | m0.4, m0.5 | `01-auth.md` | done |
| m1.2 | **Catalogs**: global `assets`, `categories`, `custodians`; `super_admin` CRUD, users read | UC-45 (+UC-02 read) | m1.1 | `02-catalogs.md` | done |
| m1.3 | **Transactions**: entry, edit, soft delete, search/filter (date, category, text, source); transfers rule | UC-01, UC-02, UC-03 | m1.2 | `03-transactions.md` | done |
| m1.4 | **Investments**: buy/sell/transfer/bonus/yield/adjustment/conversion ops; portfolio by asset/custodian; PNL & return; liquidity ratio; fees | UC-20, UC-21, UC-22, UC-24 | m1.2 | `04-investments.md` | done |
| m1.5 | **Prices & FX (automated)**: CMC primary + CoinGecko fallback, scheduled refresh + manual trigger/override | UC-44 | m1.2 | `05-prices.md` | done |
| m1.6 | **Dashboards**: monthly savings summary, insights KPIs, 3-scenario forecast with editable parameters | UC-30, UC-31, UC-32 | m1.3, m1.4, m1.5 | `06-dashboards.md` | done |
| m1.7 | **Imports**: Sheets/CSV history import with header mapping, preview + duplicate detection | UC-04, UC-05 | m1.3, m1.4 | `07-imports.md` | done |

Frontend slices inside Phase 1 plans: auth UI, admin catalog UI, transactions UI,
investments UI, dashboard UI, import UI.

**Phase 1 complete (2026-12-05):** all m1.x modules are `done`, including the
frontend slices. Wave 4 added Playwright E2E, per-app Dockerfiles, the Compose
stack (`backend_net`/`frontend_net`), `cargo deny` green, and the release README.
Remaining for deployment is the edge nginx stack (`docs/provision.md`) and the
Jenkins deploy jobs.

Every business formula in m1.4/m1.6 must have a numeric test traced back to the
workbook (`docs/examples/Gastos.xlsx`, research Topic 9).

---

## Phase 2 — Automation (V2)

Goal: stop typing what can be read; keep the sheet-like reconciliation.

| Module | What | UCs | Depends on | Plan | Status |
| --- | --- | --- | --- | --- | --- |
| m2.1 | **Mercado Pago integration** (read-only) | UC-10 | m1.3 | `08-integration-mercadopago.md` | planned |
| m2.2 | **Bitso integration** (read-only keys, HMAC) | UC-11 | m1.3 | `09-integration-bitso.md` | planned |
| m2.3 | **On-chain wallets** (public addresses per network) | UC-12 | m1.3 | `10-integration-wallets.md` | planned |
| m2.4 | **Sync engine**: manual + scheduled jobs, run logs, pending-category approval | UC-13, UC-14 | m2.1–m2.3 | `11-sync-engine.md` | planned |
| m2.5 | **Duplicates & internal transfers** detection | UC-15 | m2.4 | `11-sync-engine.md` (same plan) | planned |
| m2.6 | **Reconciliation flow**: calculated vs real balances, explicit adjustments | UC-25 | m2.4 | `12-reconciliation.md` | planned |
| m2.7 | **Price history backfill** (paid tier) + provider hardening | UC-44 | m1.5 | `13-prices-automation.md` | planned |
| m2.8 | **Recurring expenses & subscriptions** | UC-07 | m1.3 | `14-recurring.md` | planned |
| m2.9 | **Net-worth projection + emergency fund** | UC-33, UC-34 | m1.6 | `15-forecast-advanced.md` | planned |
| m2.10 | **Exports & encrypted backup** | UC-42 | m1.3 | `16-exports.md` | planned |
| m2.11 | **Secret management** (API keys encrypted at rest, never shown again) | UC-41 | m2.1–m2.3 | `17-secrets.md` | planned |
| m2.12 | **PWA offline queue + notifications** | UC-43 | m1.3 | `18-pwa-offline.md` | planned |

---

## Phase 3 — Extras (V3)

| Module | What | UCs | Depends on | Plan | Status |
| --- | --- | --- | --- | --- | --- |
| m3.1 | **Capture from screenshot** (upload → extract → confirm) | UC-06 | m1.3 | `19-capture.md` | planned |
| m3.2 | **Budgets & alerts** per category | UC-36 | m1.6 | `20-budgets.md` | planned |
| m3.3 | **Savings goals** with progress | UC-37 | m1.6 | `21-goals.md` | planned |
| m3.4 | **Comparison** vs age group / Mexican average with source + confidence | UC-35 | m1.6 | `22-comparison.md` | planned |

---

## Explicitly deferred (locked in `docs/auth.md` §11)

- MFA / second factor
- Password reset flow
- Email verification at registration
- Multi-role users (`user_roles` join table)

These are future additions; none block Phase 1.

---

## Open items tracking the roadmap

- Research spikes 1–3 (Mercado Pago, Bitso, on-chain) should run before or in
  parallel with Phase 2 planning; they do not block Phase 1.
- The rubric requires "3 projects on one EC2"; projects 2/3 are external — their
  nginx `server_name`s stay open in `docs/provision.md` §12.
