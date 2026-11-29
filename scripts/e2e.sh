#!/usr/bin/env sh
# Runs the browser journeys (`bun run e2e`) on a throwaway instance: builds `apexssl` and the web
# UI, creates an empty data directory and the first admin's invite with `apexssl invite --admin`,
# serves the API and the built UI, then runs Playwright. It stops what it started and removes its
# temporary directory on exit.
#
#   scripts/e2e.sh [--keep] [playwright args...]    e.g. scripts/e2e.sh e2e/identity.spec.ts
#
# --keep leaves the temporary directory (data, logs) in place.
# APEXSSL_E2E_PORT sets the admin port the browser opens (default 8095). The redirect, internal and
# Caddy log listeners take the next three ports. APEXSSL_E2E_SHOTS=<dir> saves screenshots of every screen the
# journeys look at. Set CARGO_TARGET_DIR to build elsewhere.
#
# The server serves the built UI from APEXSSL_WEB_DIR next to the API, as in production.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
target=${CARGO_TARGET_DIR:-$root/target}
port=${APEXSSL_E2E_PORT:-8095}
keep=0
if [ "${1:-}" = "--keep" ]; then
  keep=1
  shift
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/apexssl-e2e.XXXXXX")
server_pid=
cleanup() {
  if [ -n "$server_pid" ]; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  if [ "$keep" = 0 ]; then rm -rf "$work"; else echo "kept $work"; fi
}
trap cleanup EXIT INT TERM

cargo build --manifest-path "$root/Cargo.toml" -p apexssl-server --bin apexssl
apexssl=$target/debug/apexssl

cd "$root/apps/web"
bun run build

export APEXSSL_DATA_DIR="$work/data"
export APEXSSL_PUBLIC_URL="http://localhost:$port"
export APEXSSL_ALLOW_HTTP_LOCALHOST=true
export APEXSSL_ADMIN_ADDR="127.0.0.1:$port"
export APEXSSL_REDIRECT_ADDR="127.0.0.1:$((port + 1))"
export APEXSSL_INTERNAL_ADDR="127.0.0.1:$((port + 2))"
export APEXSSL_CADDY_LOG_ADDR="127.0.0.1:$((port + 3))"
export APEXSSL_WEB_DIR="$root/apps/web/dist"
mkdir -p "$APEXSSL_DATA_DIR"

admin_invite=$("$apexssl" invite --admin 2>/dev/null)

"$apexssl" serve > "$work/server.log" 2>&1 &
server_pid=$!
echo "server pid $server_pid on $APEXSSL_PUBLIC_URL"

waited=0
until curl -fsS "$APEXSSL_PUBLIC_URL/health" > /dev/null 2>&1; do
  kill -0 "$server_pid" 2>/dev/null || { cat "$work/server.log" >&2; exit 1; }
  [ "$waited" -lt 60 ] || { echo "server did not start" >&2; exit 1; }
  sleep 1
  waited=$((waited + 1))
done

set +e
APEXSSL_E2E_URL="$APEXSSL_PUBLIC_URL" \
APEXSSL_E2E_ADMIN_INVITE="$admin_invite" \
  bun run e2e "$@"
status=$?
exit "$status"
