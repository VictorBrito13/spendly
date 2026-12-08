# 21. Savings Goals — Plan

Status: **done** (2026-12-07)
Roadmap ref: `m3.3` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/use-cases-and-research.md` (UC-37; UC-47 companion drafts
goals), `docs/develop/project/plans/03-transactions.md` (money rules, classification),
`docs/develop/project/plans/06-dashboards.md` (surplus/forecast context),
`docs/develop/UX-UI/UI/design-system/design-system/routes/goals.md` (route,
components, copy), `docs/development-standard.md` (§§1–8).

## Goal

Give the user **savings goals** ("Viaje a Oaxaca", "Fondo de emergencia", "Nueva
laptop") with a target amount, an optional target date, a progress bar and a pace
line that answers "how am I doing?" ("te faltan $2,100 al mes"). Progress is
tracked with explicit **contributions** recorded against a goal — not with
transactions — because putting money toward a goal is normally an *allocation* of
money that stays in the same bank/custodian. A contribution must never
double-count as spending or income, and a user who never logs contributions still
gets a useful deadline countdown. Goals are fully usable without the companion
chat; the companion (m3.5) can only *draft* goals/contributions for the user to
accept.

## Scope

- Use cases: **UC-37** (goal with amount, date, progress). Enables **UC-47**.
- In scope:
  - Goal CRUD (create, list with progress, get, update, archive/soft delete).
  - Contributions (record, list, delete/correct) and derived progress/pace.
  - Frontend `/goals` per the design system: goal cards with progress, create/edit
    in dialog (desktop) / drawer (mobile), quick contribution, "Lograda" badge.
- Out of scope / deferred:
  - Linking goals to `transactions` (e.g. tagging a real transfer to a savings
    custodian). Deliberately deferred: most goals keep money in place, and a
    linked transfer would double-count.
  - Automatic monthly distribution of the surplus across goals (roadmap note:
    possible v2 with a confirm step; the companion chat is the v1 friction
    killer for logging).
  - Goal categories/icons, shared goals, recurring auto-contributions.
  - Budgets (`m3.2`) and comparison (`m3.4`).
  - Projected-completion date from the `/insights` forecast (design-system note);
    v1 shows required monthly pace only.

## Dependencies

- **Requires:** `m1.1` auth (owner scoping), `m1.3` transactions only for money
  formatting/domain conventions (no FK to transactions).
- **Enables:** `m3.5` planning companion (drafts goals/contributions), and a
  future budgets/forecast cross-linking.

## Design

### Domain (`apps/backend/src/features/goals/domain/`)

Files: `goal.rs`, `contribution.rs`, `progress.rs`, `error.rs`, `mod.rs`.

```text
Goal {
    id: Uuid,
    owner_id: Uuid,
    name: String,                 // 1..=120 chars, trimmed
    target: Money,                // MXN, > 0, ≤ 2 dp
    target_date: Option<NaiveDate>,
    note: Option<String>,         // ≤ 500 chars
    status: GoalStatus,           // Active | Archived
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

Contribution {
    id: Uuid,
    owner_id: Uuid,
    goal_id: Uuid,
    amount: Money,                // MXN, > 0, ≤ 2 dp
    date: NaiveDate,              // user-local calendar date
    note: Option<String>,         // ≤ 500 chars
    created_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

Progress {                        // derived, never stored
    saved: Money,
    target: Money,
    remaining: Money,             // max(target - saved, 0)
    ratio_bps: u32,               // 0..=10000 (basis points, no floats)
    achieved: bool,               // saved >= target
}

Pace {                            // derived when target_date is set and active
    months_left: u32,             // calendar-month distance now → target_date, min 1
    required_monthly: Money,      // remaining / months_left, 2 dp (round half up)
    average_monthly: Option<Money>, // saved / months since created, min 1
    on_track: bool,               // average_monthly >= required_monthly
}
```

Invariants (validated on create **and** on the patched entity):
1. `target.amount > 0`, MXN, ≤ 2 dp.
2. `name` trimmed, non-empty, ≤ 120 chars; `note` ≤ 500 chars, empty → `None`.
3. `target_date`, when present, must be **after** the goal's creation date (a
   deadline in the past is allowed after the fact only by editing the date
   forward — creating a new goal with a past date is `Validation`).
4. Contributions: `amount > 0`, MXN, ≤ 2 dp; `date` is a valid local date and not
   more than **1 day** in the future; only `Active` goals accept contributions
   (`GoalArchived` error).
5. An `Archived`/soft-deleted goal accepts no new contributions and is excluded
   from list/get progress (foreign or deleted → `NotFound`).
6. `achieved` is derived (`saved >= target`), not a stored status: contributions
   can be corrected and a goal can leave the achieved state. `Archived` is the
   user action (stop tracking without deleting history).
7. `id` generated in the application; `owner_id` always from `AuthUser`.
8. Pace math uses an injected `Clock` (no `Utc::now()` in domain code); rounding
   is defined here (`Money::round_mxn_half_up`), never in adapters.

`GoalError`: `NotFound`, `ContributionNotFound`, `GoalArchived`,
`Validation(String)`, `Internal`.

### Application (`apps/backend/src/features/goals/application/`)

Ports (`ports.rs`):
- `GoalRepository` (async): `create`, `find(owner_id, id)` (live only),
  `list(owner_id, include_archived)`, `update(owner_id, &Goal)`,
  `soft_delete(owner_id, id)`, `archive(owner_id, id)`.
- `ContributionRepository` (async): `create`, `find(owner_id, id)`,
  `list_for_goal(owner_id, goal_id)`, `delete(owner_id, id)`.
- `ProgressReader`: `saved_total(owner_id, goal_id) -> Money` (SUM of live
  contributions; adapters may aggregate in SQL with `COALESCE(SUM(...),0)`).
- `Clock`, `AuditSink` (same pattern as transactions).

`GoalService` use cases:
- `create(owner_id, NewGoal) -> Goal` — validate, persist, audit.
- `list(owner_id, include_archived) -> [GoalView]` — each with `Progress` + `Pace`.
- `get(owner_id, id) -> GoalView`.
- `update(owner_id, id, GoalChanges) -> GoalView` — whitelist (name, target,
  target_date, note, status); re-validate; audit.
- `archive(owner_id, id) -> ()` — status `Archived` (reversible via update).
- `delete(owner_id, id) -> ()` — soft delete (sets `deleted_at`), history retained.
- `add_contribution(owner_id, goal_id, NewContribution) -> Contribution` — goal
  owner-scoped and active, validate, persist, audit.
- `list_contributions(owner_id, goal_id) -> [Contribution]` — date DESC, cap 500.
- `delete_contribution(owner_id, goal_id, contribution_id) -> ()` — soft delete
  (correction), audit.

`GoalView = { goal, progress: Progress, pace: Option<Pace>, contributions_count }`
— assembled by the application from the repository aggregates; HTTP serializes it.

### Adapters

**HTTP (`adapters/http/`):** DTOs with `deny_unknown_fields`; decimal strings;
`Patch<T>` semantics for `target_date`/`note`; thin handlers over the service;
`From<GoalError> for AppError`. Tenant: `AuthUser` extractor only.

**Persistence (`adapters/persistence/`):** `sqlx::query!`/`query_as!`; every
predicate includes `owner_id = ?` and `deleted_at IS NULL` on live reads; sums via
`COALESCE(SUM(amount), 0)`; errors mapped (`RowNotFound` → `NotFound`).

## Data model

### `apps/backend/migrations/0012_goals.sql` (this module owns exactly one)

```sql
create table goals (
    id          binary(16) primary key,
    owner_id    binary(16) not null,
    name        varchar(120) not null,
    target_amount decimal(24, 8) not null,
    target_date date null,
    note        text null,
    status      varchar(20) not null default 'active',
    created_at  timestamp not null default current_timestamp,
    updated_at  timestamp not null default current_timestamp on update current_timestamp,
    deleted_at  timestamp null,
    constraint goals_status_check check (status in ('active', 'archived')),
    constraint goals_target_positive_check check (target_amount > 0),
    constraint goals_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    index goals_owner_deleted_idx (owner_id, deleted_at, created_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table goal_contributions (
    id         binary(16) primary key,
    owner_id   binary(16) not null,
    goal_id    binary(16) not null,
    amount     decimal(24, 8) not null,
    date       date not null,
    note       text null,
    created_at timestamp not null default current_timestamp,
    deleted_at timestamp null,
    constraint goal_contributions_amount_positive_check check (amount > 0),
    constraint goal_contributions_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    constraint goal_contributions_goal_fk foreign key (goal_id) references goals (id) on delete cascade,
    index goal_contributions_owner_goal_idx (owner_id, goal_id, date)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
```

Notes: `goal_contributions` has no FK to `transactions` (deliberate — see Scope);
`deleted_at` keeps correction history; sums always filter `deleted_at IS NULL`.

## API

All routes under `/api/v1`; authenticated owner.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| GET | `/api/v1/goals?include_archived=` | auth (owner) | `{items:[GoalView]}` with progress/pace |
| POST | `/api/v1/goals` | auth (owner) | 201; `{name,target_amount,target_date?,note?}` |
| GET | `/api/v1/goals/{id}` | auth (owner) | 200; foreign/missing → `goal_not_found` |
| PATCH | `/api/v1/goals/{id}` | auth (owner) | explicit partial update; re-validates |
| DELETE | `/api/v1/goals/{id}` | auth (owner) | soft delete; 204 |
| POST | `/api/v1/goals/{id}/contributions` | auth (owner) | 201; `{amount,date,note?}` |
| GET | `/api/v1/goals/{id}/contributions` | auth (owner) | `{items:[…]}`, date DESC |
| DELETE | `/api/v1/goals/{id}/contributions/{cid}` | auth (owner) | soft delete; 204 |

`GoalView` wire shape: `{ id, name, target_amount (string), target_date,
note, status, created_at, updated_at, progress: {saved, remaining, ratio_bps,
achieved}, pace: {months_left, required_monthly, average_monthly, on_track}|null }`.

Stable problem codes: `goal_not_found` (404), `contribution_not_found` (404),
`goal_archived` (409), `validation_error` (422), `invalid_body` (422),
`forbidden` (403, defense in depth), `internal_error` (500).

## Security

- Owner scoping on every read/write; foreign ids → 404 (no existence oracle).
- No mass assignment (`owner_id`, `id`, timestamps, `deleted_at` rejected).
- Exact decimal parsing, MXN ≤ 2 dp, positive amounts; no floats.
- Audit events `goal.created|updated|archived|deleted`,
  `goal.contribution.added|deleted` (actor id, goal id, result; never notes).
- No new secrets; inherits the auth/rate-limit stack.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/goals/{unit,integration}`, wired from
`tests/features.rs`; frontend Vitest under `tests/features/goals/`.

### Unit

- given a goal of `$10,000` and contributions of `$2,500` + `$1,000`, when
  progress is computed, then saved `$3,500`, remaining `$6,500`, ratio 3500 bps.
- given saved ≥ target, when computed, then `achieved` is true (and can revert
  when a contribution is removed).
- given a target date 6 calendar months away and `$6,000` remaining, when pace is
  computed, then `required_monthly = $1,000.00` and `months_left = 6`.
- given an average monthly contribution below the required monthly, when pace is
  computed, then `on_track = false`; above → true.
- given `target_amount = 0` or negative, when created, then `Validation`.
- given a contribution with `amount = 0` or > 2 dp, then `Validation`.
- given a contribution to an archived goal, then `GoalArchived`.
- given a contribution dated more than one day in the future, then `Validation`.
- given a clock double, then `months_left`/`average_monthly` are deterministic.

### Integration (`#[sqlx::test]`)

- given owner A, when creating a goal and contributions, then rows persist with
  `owner_id = A` and the list exposes progress/pace (UC-37).
- given owner A's goal, when B gets/updates/deletes it or lists, then 404/absent
  (cross-owner isolation).
- given a soft-deleted contribution, when progress is recomputed, then the sum
  excludes it but the row remains (audit).
- given a soft-deleted goal, when fetching/listing (without `include_archived`),
  then it is absent; with the flag, archived goals appear but deleted never do.
- given contributions in several months, when listing, then order is date DESC.
- given no/invalid bearer token, then 401 problem+json.

### E2E (integration wave)

Playwright: create a goal, add a contribution, see the progress bar and pace
update; archive the goal and see it leave the default list.

## Frontend slice

Route: `apps/frontend/src/app/(app)/goals/page.tsx`. Feature module:
`apps/frontend/src/features/goals/{domain,api,ui}`. Reuse `PageHeader`,
`MoneyText`, `AmountInput`, `Progress`, `Dialog`/`Drawer`, `Field`, `Button`,
`EmptyState`, `Toast`; new organism `GoalCard`.

- `domain/`: types + Zod schemas (target > 0, contribution > 0, date rules),
  `progress.ts` (client-side formatting of ratio/pace only — backend authoritative),
  `format.ts`.
- `api/`: typed client for the eight endpoints; MSW mocks (list with progress,
  create, contribute, archived, 404, 401, 429).
- `ui/`: grid of `GoalCard`s (name, `MoneyText` saved/target, `Progress`,
  "Lograda" badge when achieved, pace line "Te faltan $X al mes" / "Vas bien",
  target date or "Sin fecha"); **Nueva meta** dialog/drawer; quick **Abonar**
  action per card; archive/delete with confirm; empty state "Aún no tienes metas".
  Spanish (es-MX) copy per the design doc.
- Nav: enable **Metas** under **Planear** (remove `disabled: true` in
  `nav-items.ts`).

## Tasks

- [ ] `0012_goals.sql`; `cargo sqlx prepare`
- [ ] Domain (goal/contribution/progress/pace, invariants, errors)
- [ ] Ports + `GoalService` use cases + audit
- [ ] Persistence adapters (owner-scoped, live-only, sums) + error mapping
- [ ] HTTP DTOs/handlers/router + problem codes
- [ ] Wire `AppState.goals` + router + `goals::build`
- [ ] Unit + integration tests green; `.sqlx/` committed
- [ ] Frontend feature + MSW + Vitest + enable Metas nav
- [ ] Playwright flow at the integration wave; roadmap status update

## Acceptance criteria

- Goal CRUD and contributions are owner-scoped on both reads and writes; foreign
  resources return 404 and never leak.
- Progress = Σ live contributions (not transactions); achievements are derived and
  reversible; pace math is deterministic with an injected clock.
- Money crosses boundaries only as `Money`; no `f64`/`f32`; MXN ≤ 2 dp.
- Archived goals accept no contributions and disappear from the default list;
  soft-deleted rows remain for audit while excluded from progress.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` green; frontend lint/`tsc`/Vitest green.
- `/goals` matches the design doc (cards, progress, pace, empty/lograda states),
  Spanish copy; nav item enabled.

## Deviations

- Progress and pace are assembled per goal with two aggregate queries (saved total
  and contribution count). This is N+1 for a list, acceptable while goals are few;
  a batched aggregate can replace it later without an API change.
- `ratio_bps` is an integer (basis points) on the wire; the frontend renders it as
  a percentage. No floats are used anywhere.
- Archiving is a status change; deletion is a soft delete. Goals accept
  contributions only while active.

## Open questions

1. **Archive vs delete in UI** — v1 exposes "Archivar" (status) and "Eliminar"
   (soft delete). Confirm wording with the user at UAT.
2. **Surplus-suggested contributions** — deferred; the companion chat (m3.5) is
   the v1 mechanism. A monthly "add your surplus?" prompt is a later candidate.
3. **Goal sharing across custodians** — out of scope; a goal is owner-level, not
   tied to a custodian.
