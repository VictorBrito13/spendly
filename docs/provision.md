# Provisioning & Deployment — Spendly on AWS EC2

Status: **draft v1** (2026-12-01)
Scope: infrastructure and deployment for Spendly, one of three course projects.
The other two projects are developed externally but **share this EC2 and its nginx
edge**, so the routing is designed for three apps.

Related: `docs/development-standard.md` (engineering rules), `docs/evaluation_criteria.md`
(the rubric this document satisfies).

---

## 1. Decisions (locked)

| Area | Decision |
| --- | --- |
| Cloud | AWS EC2, region **us-east-1** |
| Instance | **t3.medium**, Ubuntu **24.04 LTS** (see §12 capacity note) |
| Public IP | Elastic IP (stable, required for DuckDNS) |
| Domain | DuckDNS `spendly.duckdns.org` (test: `spendly-test.duckdns.org`) |
| TLS | Let's Encrypt via **certbot** on the host |
| Edge | **nginx** in a dedicated Docker Compose stack (`/opt/edge`) |
| App runtime | Docker Compose, one stack per environment |
| Database | **MySQL 8.4 LTS**, port **3306 published to the host and open externally** |
| Container ports | Only 22, 80, 443, 8080 (Jenkins), 3306 (MySQL) reachable |
| CI/CD | Jenkins (container) on port 8080, GitHub webhooks |
| Environments | `test` and `prod` on the same EC2, separate stacks + databases |
| Registry | **None** — Jenkins builds on the EC2 and keeps images locally |
| Backups | **None** (accepted risk, see §12) |
| Git flow | `main` (initial only) → `develop` → `test` → `prod` via PRs |

> Change from earlier notes: the stack moves from PostgreSQL to **MySQL 8.4** and the
> database port is now exposed. `docs/development-standard.md` has been reconciled
> with this (schema types, SQLx `mysql` feature, branch flow).

---

## 2. Target architecture

```text
                              Internet
                                 │ 22 / 80 / 443 / 8080 / 3306
                                 ▼
                    ┌───────────────────────────┐
                    │        EC2 instance        │
                    │  (Elastic IP, DuckDNS)     │
                    │                            │
                    │  ┌──────────────────────┐  │
                    │  │ nginx  (edge stack)  │  │
                    │  │ :80 :443             │  │
                    │  └──────┬───────┬───────┘  │
                    │         │       │          │
                    │  spendly_frontend_net  spendly_backend_net
                    │         │       │          │
                    │   ┌─────▼───┐ ┌─▼───────┐  │
                    │   │frontend │ │ backend │  │
                    │   │:3000    │ │ :8080   │  │
                    │   └─────────┘ └─┬───────┘  │
                    │                │           │
                    │   spendly_backend_net       │
                    │         ┌───────▼──────┐    │
                    │         │ mysql :3306  │    │
                    │         └──────────────┘    │
                    │                             │
                    │   [project 2]  [project 3]  │  ← external teams,
                    │        └──────────┘         │    join the edge network
                    └─────────────────────────────┘
```

Network isolation is preserved: the frontend and backend never share a network;
nginx is the only component attached to both. MySQL is only on `backend_net`, but
its port is published on the host because the rubric requires 3306 externally
reachable.

---

## 3. One-time AWS provisioning

### 3.1 Instance

1. Launch an **Ubuntu Server 24.04 LTS** EC2 instance, `t3.medium`, 30 GB gp3.
2. Allocate an **Elastic IP** and associate it with the instance.
3. Create/attach an SSH key pair; keep the private key off the server.

### 3.2 Security group (per rubric: only these ports, all sources)

| Port | Service | Source |
| --- | --- | --- |
| 22 | SSH | `0.0.0.0/0` |
| 80 | HTTP (nginx / ACME) | `0.0.0.0/0` |
| 443 | HTTPS (nginx) | `0.0.0.0/0` |
| 8080 | Jenkins | `0.0.0.0/0` |
| 3306 | MySQL | `0.0.0.0/0` |

Outbound: all. Everything else closed.

> This is the rubric's literal requirement and it is **risky**: SSH, Jenkins and
> MySQL are exposed to the internet. Mitigations are mandatory (§12).

### 3.3 Host packages and hardening

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y ca-certificates curl git certbot fail2ban ufw

# Docker Engine + Compose plugin
curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker "$USER"

# Swap to absorb t3.medium memory pressure
sudo fallocate -l 2G /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile
sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

- SSH: key-only (`PasswordAuthentication no`), `fail2ban` enabled.
- Jenkins: strong admin password, no self-signup, Matrix Authorization.

---

## 4. Docker & Compose topology

### 4.1 Networks

| Network | Members | Notes |
| --- | --- | --- |
| `spendly_frontend_net` | `frontend`, `nginx` | fixed `name:` in Compose |
| `spendly_backend_net` | `backend`, `mysql`, `nginx` | fixed `name:` |
| `edge` (external) | `nginx` + projects 2/3 | created once: `docker network create edge` |

The `edge` network is how the two externally-developed projects connect to the
shared nginx. They attach their public-facing service to `edge`; nginx also joins
their project networks (declared `external: true`) or reaches them via `edge`.

### 4.2 Services

| Service | Image | Published | Networks |
| --- | --- | --- | --- |
| `nginx` | `nginx:1.27-alpine` | `80:80`, `443:443` | frontend + backend + edge |
| `frontend` | built from `apps/frontend/Dockerfile` | none | frontend |
| `backend` | built from `apps/backend/Dockerfile` | none | backend |
| `mysql` | `mysql:8.4` | `3306:3306` (required) | backend |
| `jenkins` | built from `jenkins/Dockerfile` | `8080:8080` | dedicated |

Volumes: `mysql_data`, `nginx_certs` (bind to host `/etc/letsencrypt`), `jenkins_home`.

---

## 5. MySQL

- Image: `mysql:8.4`, `utf8mb4` / `utf8mb4_0900_ai_ci`.
- Databases: `spendly_test`, `spendly_prod`.
- Users:
  - `spendly_app` — least privilege (`SELECT, INSERT, UPDATE, DELETE` + migration
    grants on its schema only).
  - `root` — local only / not used by the app.
- External access: `3306:3306` published and open per §3.2. Strong random passwords
  from Jenkins credentials; never committed.
- SQLx switches from the `postgres` feature to the `mysql` feature. Schema rewrite:
  `gen_random_uuid()` → app-generated UUIDs, `timestamptz` → `TIMESTAMP`,
  `numeric` → `DECIMAL`, `boolean` → `TINYINT(1)`, `text` checks → `CHECK`
  constraints (MySQL ≥ 8.0.16 enforces them).
- Migrations run on backend startup (`db::run_migrations`) and must be re-runnable.

---

## 6. nginx & TLS

### 6.1 Edge stack (`/opt/edge/docker-compose.yml`)

nginx is a **separate Compose stack** (not inside Spendly's stack) so it survives
app redeploys and can route all three projects.

```yaml
services:
  nginx:
    image: nginx:1.27-alpine
    ports: ["80:80", "443:443"]
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
      - ./conf.d:/etc/nginx/conf.d:ro
      - /etc/letsencrypt:/etc/letsencrypt:ro
      - ./certbot/www:/var/www/certbot:ro
    networks: [spendly_frontend_net, spendly_backend_net, edge]
    restart: unless-stopped

networks:
  spendly_frontend_net: { external: true, name: spendly_frontend_net }
  spendly_backend_net:  { external: true, name: spendly_backend_net }
  edge:                 { external: true, name: edge }
```

### 6.2 Routing

```nginx
# conf.d/spendly.conf
server {
    listen 80;
    server_name spendly.duckdns.org;
    location /.well-known/acme-challenge/ { root /var/www/certbot; }
    location / { return 301 https://$host$request_uri; }
}

server {
    listen 443 ssl;
    server_name spendly.duckdns.org;
    ssl_certificate     /etc/letsencrypt/live/spendly.duckdns.org/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/spendly.duckdns.org/privkey.pem;

    location /api/ { proxy_pass http://backend:8080; }
    location /     { proxy_pass http://frontend:3000; }
}
```

Test: `spendly-test.duckdns.org` gets an equivalent server block pointing at the
test stack. Projects 2 and 3 add their own `conf.d/<project>.conf` blocks with
their own `server_name`s and upstreams.

### 6.3 DuckDNS

Create the DuckDNS subdomains (`spendly`, `spendly-test`) pointing at the Elastic
IP, then keep them updated:

```bash
*/5 * * * * curl -s "https://www.duckdns.org/update?domains=spendly&token=$TOKEN&ip=" >/dev/null
```

The token lives in a root-only file (or Jenkins credentials), never in git.

### 6.4 Certbot

```bash
sudo certbot certonly --webroot -w /var/www/certbot \
  -d spendly.duckdns.org -d spendly-test.duckdns.org \
  --email 20233tn233@utez.edu.mx --agree-tos --non-interactive
```

Renewal (cron or systemd timer) with a reload hook:

```bash
0 3 * * * certbot renew --quiet --deploy-hook \
  "docker compose -f /opt/edge/docker-compose.yml exec nginx nginx -s reload"
```

---

## 7. Jenkins

### 7.1 What is `docker.sock`?

`/var/run/docker.sock` is the Unix socket the Docker daemon listens on. Mounting it
into a container lets that container ask the **host's** Docker daemon to build and
run images (so Jenkins can build the app images without its own Docker daemon).
Caveat: access to the socket is effectively **root on the host** — anyone who can
use it can control Docker. It is accepted here for the course environment; the
safer alternative is a Jenkins agent running on the host.

"Credentials" are not a folder you edit: Jenkins stores them **inside its home
directory** (`$JENKINS_HOME`), encrypted with `$JENKINS_HOME/secrets/`. Because we
mount `jenkins_home` as a volume, jobs, config and credentials survive container
recreation. Add/edit them via the Jenkins UI → *Manage Jenkins → Credentials →
System → Global*.

### 7.2 Jenkins container

Build a small image with the Docker CLI (the stock image does not include it):

```dockerfile
# jenkins/Dockerfile
FROM jenkins/jenkins:lts
USER root
RUN apt-get update && apt-get install -y docker.io && rm -rf /var/lib/apt/lists/*
USER jenkins
```

```bash
docker build -t spendly-jenkins ./jenkins
docker run -d --name jenkins --restart unless-stopped \
  -p 8080:8080 -p 50000:50000 \
  -v jenkins_home:/var/jenkins_home \
  -v /var/run/docker.sock:/var/run/docker.sock \
  --group-add "$(stat -c '%g' /var/run/docker.sock)" \
  spendly-jenkins
```

### 7.3 Credentials (IDs)

| ID | Contents |
| --- | --- |
| `spendly-db-password` | MySQL app user password |
| `spendly-jwt-secret` | JWT signing secret |
| `duckdns-token` | DuckDNS update token |
| `github-token` | GitHub repo access (checkout + webhooks) |

### 7.4 Pipelines and webhooks

One `Jenkinsfile` at the repo root with branch-conditional stages:

| Stage | Runs on | Action |
| --- | --- | --- |
| `checkout` | all | GitHub checkout |
| `backend-ci` | all | `fmt --check`, `clippy -D warnings`, `test`, `deny` |
| `frontend-ci` | all | lint, `tsc --noEmit`, tests, build |
| `build-images` | `test`, `prod` | build frontend/backend images locally, tag with git SHA |
| `deploy-test` | `test` | `docker compose -f ...test.yml up -d` |
| `deploy-prod` | `prod` | `docker compose -f ...prod.yml up -d` |

Webhook: GitHub repo → *Settings → Webhooks* →
`http://<elastic-ip>:8080/github-webhook/` with a secret token; enable
"GitHub hook trigger for GITScm polling" on the Jenkins job.

No registry: Jenkins builds the SHA-tagged images on the EC2 and keeps them in the
local Docker daemon. Deploy and rollback both use those local tags (never `latest`).

---

## 8. Environments

| | Test | Prod |
| --- | --- | --- |
| Branch | `test` | `prod` |
| Compose | `/opt/spendly/docker-compose.test.yml` | `/opt/spendly/docker-compose.prod.yml` |
| Database | `spendly_test` | `spendly_prod` |
| Domain | `spendly-test.duckdns.org` | `spendly.duckdns.org` |
| Backend port | 18080 (internal) | 8080 (internal) |

Both stacks live on the same EC2 and use the same nginx edge, which routes by
`server_name`. MySQL may run once with two databases, or once per stack — start
with one instance and two databases.

---

## 9. Server layout

```text
/opt/
  edge/                 nginx compose + conf.d + certbot webroot
  spendly/
    compose.test.yml
    compose.prod.yml
    .env.test           (0600, not in git)
    .env.prod           (0600, not in git)
    # Secrets (JWT, DB, SPENDLY_MASTER_KEY) live only in these env files /
    # Jenkins credentials. KMS/Secrets Manager are NOT used: the AWS Academy
    # Learner Lab cannot host long-lived keys (LabRole-only IAM, rotating
    # session credentials, class end date). See 08-sync-foundation.md.
  jenkins/              Dockerfile
  duckdns.env           (0600)
/var/lib/docker/volumes/jenkins_home
```

---

## 10. Deploy & rollback runbook

```bash
# Deploy (normally done by Jenkins; images already built locally)
cd /opt/spendly
docker compose -f docker-compose.prod.yml up -d
docker compose -f docker-compose.prod.yml ps

# Logs
docker compose -f docker-compose.prod.yml logs -f backend

# Rollback to a previous SHA
IMAGE_TAG=<previous-sha> docker compose -f docker-compose.prod.yml up -d

# Reload nginx after config/cert changes
docker compose -f /opt/edge/docker-compose.yml exec nginx nginx -s reload
```

Health: every service has a `healthcheck`; the deploy stage fails if
`/health/db` does not return 200 after startup.

---

## 11. Git flow (per rubric [7])

```text
main ──(initial upload only, then frozen)
  └── develop ──[PR]──> test ──[PR]──> prod
```

- `main`: initial import only; never receives further changes.
- `develop`: integration; CI runs on every push/PR.
- `test`: PR from `develop`; deploys the test environment.
- `prod`: PR from `test`; deploys production.

Jenkins is triggered by GitHub webhooks on `develop`, `test` and `prod`.

---

## 12. Accepted risks & open items

Accepted (per course requirements):
- MySQL 3306 and SSH 22 open to `0.0.0.0/0`. Mitigate with key-only SSH, `fail2ban`,
  strong DB passwords, and a least-privilege DB user.
- Jenkins 8080 open. Mitigate with a strong admin password, no signup, Matrix auth.
- **No backups.** Accepted for the course; data loss is possible. If this changes,
  add a daily `mysqldump` to S3 with retention.
- `t3.medium` (4 GB) runs Jenkins + MySQL + 3 apps. A 2 GB swap file is added; if
  the instance thrashes, upgrade to `t3.large` (8 GB).

Resolved:
- Certbot email: `20233tn233@utez.edu.mx`.
- No container registry; images stay local on the EC2.

Open items:
1. Domains/ports for **projects 2 and 3** so nginx `server_name`s can be finalized.
2. Auth details are defined in `docs/auth.md`.

---

## 13. Rubric coverage

| Rubric requirement | Covered by |
| --- | --- |
| Backend + frontend + DB | §4.2 services |
| AWS EC2 deployment | §3 |
| Security context | §3.3, §7.3, MySQL least privilege |
| Modules by roles / SuperAdmin / 2+ roles | roles pass (separate doc) |
| Test + prod pipelines | §7.4, §8 |
| Webhooks | §7.4 |
| Lockfiles | `Cargo.lock`, `pnpm-lock.yaml` (CI uses locked installs) |
| HTTP inside EC2, only allowed ports | §3.2, §4 |
| DuckDNS | §6.3 |
| Certbot / HTTPS renewal | §6.4 |
| Reverse proxy + HTTPS | §6 |
| EC2 with Jenkins/Docker/git | §3.3, §7 |
| 3 projects on the EC2, Docker | §2, §4.1 |
| PWA | `development-standard.md` / frontend README |
| Deployment flow `main → develop → test → prod` | §11 |
| Env vars + GitHub creds as Jenkins credentials | §7.3 |
