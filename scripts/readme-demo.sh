#!/usr/bin/env sh
# Records the README animation: runs `apps/web/e2e/demo.spec.ts` through `scripts/e2e.sh` and
# turns its video into `docs/media/demo.gif` with ffmpeg, from the first domain to the end.
#
#   scripts/readme-demo.sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/apexssl-demo.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

APEXSSL_E2E_DEMO="$work/video" "$root/scripts/e2e.sh" e2e/demo.spec.ts | tee "$work/run.log"
set -- $(grep -o 'apexssl-demo .*' "$work/run.log" | tail -n 1)
video=$2
start=$3

mkdir -p "$root/docs/media"
ffmpeg -loglevel error -y -ss "$start" -i "$video" \
  -vf "fps=12,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
  "$root/docs/media/demo.gif"
ls -lh "$root/docs/media/demo.gif"
