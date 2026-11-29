# Milestone 05 evidence: release and ops02 cutover

In progress. Items 1 to 5 are done; the ops02 cutover (6) and the targets on ops02 (7) are next.

## Release

The repository went public at https://github.com/coderscantina/apexssl on 2026-11-29.

| Tag | Outcome |
| --- | --- |
| `v26.11.29-908e2e5` | Build failed before publishing: the musl target was installed for `stable`, while `rust-toolchain.toml` pins 1.100.0. No GitHub release, no image tags. The tag stays. |
| `v26.11.29.2-06709e0` | Published: binaries for amd64 and arm64, web tarball, systemd unit, Caddyfile, compose file, checksums, multi-arch image. The first published release. |
| `v26.11.29.3-ea4edcd` | Published: fixes the address prompt the fresh-host test found (below). |

Before the release, CI's browser journey caught a domain page row that ran 6 px past a 390 px screen with DejaVu Sans, the Linux fallback font. Fixed; the overflow check now names the elements past the edge.

## Fresh-host install test

2026-11-29, a throwaway Scaleway DEV1-S (2 GB, amd64, Ubuntu 24.04.5) in fr-par-1, deleted after the test with its IP and volume. STARDUST1-S (1 GB, like ops02) was out of stock. Domain `b10cks.dev` with `www`, admin UI at `apexssl.b10cks.dev`, records set at Namecheap and put back to parking afterwards. The guide was followed as written; the browser steps ran in Chromium with a virtual passkey authenticator.

| Step | Time |
| --- | --- |
| Install Caddy (guide step 1), got 2.11.9 | 34 s |
| Download and check the release (step 2) | 4 s |
| Install binary, web UI, user and settings (steps 3, 4) | under 1 s, plus editing `APEXSSL_PUBLIC_URL` |
| Enable both services until `/health` answers with a Let's Encrypt certificate (step 5) | 7 s |
| First admin: `apexssl invite --admin`, register a passkey | about 1 s in the browser |
| Create a project, add `b10cks.dev` | about 2 s |
| Confirm the address until the domain shows Working | 11 s |
| Backup with `apexssl backup` and upgrade to 26.11.29.3 per `upgrading.md` | 7 s |

From outside, `http://b10cks.dev/`, `https://b10cks.dev/some/path`, `https://www.b10cks.dev/` and `http://www.b10cks.dev/x` each answered one 301 to the target. The certificate for `b10cks.dev` came from Let's Encrypt (YE2), valid until 2027-02-27. Caddy's error log reached `apexssl` on `127.0.0.1:8083`. Memory after the test: `apexssl` 13 MB, Caddy 55 MB resident.

### Found and fixed

- **Address prompt hidden when DNS already points here.** 26.11.29.2 showed no "confirm the server address" prompt once the domain's A records existed, and told the owner to delete them, because with no address confirmed an existing A record read as unexpected. Fixed in 26.11.29.3 and verified on the host after the upgrade: the page offered "Use 78.232.48.149".

### Found, not fixed

- `apexssl --version` and `/health` say `26.11.29-2` for release 26.11.29.2, the Cargo spelling of a second release on one day.
- The ghcr.io image is private, as new packages are; anonymous pulls fail, so the compose install does not work for strangers until the package is made public.
- The compose install was not tested on the host.

## Not verified yet

- The 1 GB memory budget on a 1 GB host: measured on ops02 in item 7.
- Rollback rehearsal and the ops02 fixture against the live host (item 6).
