#!/usr/bin/env bash
#
# Run the Spendly backend and frontend together for local development.
#
#   tools/dev.sh              # start MySQL (Docker), API and web app
#   tools/dev.sh --no-db      # skip `docker compose up` (use an existing DB)
#   BACKEND_PORT=8081 FRONTEND_PORT=3001 tools/dev.sh
#
# Ctrl-C stops both processes. MySQL is left running so the next start is fast.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

START_DB=1
for arg in "$@"; do
  case "$arg" in
    --no-db|--skip-db) START_DB=0 ;;
    -h|--help)
      sed -n '3,9p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

BACKEND_PORT="${BACKEND_PORT:-${PORT:-8080}}"
FRONTEND_PORT="${FRONTEND_PORT:-3000}"

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "Missing required command: $1" >&2
    exit 1
  }
}

need cargo
need pnpm

# --- environment files ------------------------------------------------------
if [[ ! -f .env ]]; then
  cp .env.example .env
  echo "Created .env from .env.example; review JWT_SECRET and the bootstrap admin."
fi

if [[ ! -f apps/frontend/.env && -f apps/frontend/.env.example ]]; then
  cp apps/frontend/.env.example apps/frontend/.env
fi

# Export the backend env so both the SQLx macros and the runtime see it.
set -a
# shellcheck disable=SC1091
source ./.env
set +a

# --- database ---------------------------------------------------------------
if [[ "$START_DB" == "1" ]]; then
  if command -v docker >/dev/null 2>&1 && docker compose version >/dev/null 2>&1; then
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
  else
    echo "Docker Compose not available; assuming MySQL is already running." >&2
  fi
fi

# --- process startup --------------------------------------------------------
HAVE_SETSID=0
command -v setsid >/dev/null 2>&1 && HAVE_SETSID=1

BACKEND_PID=""
FRONTEND_PID=""

start() {
  # start <role> <workdir> <command...>
  local role="$1" dir="$2"
  shift 2
  if [[ "$HAVE_SETSID" == "1" ]]; then
    (
      cd "$dir"
      exec setsid "$@"
    ) &
  else
    (
      cd "$dir"
      exec "$@"
    ) &
  fi
  if [[ "$role" == "backend" ]]; then
    BACKEND_PID=$!
  else
    FRONTEND_PID=$!
  fi
}

cleanup() {
  trap - EXIT INT TERM
  for pid in "$FRONTEND_PID" "$BACKEND_PID"; do
    [[ -n "$pid" ]] || continue
    if [[ "$HAVE_SETSID" == "1" ]]; then
      kill -TERM -- "-$pid" 2>/dev/null || kill -TERM "$pid" 2>/dev/null || true
    else
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  wait 2>/dev/null || true
}
trap cleanup EXIT INT TERM

API_URL="http://localhost:${BACKEND_PORT}"

echo "Starting API on ${API_URL} ..."
start backend "$ROOT" env PORT="$BACKEND_PORT" SQLX_OFFLINE=true cargo run -p spendly-backend

echo "Starting web app on http://localhost:${FRONTEND_PORT} ..."
start frontend "$ROOT/apps/frontend" env \
  PORT="$FRONTEND_PORT" \
  NEXT_PUBLIC_API_URL="$API_URL" \
  pnpm dev

cat <<EOF

  Backend : ${API_URL}  (health: ${API_URL}/health)
  Frontend: http://localhost:${FRONTEND_PORT}
  Auth    : http://localhost:${FRONTEND_PORT}/login

  Press Ctrl-C to stop both. MySQL is left running.
EOF

if wait -n "$BACKEND_PID" "$FRONTEND_PID"; then
  status=0
else
  status=$?
fi

echo "One process exited; stopping the other."
cleanup
exit "$status"
