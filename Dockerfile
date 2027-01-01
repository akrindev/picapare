# syntax=docker/dockerfile:1

FROM oven/bun:1-slim AS frontend
WORKDIR /app

COPY package.json bun.lock vite.config.ts tsconfig.json ./
RUN bun install --frozen-lockfile

COPY resources/ resources/
COPY public/ public/
RUN bun --bun run build

FROM rust:1-bookworm AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    cmake \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo/ .cargo/
COPY database/ database/
COPY public/robots.txt public/robots.txt
COPY src/ src/

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/picabooth-compare /app/picabooth-compare
COPY --from=frontend /app/public /app/public
COPY resources/views /app/resources/views
COPY docker/entrypoint.sh /app/docker/entrypoint.sh

RUN chmod +x /app/docker/entrypoint.sh \
    && mkdir -p /app/storage/app /app/storage/app/public /app/storage/logs

# CSR-only default (no Node/Bun runtime in slim image); override PICAPARE_MEDIA_DISK=s3 for S3.
ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000" \
    PICAPARE_MEDIA_DISK=public \
    INERTIA_SSR=false

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

ENTRYPOINT ["/app/docker/entrypoint.sh"]
CMD ["/app/picabooth-compare"]
