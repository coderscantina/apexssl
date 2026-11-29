#!/usr/bin/env bash
# Runs every row of fixtures/ops02/expectations.csv against a live host with curl and
# compares the answer with the contract's ops02 fixture rules
# (docs/contracts/redirect-rules.md#ops02-fixture).
#
#   scripts/ops02-check.sh                      # against the host the DNS names, 150 ms apart
#   scripts/ops02-check.sh --local 127.0.0.1:8081 --delay 0
#                                               # on the host: apexssl's redirect listener
#
# A row passes when the Location equals the recorded one, or the recorded final destination
# (ops02 took two hops, http then https on the same host), or that without a bare `?`.
# The first form is nginx, the other two are ApexSSL. --local sends every row as plain http
# to the given address with the row's Host, because the redirect answer does not depend on
# the scheme. Exits with 1 when a row failed and prints the failed rows.
set -euo pipefail

csv="$(dirname "$0")/../fixtures/ops02/expectations.csv"
local_addr=""
delay=0.15

while [ $# -gt 0 ]; do
  case "$1" in
    --local) local_addr="$2"; shift 2 ;;
    --delay) delay="$2"; shift 2 ;;
    --csv) csv="$2"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

declare -A recorded
while IFS=, read -r url status location; do
  recorded["$url"]="$location"
done < <(tail -n +2 "$csv")

exact=0 final=0 bare=0 failed=0
while IFS=, read -r url status location; do
  want_final="$location"
  if [ -n "${recorded[$location]+set}" ]; then
    want_final="${recorded[$location]}"
  fi

  request="$url"
  args=(-s -g -o /dev/null -w '%{http_code}\n%header{location}' --max-time 10)
  if [ -n "$local_addr" ]; then
    rest="${url#*://}"
    host="${rest%%[/?]*}"
    request="http://$rest"
    args+=(--connect-to "$host:80:$local_addr")
  fi

  answer="$(curl "${args[@]}" "$request" || true)"
  got_status="${answer%%$'\n'*}"
  got="${answer#*$'\n'}"

  if [ "$got_status" = "$status" ] && [ "$got" = "$location" ]; then
    exact=$((exact + 1))
  elif [ "$got_status" = "$status" ] && [ "$got" = "$want_final" ]; then
    final=$((final + 1))
  elif [ "$got_status" = "$status" ] && [ "$got?" = "$want_final" ]; then
    bare=$((bare + 1))
  else
    failed=$((failed + 1))
    printf 'FAIL %s: got %s %s, want %s %s\n' "$url" "$got_status" "$got" "$status" "$want_final"
  fi

  [ "$delay" = 0 ] || sleep "$delay"
done < <(tail -n +2 "$csv")

echo "ops02 fixture: $exact as recorded, $final in one hop, $bare without a bare ?, $failed failed"
[ "$failed" -eq 0 ]
