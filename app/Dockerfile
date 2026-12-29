# syntax=docker/dockerfile:1

# Frontend assets: Vite writes them to public/build.
FROM node:24-slim AS assets
WORKDIR /app
RUN npm install -g pnpm@12.14.0
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN --mount=type=cache,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN pnpm run build

# Release binary, with the migrations compiled in.
FROM rust:1-trixie AS server
WORKDIR /app
# .cargo/config.toml points build-dir at a shared host cache; keep it in the cached target instead.
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/movie-snob /usr/local/bin/movie-snob

# Runtime: the binary plus the directories it reads while running.
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1000 snob
WORKDIR /app
COPY --from=server /usr/local/bin/movie-snob ./movie-snob
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY --chown=snob storage ./storage
COPY --chmod=755 docker/entrypoint.sh ./entrypoint.sh
USER snob

# Sessions and cache live in Postgres. Queued jobs run inline, so no worker is needed.
ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    DB_CONNECTION=postgres \
    SESSION_DRIVER=database \
    SESSION_ENCRYPT=true \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync
EXPOSE 8000

# Creates APP_KEY when missing and runs pending migrations before the server starts.
ENTRYPOINT ["./entrypoint.sh"]
