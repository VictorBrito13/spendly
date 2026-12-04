# Navigation Map & Pages — Proposal

Status: **proposed** (2026-12-04) — information architecture only.
Visual design (color, type, components) is intentionally **not** defined here; the
UI implementation is deferred until a design system exists
(`docs/develop/project/plans/01-auth.md`).

Sources: `docs/develop/project/roadmap.md` (modules/phases),
`docs/use-cases-and-research.md` (use cases), `docs/auth.md` (roles),
`docs/development-standard.md` (Feature-Based UI, Atomic Design, language rules).

Conventions:
- **Routes and code identifiers are English; all user-facing copy is Spanish**
  (Mexican Spanish, matching the workbook labels).
- Mobile-first PWA. Elements marked `V2` / `V3` follow the roadmap phases.
- Every app page is scoped to the authenticated user; `super_admin` sees the extra
  **Administración** area and keeps their own personal finance pages.

---

## 1. Roles & access

| Area | `user` | `super_admin` | Not signed in |
| --- | --- | --- | --- |
| Auth pages (`/login`, `/register`) | redirect to `/` | redirect to `/` | ✅ |
| Personal finance (Panel, Movimientos, Inversiones, Análisis, Importar, Ajustes) | ✅ own data | ✅ own data | ❌ |
| Administration (`/admin/**`: users, catalogs) | ❌ 403 | ✅ | ❌ |
| Future areas (Conexiones, Conciliación, Recurrentes, Exportar, Presupuestos, Metas, Comparativa, Captura) | ✅ own data | ✅ own data | ❌ |
| Offline fallback (`/offline`) | ✅ | ✅ | ✅ |

Rules:
- Unauthenticated request to an app route → `/login?next=<path>`.
- Authenticated visit to `/login` or `/register` → `/`.
- `user` visiting `/admin/**` → 403 page (never a silent redirect to dashboard).
- On boot the app tries `POST /api/v1/auth/refresh` (refresh cookie) to obtain an
  access token; while that resolves, show a splash/loading gate. If it fails →
  `/login`.

---

## 2. Navigation map

```mermaid
flowchart TD
    Entry([Entrada]) --> Signed{¿Sesión activa?}
    Signed -- No --> Login[Iniciar sesión]
    Signed -- No --> Register[Crear cuenta]
    Login --> Shell
    Register --> Shell
    Signed -- Sí --> Shell[App shell]

    Shell --> Panel[Panel /]
    Shell --> Mov[Movimientos]
    Shell --> Inv[Inversiones]
    Shell --> Analisis[Análisis]
    Shell --> More[Más]
    Shell --> Settings[Ajustes]

    Mov --> MovNew[Nuevo movimiento]
    Mov --> MovDetail[Detalle de movimiento]
    Inv --> InvNew[Nueva operación]
    Inv --> InvDetail[Detalle de operación]

    More --> Imports[Importar]
    More --> Integrations[Conexiones V2]
    More --> Reconciliation[Conciliación V2]
    More --> Recurring[Recurrentes V2]
    More --> Exports[Exportar V2]
    More --> Budgets[Presupuestos V3]
    More --> Goals[Metas V3]
    More --> Comparison[Comparativa V3]
    More --> Capture[Captura V3]
    More --> Admin[Administración]

    Admin --> AdminUsers[Usuarios]
    Admin --> AdminCatalogs[Catálogos]
```

Desktop shows the full sidebar; mobile shows a 5-item bottom bar (Panel,
Movimientos, Inversiones, Análisis, Más) plus a floating **+** action.

---

## 3. Route table

| Route | Página (ES) | Purpose | Access | Phase |
| --- | --- | --- | --- | --- |
| `/login` | Iniciar sesión | email + password | public | 1 |
| `/register` | Crear cuenta | create a `user` account | public | 1 |
| `/` | Panel | monthly overview + quick actions | user | 1 |
| `/transactions` | Movimientos | list, filter, search | user | 1 |
| `/transactions/new` | Nuevo movimiento | record income/expense/transfer | user | 1 |
| `/transactions/[id]` | Detalle de movimiento | view / edit / delete | user | 1 |
| `/investments` | Inversiones | portfolio + operations | user | 1 |
| `/investments/new` | Nueva operación | buy / sell / transfer | user | 1 |
| `/investments/[id]` | Detalle de operación | view / edit | user | 1 |
| `/insights` | Análisis | savings, KPIs, forecast | user | 1 |
| `/imports` | Importar | upload + import history | user | 1 |
| `/imports/[id]` | Revisar importación | preview, duplicates, confirm | user | 1 |
| `/settings` | Ajustes | profile, security, preferences | user | 1 |
| `/settings/security` | Seguridad | change password | user | 1 |
| `/admin` | Administración | admin landing | super_admin | 1 |
| `/admin/users` | Usuarios | list, role, activate/deactivate | super_admin | 1 |
| `/admin/catalogs` | Catálogos | tabs: categories/custodians/assets | super_admin | 1 |
| `/admin/catalogs/[kind]` | Catálogo | CRUD (`categories`, `custodians`, `assets`) | super_admin | 1 |
| `/integrations` | Conexiones | sync sources list | user | 2 |
| `/integrations/[source]` | Conexión | config + sync status | user | 2 |
| `/reconciliation` | Conciliación | calculated vs real balances | user | 2 |
| `/recurring` | Recurrentes | subscriptions + reminders | user | 2 |
| `/exports` | Exportar | CSV / encrypted backup | user | 2 |
| `/budgets` | Presupuestos | limits per category | user | 3 |
| `/goals` | Metas | savings goals + progress | user | 3 |
| `/comparison` | Comparativa | reference figures | user | 3 |
| `/capture` | Captura | screenshot → confirm | user | 3 |
| `/offline` | Sin conexión | PWA fallback screen | public | 1 |
| `/403`, `/404` | Acceso denegado / No encontrado | error pages | public | 1 |

Auth pages are part of Phase 1 but **visually deferred**; the IA above is fixed so
the backend contract stays stable.

---

## 4. Page descriptions

### 4.1 Public / auth

**`/login` — Iniciar sesión**
- Email + password; submit → `POST /api/v1/auth/login`.
- On success: store access token **in memory only**, keep the refresh cookie,
  redirect to `next` or `/`.
- Links: "Crear cuenta". Errors: generic "Credenciales inválidas" (no user
  enumeration), rate-limit message on 429, notice when a session expired.

**`/register` — Crear cuenta**
- Email + password (min 12) + repeat; submit → `POST /api/v1/auth/register`.
- On success: go to `/login` (or auto-login if we decide to). Errors:
  `email_taken`, validation.

**`/offline` — Sin conexión (PWA)**
- Shown when navigation fails offline; explains the app is offline and offers
  retry. The offline indicator is global (see §6).

### 4.2 Personal finance (Phase 1)

**`/` — Panel**
- Summary for the selected month: ingresos, gastos, ahorro, tasa de ahorro,
  saldo líquido; net worth snapshot; recent movements; portfolio brief.
- Quick action: floating **+** (Gasto / Ingreso / Inversión).
- Month selector in the header; empty state when the month has no data.

**`/transactions` — Movimientos**
- Filters: date range, category, source, text. List/table with amount, date,
  category, note, source, status.
- Row action → detail; add → `/transactions/new`.
- Transfers are visually distinct and never counted as spending.

**`/transactions/new` and `/transactions/[id]` — Movimiento**
- Fields: amount, date, type (Ingreso / Gasto / Transferencia), category,
  custodian, note, source. Validation on the client mirrors the server.
- Detail allows edit/delete with confirmation; delete is soft-confirmed.

**`/investments` — Inversiones**
- Portfolio by asset and by custodian: quantity, value (MXN/USD), share.
- PNL and return, liquidity vs volatile ratio.
- Operations list; add → `/investments/new`.

**`/investments/new` and `/investments/[id]` — Operación**
- Fields: date, asset, type (Compra / Venta / Transferencia), quantity,
  fiat amount, price USD, fee USD, custodian, note.

**`/insights` — Análisis**
- Tabs: **Ahorro** (monthly summary + 6/12-month), **Indicadores** (KPIs from the
  workbook), **Pronóstico** (Plan / Histórico / Conservador with editable
  parameters).
- Each indicator shows its formula/definition on hover or a help drawer, so the
  numbers are explainable.

**`/imports` — Importar**
- Upload CSV / Google Sheets export; template guidance.
- History of imports with status and counts.

**`/imports/[id]` — Revisar importación**
- Preview parsed rows, flag duplicates, choose categories in bulk, confirm.
- On confirm, show totals and any rejected rows.

**`/settings` — Ajustes**
- Profile (email), Security → `/settings/security`, Preferences (base currency
  MXN, month start), Sign out.

**`/settings/security` — Seguridad**
- Change password (`POST /api/v1/auth/password`); on success all sessions are
  revoked → return to `/login`.

### 4.3 Administration (Phase 1, `super_admin`)

**`/admin` — Administración**
- Landing with shortcuts to Usuarios and Catálogos plus counts (users, catalogs).

**`/admin/users` — Usuarios**
- List users: email, role, active, created. Actions: change role
  (`user`/`super_admin`), activate/deactivate. The last active super_admin cannot
  be demoted or deactivated (server-enforced; show the reason on 409).

**`/admin/catalogs` and `/admin/catalogs/[kind]` — Catálogos**
- Tabs: **Categorías**, **Custodios**, **Activos**.
- CRUD of the global catalogs that feed the rest of the app; users see them
  read-only. Deleting a catalog entry that is in use is blocked or requires
  confirmation with impact count (server decides).

### 4.4 Future pages (V2 / V3)

- **`/integrations` + `/integrations/[source]` (V2):** connect Mercado Pago,
  Bitso and wallets; show last sync, status and sync-now. Secrets are entered once
  and never shown again.
- **`/reconciliation` (V2):** compare calculated vs real balances per custodian and
  create explicit adjustments.
- **`/recurring` (V2):** recurring expenses/subscriptions with reminders.
- **`/exports` (V2):** export CSV / encrypted backup.
- **`/budgets` (V3):** per-category limits and progress.
- **`/goals` (V3):** savings goals with amount/date and progress.
- **`/comparison` (V3):** figures vs age group / Mexican average with source and
  confidence.
- **`/capture` (V3):** upload a screenshot, extract amount/date/merchant, confirm
  before saving.

---

## 5. App shell & navigation patterns

**Desktop (≥ lg)**
- Left sidebar with grouped sections:
  - *Finanzas*: Panel, Movimientos, Inversiones, Análisis.
  - *Datos*: Importar, Conexiones (V2), Conciliación (V2), Recurrentes (V2),
    Exportar (V2).
  - *Administración* (super_admin only): Usuarios, Catálogos.
  - *Ajustes*.
- Top bar: app name, month selector (where relevant), user menu (perfil, seguridad,
  salir).
- Breadcrumbs on detail pages (`Movimientos / Detalle`).
- Floating **+** for the primary create action.

**Mobile (< lg)**
- Bottom tab bar: **Panel**, **Movimientos**, **Inversiones**, **Análisis**, **Más**.
- **Más** opens a sheet with Importar, Conexiones, Conciliación, Recurrentes,
  Exportar, Ajustes, Administración (if super_admin).
- Floating **+** above the tab bar opens a small sheet: Gasto, Ingreso, Inversión.
- Content is single-column; tables become cards.

**Global elements**
- Offline banner (PWA) when `navigator.onLine === false`.
- Toast region for success/error feedback (commit/save/delete).
- Session-expired prompt: "Tu sesión expiró, inicia sesión de nuevo."

---

## 6. Global states

| State | Behaviour |
| --- | --- |
| Booting | Splash/loading gate while `/auth/refresh` resolves; then app or `/login`. |
| Session expired | Silent refresh attempt → on failure, `/login?next=…` with notice. |
| Offline | Persistent banner + `/offline` fallback; queued actions deferred to V2. |
| 403 | Dedicated page: "No tienes permiso para ver esta sección." (no auto-redirect). |
| 404 | "No encontramos esta página" + link to Panel. |
| 429 | Inline message from the rate limiter; retry affordance with countdown (client-side). |
| Empty | Every list has a purposeful empty state with the primary action. |
| Loading | Skeletons for cards/lists; never a blank screen. |

---

## 7. Suggested Next.js structure (App Router)

Route groups keep the auth shell and app shell separate; code identifiers in
English, copy in Spanish.

```text
apps/frontend/src/app/
  (auth)/
    login/page.tsx
    register/page.tsx
  (app)/
    layout.tsx            # shell: sidebar/bottom nav, offline banner, user menu
    page.tsx              # Panel  (/)
    transactions/
      page.tsx
      new/page.tsx
      [id]/page.tsx
    investments/
      page.tsx
      new/page.tsx
      [id]/page.tsx
    insights/page.tsx
    imports/
      page.tsx
      [id]/page.tsx
    settings/
      page.tsx
      security/page.tsx
    admin/
      layout.tsx          # super_admin guard
      page.tsx
      users/page.tsx
      catalogs/
        page.tsx
        [kind]/page.tsx
    offline/page.tsx
    forbidden/page.tsx    # 403
    not-found.tsx         # 404
```

Feature modules under `apps/frontend/src/features/<feature>/`
(`domain/`, `api/`, `ui/`) compose **Atomic Design** components from
`src/components/{atoms,molecules,organisms,templates}`. Those wrap the
**shadcn/ui** primitives in `src/components/ui` (Radix + Tailwind v4) — per
`docs/development-standard.md` §2.

---

## 8. Open questions

1. After register: auto-login or redirect to `/login`? (Default: redirect to
   `/login`.)
2. Month selector scope: global in the shell or per page? (Default: global in the
   shell for finance pages.)
3. `/insights` as tabs vs nested routes (`/insights/savings`, `/insights/forecast`)?
   (Default: tabs, one route, shareable query param.)
4. Admin catalogs: single page with tabs or separate routes? (Default: tabs.)
5. Do we expose a public landing/marketing page before `/login`? (Default: no —
   app is private.)
