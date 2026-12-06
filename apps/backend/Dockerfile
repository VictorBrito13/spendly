# syntax=docker/dockerfile:1

FROM rust:1.99-bookworm AS builder

WORKDIR /app

ENV SQLX_OFFLINE=true
# The EC2 has ~2 GiB RAM; keep the release build from exhausting it.
ENV CARGO_BUILD_JOBS=2

COPY Cargo.toml Cargo.lock ./
COPY apps/backend/Cargo.toml apps/backend/Cargo.toml

RUN mkdir -p apps/backend/src \
    && printf 'pub fn placeholder() {}\n' > apps/backend/src/lib.rs \
    && printf 'fn main() {}\n' > apps/backend/src/main.rs \
    && cargo build --release --locked

COPY .sqlx ./.sqlx
COPY apps/backend/migrations apps/backend/migrations
COPY apps/backend/src apps/backend/src

RUN touch apps/backend/src/lib.rs apps/backend/src/main.rs \
    && cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 app \
    && useradd --system --uid 10001 --gid app --home-dir /app --shell /usr/sbin/nologin app

WORKDIR /app

COPY --from=builder --chown=app:app --chmod=0755 /app/target/release/spendly-backend /usr/local/bin/spendly-backend

USER app

EXPOSE 8080

HEALTHCHECK --interval=10s --timeout=3s --start-period=20s --retries=5 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

CMD ["spendly-backend"]
