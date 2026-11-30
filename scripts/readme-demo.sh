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
# mpdecimate drops frames that repeat the one before, so pauses cost nothing; the final delay
# keeps the closing pause, which has no next frame to end it. 800 px is the README's width.
ffmpeg -loglevel error -y -ss "$start" -i "$video" \
  -vf "fps=10,mpdecimate,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=64:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
  -fps_mode vfr -final_delay 300 "$root/docs/media/demo.gif"
ls -lh "$root/docs/media/demo.gif"
