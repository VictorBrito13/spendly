#!/usr/bin/env bash
#
# Run the real Spendly stack for Playwright end-to-end tests.
#
#   tools/e2e-stack.sh
#   E2E_BACKEND_PORT=18080 E2E_FRONTEND_PORT=13000 tools/e2e-stack.sh
#
# Uses a dedicated MySQL database (default `spendly_e2e`) so tests never touch
# development data. The backend is started in the background, migrations run on
# startup, and the frontend runs in the foreground (Playwright's webServer).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BACKEND_PORT="${E2E_BACKEND_PORT:-8080}"
FRONTEND_PORT="${E2E_FRONTEND_PORT:-3000}"
DB_NAME="${E2E_DB_NAME:-spendly_e2e}"
DATABASE_URL_VALUE="${E2E_DATABASE_URL:-mysql://root:root@127.0.0.1:3306/${DB_NAME}}"

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "Missing required command: $1" >&2
    exit 1
  }
}

port_in_use() {
  local port="$1"
  if command -v ss >/dev/null 2>&1; then
    ss -ltn "sport = :$port" 2>/dev/null | grep -q LISTEN
  else
    (exec 3<>"/dev/tcp/127.0.0.1/$port") >/dev/null 2>&1
  fi
}

port_open() {
  local host="$1" port="$2"
  (exec 3<>"/dev/tcp/$host/$port") >/dev/null 2>&1
}

fail_fast_port() {
  local role="$1" port="$2"
  if port_in_use "$port"; then
    echo "E2E $role port $port is already in use; refusing to start the stack." >&2
    exit 1
  fi
}

need cargo
need pnpm
need curl

fail_fast_port backend "$BACKEND_PORT"
fail_fast_port frontend "$FRONTEND_PORT"

# --- database ---------------------------------------------------------------
HAVE_COMPOSE=0
if command -v docker >/dev/null 2>&1 && docker compose version >/dev/null 2>&1; then
  HAVE_COMPOSE=1
fi

if [[ "$HAVE_COMPOSE" == "1" ]]; then
  echo "Starting MySQL (docker compose)..."
  docker compose up -d mysql >/dev/null

  printf "Waiting for MySQL"
  ready=0
  for _ in $(seq 1 60); do
    if docker compose exec -T mysql mysqladmin ping -h 127.0.0.1 -uroot -proot --silent >/dev/null 2>&1; then
      ready=1
      break
    fi
    printf "."
    sleep 1
  done
  if [[ "$ready" != "1" ]]; then
    echo
    echo "MySQL did not become ready in time." >&2
    exit 1
  fi
  echo " ready"

  echo "Ensuring database ${DB_NAME} exists..."
  docker compose exec -T mysql mysql -uroot -proot -e \
    "CREATE DATABASE IF NOT EXISTS \`${DB_NAME}\` CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;" \
    >/dev/null
else
  echo "Docker Compose unavailable; using an existing MySQL on 127.0.0.1:3306." >&2
  if ! port_open 127.0.0.1 3306; then
    echo "MySQL is not reachable on 127.0.0.1:3306." >&2
    exit 1
  fi
  need mysql
  mysql -h127.0.0.1 -uroot -proot -e \
    "CREATE DATABASE IF NOT EXISTS \`${DB_NAME}\` CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;" \
    >/dev/null
fi

# --- backend environment -----------------------------------------------------
export DATABASE_URL="$DATABASE_URL_VALUE"
export PORT="$BACKEND_PORT"
export ENVIRONMENT="development"
export JWT_SECRET="${JWT_SECRET:-spendly-e2e-only-secret-change-me}"
export ACCESS_TOKEN_TTL_SECS="${ACCESS_TOKEN_TTL_SECS:-900}"
export REFRESH_TOKEN_TTL_SECS="${REFRESH_TOKEN_TTL_SECS:-604800}"
export RUST_LOG="${RUST_LOG:-info,spendly_backend=warn}"
export IMPORT_MAPPER_PROVIDER="deterministic"
export PRICE_REFRESH_HOURS="0"
export SQLX_OFFLINE="true"
unset SPENDLY_BOOTSTRAP_ADMIN_EMAIL SPENDLY_BOOTSTRAP_ADMIN_PASSWORD 2>/dev/null || true

# --- backend ----------------------------------------------------------------
BACKEND_LOG="${TMPDIR:-/tmp}/spendly-e2e-backend.$$.log"
BACKEND_PID=""

cleanup() {
  trap - EXIT INT TERM
  if [[ -n "$BACKEND_PID" ]] && kill -0 "$BACKEND_PID" 2>/dev/null; then
    kill -TERM "$BACKEND_PID" 2>/dev/null || true
    wait "$BACKEND_PID" 2>/dev/null || true
  fi
  if [[ -f "$BACKEND_LOG" ]]; then
    rm -f "$BACKEND_LOG"
  fi
}
trap cleanup EXIT INT TERM

echo "Starting backend on http://127.0.0.1:${BACKEND_PORT} (db ${DB_NAME})..."
cargo run -p spendly-backend >"$BACKEND_LOG" 2>&1 &
BACKEND_PID=$!

ready=0
for _ in $(seq 1 180); do
  if ! kill -0 "$BACKEND_PID" 2>/dev/null; then
    echo "Backend exited before becoming healthy:" >&2
    cat "$BACKEND_LOG" >&2 || true
    exit 1
  fi
  if curl -fsS "http://127.0.0.1:${BACKEND_PORT}/health/db" >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 1
done

if [[ "$ready" != "1" ]]; then
  echo "Backend did not become healthy in time:" >&2
  tail -n 80 "$BACKEND_LOG" >&2 || true
  exit 1
fi

echo "Backend ready: http://127.0.0.1:${BACKEND_PORT}"

# Seed a manual USD/MXN quote. Insights and portfolio snapshots require an FX
# rate; without one the KPI endpoint reports `usd_mxn_rate_missing`. The seed is
# idempotent thanks to the (date, asset_id, provider) unique key.
SEED_SQL="
insert into price_snapshots (id, \`date\`, asset_id, price_usd, price_mxn, provider)
values
  (uuid_to_bin(uuid()), curdate(), uuid_to_bin('a0000000-0000-4000-8000-000000000002'), 1, 17.50, 'manual'),
  (uuid_to_bin(uuid()), last_day(curdate() - interval 1 month), uuid_to_bin('a0000000-0000-4000-8000-000000000002'), 1, 17.50, 'manual')
on duplicate key update price_usd = values(price_usd), price_mxn = values(price_mxn);
"
if [[ "$HAVE_COMPOSE" == "1" ]]; then
  docker compose exec -T mysql mysql -uroot -proot "$DB_NAME" -e "$SEED_SQL" >/dev/null
else
  mysql -h127.0.0.1 -uroot -proot "$DB_NAME" -e "$SEED_SQL" >/dev/null
fi

echo "Starting frontend on http://localhost:${FRONTEND_PORT} ..."

cd "$ROOT/apps/frontend"
PORT="$FRONTEND_PORT" \
  NEXT_PUBLIC_API_URL="http://127.0.0.1:${BACKEND_PORT}" \
  pnpm dev
