# Provisioning & Deployment — Spendly on AWS EC2

Status: **v4** (2026-12-05)
Scope: infrastructure and deployment for Spendly, one of three course projects
that share one EC2 and one nginx edge.
Related: `docs/development-standard.md`, `docs/evaluation_criteria.md`,
`docs/develop/project/architecture/README.md`, `deploy/`.

---

## 1. Decisions (locked)

| Area | Decision |
| --- | --- |
| Cloud | AWS EC2, region **us-east-1** |
| Instance | **t3.medium**, Ubuntu **24.04 LTS** |
| Public IP | Elastic IP |
| DNS | **One** DuckDNS name, `spendly.duckdns.org`, pointing at the Elastic IP |
| TLS | Let's Encrypt via **certbot** (webroot), one certificate |
| Edge | **nginx** in its own Compose stack (`/opt/edge`) |
| Routing | **Path prefixes on one host**: `/pro-1` + `/pro-1-api` (Spendly), `/pro-2` + `/pro-2-api`, `/pro-3` + `/pro-3-api` |
| Spendly app | Next.js `basePath=/pro-1`; API base `/pro-1-api/v1` |
| App runtime | Docker Compose; **no app ports published** |
| Database | **One MySQL 8.4 server** on `3306`, **one schema per project**: `spendly`, `pro2`, `pro3` |
| Reachable ports | Only **22, 80, 443, 8080 (Jenkins), 3306 (MySQL)** |
| CI/CD | Jenkins container on 8080, GitHub webhooks, **two pipelines** |
| Pipelines | `test` branch → **CI only** (no deploy); `prod` branch → CI + build + deploy |
| Images | Built on the EC2, tagged with the git SHA, kept locally (no registry) |

There is **one deployment** (production). The `test` branch only runs the test
suite; it has no hostname, environment or database of its own.

---

## 2. Target architecture

```text
                                  Internet
       :22 :80 :443 :8080 :3306       │
                                      ▼
                        ┌──────────────────────────────────────────────┐
                        │                 EC2 (Elastic IP)             │
                        │                                              │
                        │  nginx edge :80/:443                         │
                        │    ├── /           302 → /pro-1              │
                        │    ├── /pro-1      → spendly-prod-frontend   │
                        │    ├── /pro-1-api/ → spendly-prod-backend    │
                        │    │                (mapped to /api/)        │
                        │    ├── /pro-2, /pro-2-api → project 2        │
                        │    ├── /pro-3, /pro-3-api → project 3        │
                        │    └── /healthz    → backend /health         │
                        │                                              │
                        │  MySQL 8.4 :3306 (single server)             │
                        │    schemas: spendly, pro2, pro3              │
                        │                                              │
                        │  Jenkins :8080 (docker.sock mounted)         │
                        │    ├── spendly-test (CI only)                │
                        │    └── spendly-prod (CI + deploy)            │
                        └──────────────────────────────────────────────┘
```

Only the ports above are reachable; frontend/backend containers are never
published. nginx reaches them over Docker networks.

---

## 3. One-time AWS provisioning

### 3.1 Instance

1. Launch **Ubuntu 24.04 LTS**, `t3.medium`, 30 GB gp3.
2. Allocate and associate an **Elastic IP**.
3. Create/attach an SSH key pair.

### 3.2 Security group

| Port | Service | Source |
| --- | --- | --- |
| 22 | SSH | `0.0.0.0/0` |
| 80 | HTTP / ACME | `0.0.0.0/0` |
| 443 | HTTPS | `0.0.0.0/0` |
| 8080 | Jenkins | `0.0.0.0/0` |
| 3306 | MySQL | `0.0.0.0/0` |

Everything else closed. Outbound: all (images, crates, pnpm, providers).

### 3.3 Host packages

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y ca-certificates curl git certbot fail2ban ufw
curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker "$USER"

sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile
sudo mkswap /swapfile && sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

SSH key-only, `fail2ban` enabled.

---

## 4. Repository deployment artifacts

```text
deploy/
  mysql/
    docker-compose.yml          # one MySQL server (port 3306)
    init/01-schemas.sql         # spendly, pro2, pro3
    init/02-projects.sql.example
  docker-compose.prod.yml       # Spendly production stack (no published ports)
  env/
    mysql.env.example           # -> /opt/spendly/env/mysql.env
    prod.env.example            # -> /opt/spendly/env/prod.env
  edge/
    docker-compose.yml          # nginx on 80/443
    nginx.conf
    conf.d/00-acme.conf         # HTTP-01 challenge (single host)
    conf.d/spendly.conf         # /pro-1, /pro-1-api, /healthz
    conf.d/projects.locations   # /pro-2, /pro-3 (included inside the server)
    conf.d/proxy-common.inc
  jenkins/
    Dockerfile                  # Jenkins + docker CLI + compose v2
    docker-compose.yml
Jenkinsfile                     # CI + prod build + deploy + rollback
```

---

## 5. Database (one server, one schema per project)

### 5.1 Start MySQL

> Stop any local development MySQL first: both use host port `3306`.

```bash
sudo mkdir -p /opt/spendly/env
sudo cp deploy/env/mysql.env.example /opt/spendly/env/mysql.env
sudo chmod 600 /opt/spendly/env/mysql.env
# edit the three passwords

cp -r deploy/mysql /opt/spendly/mysql       # once (or run from the repo)
cd /opt/spendly/mysql
docker compose --env-file /opt/spendly/env/mysql.env up -d
docker compose --env-file /opt/spendly/env/mysql.env ps
```

`init/01-schemas.sql` runs **only on a fresh data volume** and creates
`spendly`, `pro2` and `pro3`. On an existing volume:

```bash
docker exec -i spendly-mysql mysql -uroot -p < deploy/mysql/init/01-schemas.sql
```

### 5.2 Credentials

`MYSQL_USER` (default `spendly`) is created by the image with rights on
`MYSQL_DATABASE` (`spendly`). Projects 2/3 add their own users with
`02-projects.sql.example`. Passwords live only in `/opt/spendly/env/*.env`.

The backend runs `db::run_migrations` on startup.

---

## 6. nginx edge & TLS (step by step)

DNS first: create **one** DuckDNS name, `spendly.duckdns.org`, pointing at the
Elastic IP.

### 6.1 Bootstrap the ACME endpoint (before certificates exist)

```bash
sudo mkdir -p /opt/edge/conf.d /opt/edge/certbot/www
sudo cp deploy/edge/nginx.conf              /opt/edge/nginx.conf
sudo cp deploy/edge/docker-compose.yml      /opt/edge/docker-compose.yml
sudo cp deploy/edge/conf.d/00-acme.conf     /opt/edge/conf.d/
sudo cp deploy/edge/conf.d/proxy-common.inc /opt/edge/conf.d/
# do NOT copy spendly.conf yet
cd /opt/edge
# created by the prod deploy; create now if the app has not been deployed yet:
sudo docker network create spendly_prod_frontend_net 2>/dev/null || true
sudo docker network create spendly_prod_backend_net  2>/dev/null || true
sudo docker network create edge                      2>/dev/null || true
docker compose up -d
```

### 6.2 Issue the certificate

```bash
sudo certbot certonly --webroot -w /opt/edge/certbot/www \
  --cert-name spendly -d spendly.duckdns.org \
  --email 20233tn233@utez.edu.mx --agree-tos --non-interactive
```

### 6.3 Enable the full config

```bash
sudo cp deploy/edge/conf.d/spendly.conf        /opt/edge/conf.d/
sudo cp deploy/edge/conf.d/projects.locations  /opt/edge/conf.d/
cd /opt/edge && docker compose exec nginx nginx -t && docker compose exec nginx nginx -s reload
```

Routing:

| URL | Target |
| --- | --- |
| `/` | 302 → `/pro-1` |
| `/pro-1`, `/pro-1/...` | `spendly-prod-frontend:3000` (Next basePath) |
| `/pro-1-api/<rest>` | `spendly-prod-backend:8080/api/<rest>` |
| `/healthz` | `spendly-prod-backend:8080/health` |
| `/pro-2`, `/pro-2-api` | project 2 (uncomment in `projects.locations`) |
| `/pro-3`, `/pro-3-api` | project 3 |

The API location rewrites the auth cookie path
(`proxy_cookie_path /api/v1 /pro-1-api/v1`) so refresh and CSRF cookies are sent
under the public prefix. The frontend location keeps `/pro-1` intact; Next
canonicalizes `/pro-1/` to `/pro-1`, so nginx must not add a trailing-slash
redirect.

### 6.4 Renewal

```bash
# root crontab
0 3 * * * certbot renew --quiet --deploy-hook "docker exec spendly-edge nginx -s reload"
```

---

## 7. Jenkins (step by step)

### 7.1 Build and start the Jenkins container

```bash
sudo mkdir -p /opt/spendly      # Jenkins mounts this path
cd deploy/jenkins
export DOCKER_GID=$(stat -c '%g' /var/run/docker.sock)
docker compose up -d --build
docker exec spendly-jenkins cat /var/jenkins_home/secrets/initialAdminPassword
```

Open `http://<elastic-ip>:8080`, unlock, install suggested plugins (Pipeline,
Git, GitHub).

The image adds the Docker CLI and Compose v2; CI runs inside `rust:1.99-bookworm`
and `node:24-bookworm-slim` containers, so Jenkins needs no Rust/Node.

### 7.2 Credentials

*Manage Jenkins → Credentials → System → Global*:

| ID | Type | Contents |
| --- | --- | --- |
| `github-token` | Username with password | GitHub user + PAT (repo scope) |

Deployment secrets live in `/opt/spendly/env/{mysql,prod}.env` (0600), read by
Jenkins through the mounted `/opt/spendly` volume.

### 7.3 Create the two pipelines

**`spendly-test` — tests only**

1. *New Item → Pipeline*, name `spendly-test`.
2. *Build Triggers* → **GitHub hook trigger for GITScm polling**.
3. *Pipeline → Pipeline script from SCM*: Git URL, credentials `github-token`,
   Branch Specifier `*/test`, Script Path `Jenkinsfile`.
4. Save. The `test` branch runs only the CI stages.

**`spendly-prod` — CI + deploy**

Repeat with name `spendly-prod` and Branch Specifier `*/prod`. Build/deploy run
only on this branch. The `DEPLOY_ENV_OVERRIDE=prod` parameter can force a deploy.

### 7.4 GitHub webhook

Repo → *Settings → Webhooks → Add webhook*:

- Payload URL: `http://<elastic-ip>:8080/github-webhook/`
- Content type: `application/json`
- Events: **Just the push event**

Both jobs receive it; the branch specifier decides which runs.

### 7.5 Prepare deploy state

```bash
sudo mkdir -p /opt/spendly/env /opt/spendly/state
sudo cp deploy/env/prod.env.example /opt/spendly/env/prod.env
sudo chmod 600 /opt/spendly/env/*.env
# edit DATABASE_URL, JWT_SECRET, bootstrap admin, provider keys, etc.
sudo chown -R 1000:1000 /opt/spendly/state
```

### 7.6 Pipeline stages

| Stage | `spendly-test` (`test`) | `spendly-prod` (`prod`) |
| --- | --- | --- |
| Backend CI (fmt/clippy/tests on throwaway MySQL) | yes | yes |
| Supply chain (`cargo deny`) | yes | yes |
| Frontend CI (lint/tsc/tests/next build) | yes | yes |
| Build images | no | yes, with `--build-arg NEXT_PUBLIC_BASE_PATH=/pro-1 --build-arg NEXT_PUBLIC_API_BASE=/pro-1-api/v1` |
| Deploy + health check + rollback | no | yes |

No registry: images are local and referenced by SHA. The frontend image needs
the base-path build args in **both** the builder and runtime stages (Next reads
`basePath` from the config at startup too); the Dockerfile declares them in both.

---

## 8. First deployment order

1. **MySQL** (§5.1) — creates `spendly_db_net` and the schemas.
2. **Jenkins** (§7.1–7.5).
3. Push to `prod` — creates `spendly_prod_{frontend,backend}_net` and deploys.
4. **Edge** (§6.1–6.3) after the app networks exist.
5. Smoke tests:
   ```bash
   curl -fsS https://spendly.duckdns.org/healthz
   curl -fsS https://spendly.duckdns.org/pro-1/manifest.webmanifest
   ```

Pushing to `test` only runs the test suite; it never deploys.

---

## 9. Environment

| | Production |
| --- | --- |
| Branch | `prod` |
| Compose | `deploy/docker-compose.prod.yml` |
| Project | `spendly-prod` |
| Schema | `spendly` |
| Env file | `/opt/spendly/env/prod.env` |
| Frontend | `spendly-prod-frontend:3000` (internal) |
| Backend | `spendly-prod-backend:8080` (internal) |
| Public app | `https://spendly.duckdns.org/pro-1` |
| Public API | `https://spendly.duckdns.org/pro-1-api` |

The `test` branch has no deployment, host, schema, or env file.

---

## 10. Server layout

```text
/opt/
  edge/                 nginx compose + conf.d + certbot webroot
  spendly/
    env/                mysql.env, prod.env   (0600)
    state/              prod.previous (last good SHA)
    mysql/              copy of deploy/mysql (optional)
  jenkins/              copy of deploy/jenkins (optional)
/var/lib/docker/volumes/{spendly_mysql_data,spendly_jenkins_home}
```

KMS/Secrets Manager are not used (AWS Academy lab; see
`plans/08-sync-foundation.md`).

---

## 11. Deploy & rollback runbook

```bash
export IMAGE_TAG=<sha>
export SPENDLY_ENV_FILE=/opt/spendly/env/prod.env
docker compose -p spendly-prod -f deploy/docker-compose.prod.yml \
  --env-file "$SPENDLY_ENV_FILE" up -d --no-build --remove-orphans
docker exec spendly-edge nginx -s reload

docker compose -p spendly-prod -f deploy/docker-compose.prod.yml logs -f backend

# Roll back
export IMAGE_TAG=$(cat /opt/spendly/state/prod.previous)
docker compose -p spendly-prod -f deploy/docker-compose.prod.yml \
  --env-file /opt/spendly/env/prod.env up -d --no-build --remove-orphans
```

The Jenkins prod pipeline performs this automatically and rolls back on a failed
health check.

---

## 12. Git flow

```text
main ──(initial upload only, then frozen)
  └── develop ──[PR]──> test ──[PR]──> prod
```

`test` runs CI; `prod` runs CI and deploys production.

---

## 13. Accepted risks & open items

Accepted:
- SSH, Jenkins and MySQL are reachable from the internet (rubric).
- No backups (course scope).
- `t3.medium` runs Jenkins + MySQL + three apps; 2 GB swap required.
- Jenkins has `/var/run/docker.sock` and a writable `/opt/spendly` mount.

Open:
1. Projects 2/3 locations (`deploy/edge/conf.d/projects.locations`).
2. Whether projects 2/3 share the `spendly` DB user or get their own
   (`deploy/mysql/init/02-projects.sql.example`).

---

## 14. Rubric coverage

| Requirement | Covered by |
| --- | --- |
| Backend + frontend + DB | §2, §4–6 |
| AWS EC2 deployment | §3 |
| One MySQL port 3306, only allowed ports | §1, §3.2, §8 |
| App containers not published | §2, `deploy/docker-compose.prod.yml` |
| Reverse proxy + HTTPS | §6 |
| Test + prod pipelines | §7 (test = CI, prod = deploy) |
| Webhooks | §7.4 |
| 3 projects on one EC2 | §2, §6.3, `/pro-N` routing |
| DuckDNS + certbot renewal | §6.2, §6.4 |
| Git flow `main → develop → test → prod` | §12 |
| Env vars + GitHub creds as Jenkins credentials | §7.2, §7.5 |
