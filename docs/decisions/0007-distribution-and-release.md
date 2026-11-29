# 0007: Binaries with systemd, plus a container image, released with CalVer

Status: Adopted by Mike on 2026-11-29

## Problem

ApexSSL is a public product, and its first install is ops02, a 1 GB host without Docker.

## Constraints

- Small hosts must run it without Docker.
- People who run everything in containers expect an image and a compose file.

## Choice

- GitHub releases carry static linux binaries (amd64, arm64, musl), the web UI as a tarball, a systemd unit for `apexssl`, a Caddyfile and an install guide that installs Caddy from its official packages.
- A multi-arch image on `ghcr.io/coderscantina/apexssl` and a compose file that runs it beside the official Caddy image.
- Version `YY.M.D`, `YY.M.D.2` for a second release on the same day, set by `release.sh` as in holocron, with a gitmoji changelog.
- CI on GitHub Actions: Rust fmt, clippy, tests, contract drift; web typecheck, lint, tests; e2e with a virtual authenticator.

## Rejected alternatives

- **Docker only.** ops02 would need Docker for one service.
- **One image with Caddy inside.** Two processes in one container.

## Consequences

- Two install paths to document and test in milestone 05.
- The web UI is served from a directory (`APEXSSL_WEB_DIR`), as in holocron, not embedded.

## Affected contracts

[Technical briefing release](../technical-briefing.md#release).
