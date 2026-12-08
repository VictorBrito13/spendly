# Provisioning & Deployment — Spendly on the shared EC2

Status: **v5** (2026-12-05) — adapted to the existing EC2 environment.
Scope: deploy Spendly next to the existing course projects on
`ec2-54-159-99-78.compute-1.amazonaws.com` (Elastic IP) without creating a
second edge or Jenkins instance.

Related: `docs/development-standard.md`, `docs/evaluation_criteria.md`,
`docs/develop/project/architecture/README.md`, `deploy/`.

---

## 1. What already exists on the EC2

| Piece | Current state |
| --- | --- |
| Host | Ubuntu, user `ubuntu`, ~1.9 GiB RAM, **no swap** |
| Edge | `~/environments/docker-compose.yml`: `nginx` + `certbot` containers |
| Domain / TLS | **`victorbrito.duckdns.org`**, cert in `~/environments/certbot/conf` (renewed every 12 h) |
| Edge routing | one host + path prefixes, apps reached via `host.docker.internal` (e.g. `/pmng`, `/pmng-api`) |
| Jenkins | **host systemd service** (not a container), v2.580.1, port 8080 |
| Jenkins credentials | `GIT_TOKEN`; Secret-file `pmng-env` (fileName `.env`) |
| Jenkins job pattern | Pipeline from SCM, branch `*/test`, script `Jenkinsfile` |
| Docker | Compose v5.5.1; jenkins user is in the `docker` group |
| Other projects | `pmng` (running practice), `cafe-nube` (MySQL 8.4) and `MiMandado` in `integradora/` |

Spendly must **reuse** the existing edge, certificate and Jenkins. Only its
prefixes, DB, app stack and two pipeline jobs are added.

### The three projects (whiteboard prefixes)

| Prefix | Project | Repository | Host ports |
| --- | --- | --- | --- |
| `/pro-1`, `/pro-1-api` | **Spendly** (this repo) | `https://github.com/VictorBrito13/spendly` | 3001 / 8081 |
| `/pro-2`, `/pro-2-api` | **MiMandado** | `https://github.com/GaelCast9/MiMandado` | 3002 / 8082 (suggested) |
| `/pro-3`, `/pro-3-api` | **cafe-nube** | `https://github.com/LaloAleman18/cafe-nube.git` | 3003 (serves `/api` too) |

Only `/pro-1` is wired by this repo today; `deploy/edge/apps.locations.conf`
has pro-2/pro-3 as templates.

---

## 2. Spendly decisions on this host

| Area | Decision |
| --- | --- |
| URL | `https://victorbrito.duckdns.org/pro-1` (frontend), `/pro-1-api/...` (API) |
| Next.js | `NEXT_PUBLIC_BASE_PATH=/pro-1`, `NEXT_PUBLIC_API_BASE=/pro-1-api/v1` |
| Routing | added as locations in `~/environments/nginx/default.conf` |
| App ports | `3001:3000` (frontend), `8081:8080` (backend), published on the host for `host.docker.internal` |
| Database | MySQL **8.0** (matches the host practice), container `spendly-mysql`, schema `spendly`, port 3306 |
| Docker network | external `spendly-net` (created once) |
| Jenkins jobs | `spendly-test` (`*/test`, **CI only**) and `spendly-prod` (`*/prod`, CI + deploy) |
| Deploy secrets | Jenkins **Secret file** credential `spendly-prod-env` (fileName `.env`) |
| Images | `spendly-backend:prod` / `spendly-frontend:prod`, built by Compose |
| Ports reachable | only 22, 80, 443, 8080 (Jenkins), 3306 (MySQL) in the security group |

There is **one deployment** (prod). The `test` branch only runs tests.

---

## 3. Architecture on this EC2

```text
                     Internet (Elastic IP)
        :22 :80 :443 :8080 :3306  │
                                   ▼
        ┌───────────────────────────────────────────────────────┐
        │ EC2  ec2-54-159-99-78 (victorbrito.duckdns.org)       │
        │                                                       │
        │ ~/environments: nginx + certbot (existing)            │
        │   /pmng        → host.docker.internal:5173 (pmng)     │
        │   /pmng-api    → host.docker.internal:8089            │
        │   /pro-1     → host.docker.internal:3001 (Spendly)  │
        │   /pro-1-api → host.docker.internal:8081/api/       │
        │   /pro-1-health → host.docker.internal:8081/health  │
        │                                                       │
        │ Jenkins (systemd, :8080)                              │
        │   spendly-test (CI) / spendly-prod (deploy)           │
        │                                                       │
        │ spendly-net (external)                                │
        │   spendly-mysql :3306  schema spendly                 │
        │   spendly-api   (8081→8080)                           │
        │   spendly-web   (3001→3000)                           │
        └───────────────────────────────────────────────────────┘
```

Other apps keep their own stacks/databases (cafe-nube uses MySQL 8.4 in its own
container). Spendly does not touch them.

---

## 4. Repository deployment files

```text
deploy/
  docker-compose.prod.yml       # Spendly app: backend + frontend, published ports
  mysql/docker-compose.yml      # MySQL 8.0 (created once)
  mysql/init/01-schemas.sql     # CREATE DATABASE spendly
  env/mysql.env.example         # -> /home/ubuntu/spendly/mysql.env (0600)
  env/prod.env.example          # -> Jenkins Secret file `spendly-prod-env`
  edge/apps.locations.conf   # paste into ~/environments/nginx/default.conf
  edge/README.md
Jenkinsfile                     # CI (test) + compose deploy (prod)
```

---

## 5. Prepare the host (once)

### 5.1 Swap (recommended: the instance has none)

```bash
sudo fallocate -l 2G /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile && sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

### 5.2 Docker network

```bash
docker network create spendly-net
```

### 5.3 Database

```bash
mkdir -p /home/ubuntu/spendly
cp deploy/env/mysql.env.example /home/ubuntu/spendly/mysql.env
chmod 600 /home/ubuntu/spendly/mysql.env
# edit MYSQL_ROOT_PASSWORD / MYSQL_PASSWORD

docker compose -p spendly-db \
  --env-file /home/ubuntu/spendly/mysql.env \
  -f deploy/mysql/docker-compose.yml up -d
docker compose -p spendly-db --env-file /home/ubuntu/spendly/mysql.env ps
```

The init SQL creates the `spendly` schema on a fresh volume. Existing practice
MySQL containers (`pmng-persistance`, `mysql`) are stopped; make sure nothing
else is bound to 3306.

---

## 6. nginx edge (existing stack)

The certificate for `victorbrito.duckdns.org` already exists; nothing to issue.

1. Paste the three locations from `deploy/edge/apps.locations.conf` **inside
   the HTTPS `server` block** of `~/environments/nginx/default.conf` (keep the
   existing `/pmng` blocks).
2. Validate and reload:

```bash
docker exec nginx nginx -t
docker exec nginx nginx -s reload
```

Resulting routes:

| URL | Target |
| --- | --- |
| `/pro-1`, `/pro-1/...` | `host.docker.internal:3001` (prefix preserved for Next basePath) |
| `/pro-1-api/<rest>` | `host.docker.internal:8081/api/<rest>` |
| `/pro-1-health` | `host.docker.internal:8081/health` |

The API location also rewrites `Set-Cookie` `Path=/api/v1` → `/pro-1-api/v1`
so refresh/CSRF cookies work under the prefix.

---

## 7. Jenkins (existing host service)

### 7.1 Credentials

*Manage Jenkins → Credentials → System → Global*:

| ID | Type | Contents |
| --- | --- | --- |
| `GIT_TOKEN` | Username/Password | already exists for GitHub |
| `spendly-prod-env` | **Secret file** (fileName `.env`) | contents of `deploy/env/prod.env.example` with real values |

`spendly-prod-env` is passed to Compose with `--env-file`. Nothing secret is
committed. The repository keeps only `deploy/env/prod.env.example`; the real
`deploy/env/prod.env` is gitignored (see `deploy/env/prod.env`).

The import header mapper is configured for **OpenRouter** (OpenAI-compatible):

```text
IMPORT_MAPPER_PROVIDER=openai_compatible
IMPORT_MAPPER_BASE_URL=https://openrouter.ai/api/v1
IMPORT_MAPPER_MODEL=anthropic/claude-haiku-5.5
IMPORT_MAPPER_TIMEOUT_SECS=60
```

Set `IMPORT_MAPPER_PROVIDER=deterministic` to disable the AI mapper.

### 7.2 Create the two jobs

Repeat the existing `pmng` job pattern:

**`spendly-test` — tests only**

1. *New Item → Pipeline*, name `spendly-test`.
2. *Build Triggers* → **GitHub hook trigger for GITScm polling**.
3. *Pipeline → Pipeline script from SCM*: Git URL of the Spendly repo,
   credentials `GIT_TOKEN`, Branch Specifier `*/test`, Script Path `Jenkinsfile`.
4. Save.

**`spendly-prod` — CI + deploy**

Same, with Branch Specifier `*/prod`.

### 7.3 GitHub webhook

Repo → *Settings → Webhooks → Add webhook*:
`http://<elastic-ip>:8080/github-webhook/`, content type `application/json`,
push events. Both jobs receive it; the branch specifier filters.

### 7.4 Pipeline behavior

| Stage | `spendly-test` (`test`) | `spendly-prod` (`prod`) |
| --- | --- | --- |
| Backend CI (fmt/clippy/tests, throwaway MySQL) | yes | yes |
| Supply chain (`cargo deny`) | yes | yes |
| Frontend CI (lint/tsc/tests/next build) | yes | yes |
| `docker compose down` + `build --no-cache` | no | yes |
| `up -d --force-recreate` + health check | no | yes |

CI runs inside `rust:1.99-bookworm` and `node:24-bookworm-slim` containers
because the host has no Rust/Node toolchains. The prod env is read from the
`spendly-prod-env` Secret file.

---

## 8. First deployment (when ready)

1. Docker network + DB (§5).
2. Add the nginx locations (§6).
3. Create the credential and both jobs (§7).
4. Push to `test` → `spendly-test` runs CI only.
5. Push to `prod` → `spendly-prod` builds and deploys.
6. Smoke tests:

```bash
curl -fsS https://victorbrito.duckdns.org/pro-1-health
curl -fsS https://victorbrito.duckdns.org/pro-1/manifest.webmanifest
curl -fsS https://victorbrito.duckdns.org/pro-1-api/v1/health 2>/dev/null || true
```

Then open `https://victorbrito.duckdns.org/pro-1` and log in.

---

## 9. Operations

```bash
# Status / logs
docker compose -p spendly -f deploy/docker-compose.prod.yml ps
docker compose -p spendly -f deploy/docker-compose.prod.yml logs -f backend

# Redeploy the last commit from the Jenkins UI: "Build with Parameters"
# (DEPLOY_ENV_OVERRIDE=prod) or push to `prod`.

# Reload the edge after config edits
docker exec nginx nginx -t && docker exec nginx nginx -s reload

# Roll back = deploy an earlier commit (git checkout <sha> in Jenkins or revert
# the `prod` branch and rebuild). Images are rebuilt by Compose.
```

The app ports (3001/8081) are published on the host for the edge to reach them,
but the security group keeps them unreachable from the internet.

---

## 10. Coexistence with the other projects

- `pmng` keeps `/pmng` and `/pmng-api` (ports 5173/8089).
- `cafe-nube` / `MiMandado` (in `integradora/`) keep their own Compose stacks and
  databases; add their prefixes to the same nginx server block when they are
  deployed (cafe-nube now uses MySQL 8.4 in its own container, so it stays on
  its own DB).
- Only 22/80/443/8080/3306 are open in the security group.
- RAM is ~1.9 GiB with no swap: add the swap file and stop unused practice
  containers before running Jenkins builds + MySQL + the apps.

---

## 11. Open items

1. Branch names for the Spendly repo (`test`, `prod`) and the GitHub webhook.
2. Upload the real `deploy/env/prod.env` as the `spendly-prod-env` Secret file
   (it contains the DB URL, JWT, bootstrap admin, CMC and OpenRouter keys).
3. Ports/paths for `/pro-2` (MiMandado) and `/pro-3` (cafe-nube); their
   locations are templates in `deploy/edge/apps.locations.conf`.
4. The DB passwords in `deploy/env/mysql.env` (local, gitignored) must match the
   password inside `DATABASE_URL` in `deploy/env/prod.env`.
