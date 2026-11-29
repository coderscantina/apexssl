#!/usr/bin/env bash
# Downloads the Caddy release pinned in sources/manifest.json for this machine into
# .tools/caddy/caddy and verifies it against the SHA-512 sums below, taken from the release's
# caddy_<version>_checksums.txt. The Caddy integration test runs this binary.
#
# Usage: scripts/fetch-caddy.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
pinned="v2.11.9"
manifest_version="$(sed -n '/"name": "caddy"/,/}/s/.*"version": "\([^"]*\)".*/\1/p' "$root/sources/manifest.json")"
if [[ "$manifest_version" != "$pinned" ]]; then
	echo "sources/manifest.json pins Caddy $manifest_version, this script has sums for $pinned: update both" >&2
	exit 1
fi

case "$(uname -s)" in
Darwin) os=mac ;;
Linux) os=linux ;;
*) echo "no pinned Caddy build for $(uname -s)" >&2; exit 1 ;;
esac
case "$(uname -m)" in
x86_64 | amd64) arch=amd64 ;;
arm64 | aarch64) arch=arm64 ;;
*) echo "no pinned Caddy build for $(uname -m)" >&2; exit 1 ;;
esac

case "$os-$arch" in
linux-amd64) sum=0e85544340290a16ce4bfb76fe7d65e9de1bf3a6e67f5ccfff30b30d27ea4c73e078077b7bf3e58ae60b6b12e44327705287059c775bca5782e8ee85ea7edd75 ;;
linux-arm64) sum=9e5e76d7888542924de2c25353ae87c5f77e2a22c5b1198633cae13688922282e05383d142599205c88d8d80eee5e967d291214d7abce4835329a191b20dd6e0 ;;
mac-amd64) sum=c36155058098d916a2f3049be3ade6ccb0a1cb0cf3cb50ee8806ea67d5249e567cf053024a5a4d2d50df5ec338c84c52aae1dfb147dfc62cabe1574a36d39282 ;;
mac-arm64) sum=166a8fdd183dc597ebe3a12d71e2e8eb313ab673ae8d3e286cb92bb0078d04233c23347543f7d7e8285b44136416e6718b0d106afe973de8ede4d81b6809c6bb ;;
esac

dir="$root/.tools/caddy"
if [[ -x "$dir/caddy" ]] && [[ "$("$dir/caddy" version)" == "$pinned "* ]]; then
	echo "Caddy $pinned is already in $dir"
	exit 0
fi

archive="caddy_${pinned#v}_${os}_${arch}.tar.gz"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
curl --fail --silent --show-error --location \
	--output "$scratch/$archive" \
	"https://github.com/caddyserver/caddy/releases/download/$pinned/$archive"
if command -v sha512sum >/dev/null; then
	actual="$(sha512sum "$scratch/$archive" | cut -d' ' -f1)"
else
	actual="$(shasum -a 512 "$scratch/$archive" | cut -d' ' -f1)"
fi
if [[ "$actual" != "$sum" ]]; then
	echo "checksum mismatch for $archive" >&2
	exit 1
fi

mkdir -p "$scratch/out"
tar -xzf "$scratch/$archive" -C "$scratch/out" caddy
mkdir -p "$dir"
mv "$scratch/out/caddy" "$dir/caddy"
echo "Caddy $pinned in $dir/caddy"
