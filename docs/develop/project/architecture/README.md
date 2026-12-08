# Deployment architecture (shared EC2 + whiteboard)

Source: [`evironment-architecture.jpeg`](./evironment-architecture.jpeg) (course
whiteboard) and the actual `ec2-54-159-99-78` environment inspected on
2026-12-05.

## The EC2 as it is

- **One EC2** (Elastic IP, `ec2-54-159-99-78.compute-1.amazonaws.com`).
- **One domain:** `victorbrito.duckdns.org` (certificate already issued).
- **Shared edge:** nginx + certbot in `~/environments` (not a per-app edge).
  It routes by **path prefix on that single host** and reaches apps through
  `host.docker.internal`.
- **Jenkins is a host systemd service** on `:8080` (not a container), with
  credential `GIT_TOKEN` and the existing `pmng` job pattern.
- **MySQL** is run per app (the practice containers use `mysql:8.0`); other
  projects keep their own databases (cafe-nube uses `mysql:8.4`).
- Reachable ports: **22, 80, 443, 8080 (Jenkins), 3306 (MySQL)**.
- Hardware: ~1.9 GiB RAM, no swap (add 2 GiB swap before heavy builds).

## The three projects (whiteboard prefixes)

| Prefix | Project | Repository | Host ports |
| --- | --- | --- | --- |
| `/pro-1`, `/pro-1-api` | **Spendly** (this repo) | `github.com/VictorBrito13/spendly` | 3001 / 8081 |
| `/pro-2`, `/pro-2-api` | **MiMandado** | `github.com/GaelCast9/MiMandado` | 3002 / 8082 (suggested) |
| `/pro-3`, `/pro-3-api` | **cafe-nube** | `github.com/LaloAleman18/cafe-nube.git` | 3003 (serves `/api` too) |

```text
https://victorbrito.duckdns.org
  /pmng, /pmng-api              existing practice
  /pro-1                        Spendly frontend  (Next basePath=/pro-1)
  /pro-1/_next/...              Spendly assets / PWA
  /pro-1-api/<rest>             Spendly API  -> backend /api/<rest>
  /pro-1-health                 Spendly backend /health
  /pro-2, /pro-2-api            MiMandado       (template)
  /pro-3, /pro-3-api            cafe-nube       (template)
```

## Spendly specifics

- Publishes `3001:3000` (frontend) and `8081:8080` (backend) on the host so the
  existing nginx can proxy via `host.docker.internal`; the security group keeps
  those ports unreachable externally.
- Built with `NEXT_PUBLIC_BASE_PATH=/pro-1` and
  `NEXT_PUBLIC_API_BASE=/pro-1-api/v1`; PWA paths (`sw.js`, manifest, icons,
  offline page) live under `/pro-1/`.
- nginx rewrites the auth cookie path (`/api/v1` → `/pro-1-api/v1`) so refresh
  and CSRF cookies work under the prefix.
- Spendly runs its own `mysql:8.0` (`spendly-mysql`, schema `spendly`) on the
  external `spendly-net`; the database is created once and is not stopped by
  deploys.
- The import header mapper uses **OpenRouter** (OpenAI-compatible) through
  `IMPORT_MAPPER_*`.
- Jenkins adds two jobs: `spendly-test` (`*/test`, CI only) and `spendly-prod`
  (`*/prod`, CI + `docker compose build/up`). Secrets come from the Jenkins
  Secret-file credential `spendly-prod-env` (fileName `.env`).

## Locked decisions

1. **Reuse the existing edge, certificate and Jenkins.** Do not start a second
   nginx/certbot or a containerized Jenkins.
2. **One hostname + path prefixes** per the whiteboard: pro-1 = Spendly,
   pro-2 = MiMandado, pro-3 = cafe-nube.
3. **MySQL 8.0** for Spendly, schema `spendly`, created on `spendly-net`; other
   projects keep their own DB engines (cafe-nube now runs its own `mysql:8.4`).
4. **Two pipelines for Spendly:** `test` = CI only; `prod` = CI + deploy.
5. **No app port exposure to the internet** (security group); host ports exist
   only for the edge's `host.docker.internal` hop.
6. **Secrets never committed:** the real `deploy/env/prod.env` and
   `deploy/env/mysql.env` are gitignored; the tracked files are `.example`.

Implementation: `deploy/` and `docs/provision.md`.
