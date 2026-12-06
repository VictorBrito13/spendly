# Target deployment architecture (whiteboard)

Source: [`evironment-architecture.jpeg`](./evironment-architecture.jpeg) (course
whiteboard sketch). This file records **what the drawing shows** and the
**decisions taken on 2026-12-05**. The sketch's `/pro-N` path prefixes are the
implemented routing, served from **one hostname**.

## What the drawing shows

- **One EC2 instance** hosts everything.
- A **proxy** (edge reverse proxy, i.e. nginx) sits in front of the EC2's apps.
- **DNS** points at the proxy / EC2 public entry point.
- The proxy routes to **three projects** by URL path, each split into a
  frontend route and an API route:
  - `/pro-1` → project 1 frontend, `/pro-1-api` → project 1 API
  - `/pro-2` → project 2 frontend, `/pro-2-api` → project 2 API
  - `/pro-3` → project 3 frontend, `/pro-3-api` → project 3 API
- The three **API routes converge on a database** on the right, labelled
  **"Postgre"** (implemented as MySQL).
- Below, **GitHub** holds one repository per project (`pro-1`, `pro-2`, `pro-3`),
  and each repository contains the same deployment artifacts: a **Dockerfile**
  (plus related Dockerfiles), and a **compose** file.

```text
                         ┌──────────────────────────────────────────┐
                         │                 EC2                       │
                         │                                           │
   Internet ──► DNS ──►  │  proxy (nginx :80/:443)                   │
                         │    ├── /pro-1      ──► pro-1 frontend      │
                         │    ├── /pro-1-api  ──► pro-1 API ──┐       │
                         │    ├── /pro-2      ──► pro-2 frontend      │
                         │    ├── /pro-2-api  ──► pro-2 API ──┤       │
                         │    ├── /pro-3      ──► pro-3 frontend      │
                         │    └── /pro-3-api  ──► pro-3 API ──┤       │
                         │                                    ▼       │
                         │                          ┌──────────────┐  │
                         │                          │  MySQL       │  │
                         │                          │  spendly     │  │
                         │                          │  pro2 / pro3 │  │
                         │                          └──────────────┘  │
                         └──────────────────────────────────────────┘

   GitHub
   ┌──────────┐   ┌──────────┐   ┌──────────┐
   │  pro-1   │   │  pro-2   │   │  pro-3   │
   │ Dockerfile(s) + compose (each)          │
   └──────────┘   └──────────┘   └──────────┘
```

```mermaid
flowchart LR
  user([Internet]) --> dns[DNS]
  dns --> proxy["proxy / nginx"]
  subgraph ec2[Single EC2 instance]
    proxy --> p1["/pro-1"]
    proxy --> p1a["/pro-1-api"]
    proxy --> p2["/pro-2"]
    proxy --> p2a["/pro-2-api"]
    proxy --> p3["/pro-3"]
    proxy --> p3a["/pro-3-api"]
    p1a --> db[("MySQL: spendly, pro2, pro3")]
    p2a --> db
    p3a --> db
  end
  subgraph github[GitHub]
    r1["pro-1: Dockerfile(s) + compose"]
    r2["pro-2: Dockerfile(s) + compose"]
    r3["pro-3: Dockerfile(s) + compose"]
  end
```

## Implemented routing (decided)

**One hostname**, `spendly.duckdns.org`, routes all three projects by prefix:

```text
https://spendly.duckdns.org
  /                        302 -> /pro-1
  /pro-1                   Spendly frontend  (Next basePath=/pro-1)
  /pro-1/_next/...         Spendly static assets
  /pro-1/manifest.webmanifest, /pro-1/sw.js, /pro-1/icons/...
  /pro-1-api/<rest>        -> Spendly backend /api/<rest>
  /healthz                 -> Spendly backend /health

  /pro-2, /pro-2-api       project 2 (added in projects.locations)
  /pro-3, /pro-3-api       project 3
```

Consequences:

- The Spendly frontend is built with `NEXT_PUBLIC_BASE_PATH=/pro-1` and
  `NEXT_PUBLIC_API_BASE=/pro-1-api/v1`; `next/link` and assets are prefixed
  automatically, and PWA paths (`sw.js`, manifest, icons, offline page) live
  under `/pro-1/`.
- nginx maps `/pro-1-api/` to the backend's `/api/` and rewrites the auth
  cookie `Path` (`/api/v1` → `/pro-1-api/v1`) so refresh/CSRF cookies work under
  the prefix.
- Only **one certificate** is needed (`--cert-name spendly`,
  `spendly.duckdns.org`).

## Interpretation

- **Single host, shared edge:** the three course projects share one EC2 and one
  reverse proxy, which keeps only 80/443 public (plus Jenkins 8080 and MySQL
  3306 per the rubric).
- **Path-prefix routing (implemented):** `/pro-N` is the app, `/pro-N-api` its
  API, all on the same hostname.
- **Per-project containerization:** every project ships its own Dockerfile(s)
  and Compose definition; nginx fronts independent stacks.
- **Shared database tier:** one MySQL server receives all three APIs. Each
  project has its own schema (`spendly`, `pro2`, `pro3`). The `test` branch has
  no database or deployment; it only runs automated tests.

## Locked decisions (2026-12-05)

1. **Engine: MySQL 8.4**, not Postgres. Spendly already runs MySQL (SQLx
   `mysql`, migrations).
2. **One hostname + path prefixes.** `/pro-1` and `/pro-1-api` (Spendly),
   `/pro-2`/`/pro-2-api`, `/pro-3`/`/pro-3-api` on the shared edge. No extra
   subdomains.
3. **One MySQL server on 3306, one schema per project.** `spendly`, `pro2`,
   `pro3` live on the same instance (`deploy/mysql`). The other apps connect
   over the shared `spendly_db_net`.
4. **App containers are never published.** Only `22`, `80`, `443`, `8080`
   (Jenkins) and `3306` (MySQL) are reachable, per the rubric.
5. **Each project ships its own Dockerfile(s) and Compose file**; Jenkins builds
   images on the EC2 and tags them with the git SHA (no registry).
6. **Only `prod` deploys.** The `test` branch/pipeline runs CI only.

Implementation lives in `deploy/` and is documented step by step in
`docs/provision.md`.
