# Plans

One plan per roadmap module. Naming: `<NN>-<module>.md`, where `NN` matches the
roadmap order (e.g. `01-auth.md`). A plan is written **before** any code for that
module and reviewed together.

## Plan template

Copy this skeleton for a new plan:

```markdown
# <NN>. <Module> — Plan

Status: proposed | reviewed | executing | done
Roadmap ref: m<phase>.<n> — roadmap.md

## Goal
One paragraph: what this module delivers and why.

## Scope
- Use cases covered: UC-…
- Out of scope (deferred to): …

## Dependencies
- Requires: …
- Enables: …

## Design
### Domain
Entities, value objects, invariants, errors.
### Application
Use cases (function-level list) and ports (traits).
### Adapters
- http: routes, DTOs, guards
- persistence: tables, queries
- (other adapters as needed)

## Data model
Migration file(s) and key DDL notes (MySQL 8.4 types).

## API
| Method | Path | Role | Notes |

## Security
AuthZ rules, ownership scoping, secrets, validation.

## Tests (BDD — write first)
- given … when … then …  (unit / integration / e2e)

## Tasks
- [ ] …

## Acceptance criteria
- …

## Open questions
- …
```

## Rules

- Plans are numbered in roadmap order; a module's plan file must exist before
  implementation starts.
- Update the module's status in `../roadmap.md` when the plan is written and when
  the module ships.
- Keep plans honest: mark deviations as "Deviation" sections instead of silently
  editing scope after execution started.

## V2 automation plan set (2026-12-05)

Phase 2 is planned as five wave-ordered plans (contracts are frozen by 08):

| Plan | Module | Wave |
| --- | --- | --- |
| `08-sync-foundation.md` | m2.11 + m2.4 core: sync schema, `SyncSource` contracts, secrets, orchestrator, connect/status API | A |
| `09-integration-mercadopago.md` | m2.1 OAuth + report adapter (parallel) | B |
| `10-integration-bitso.md` | m2.2 HMAC ledger adapter (parallel) | B |
| `11-integration-onchain.md` | m2.3 EVM + BTC + Tron adapters (parallel) | B |
| `12-sync-completion.md` | m2.4 finish + m2.5 matching + pending inbox + sync dashboard | C |

Note: the roadmap's original file names (`08-integration-mercadopago.md`,
`09-integration-bitso.md`, `10-integration-wallets.md`, `11-sync-engine.md`,
`17-secrets.md`) shift to the numbers above; updating `roadmap.md` wording is an
owner action recorded in 08.
