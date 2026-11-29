# The ApexSSL image: the static musl binary with the built admin UI beside it. Caddy runs in
# its own container, see deploy/compose.yml.
#
#   docker build --build-arg APEXSSL_GIT_SHA=$(git rev-parse --short HEAD) -t apexssl .
#
# The database lives in /data. The listeners stay on 127.0.0.1, so the container has to share
# Caddy's network namespace (network_mode: service:caddy).

FROM oven/bun:1.4 AS web
WORKDIR /src/apps/web
COPY apps/web/package.json apps/web/bun.lock ./
RUN bun install --frozen-lockfile
COPY apps/web ./
RUN bun run build

# Alpine's Rust targets musl natively, the same target as the release binaries.
FROM rust:1.100-alpine AS server
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY apps/server apps/server
COPY crates crates
COPY tools tools
# The release commit, shown by `apexssl --version` and /health. Declared late so it
# invalidates no layer above.
ARG APEXSSL_GIT_SHA
RUN cargo build --release --locked -p apexssl-server --bin apexssl \
    && cp target/release/apexssl /apexssl

FROM alpine:3.23
# sqlite is for backups (docs/guide/backup.md). busybox wget answers the health check.
RUN apk add --no-cache sqlite \
    && adduser -S -D -H -u 10001 -h /data apexssl \
    && install -d -o apexssl -g nogroup -m 0750 /data
COPY --from=server /apexssl /usr/local/bin/apexssl
COPY --from=web /src/apps/web/dist /usr/local/share/apexssl/web
ENV APEXSSL_DATA_DIR=/data \
    APEXSSL_WEB_DIR=/usr/local/share/apexssl/web
USER apexssl
VOLUME /data
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s \
    CMD wget -q -O /dev/null http://127.0.0.1:8080/health || exit 1
ENTRYPOINT ["apexssl"]
CMD ["serve"]
