# Milestone 05 evidence: release and ops02 cutover

In progress. Items 1 to 6 are done; the targets on ops02 (7) are next.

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

## ops02 cutover

2026-11-29, release 26.11.29.3 (`ea4edcd`), Caddy 2.11.9, ops02 (STARDUST1-S, 1 vCPU, 1 GB, Ubuntu 24.04.5, amd64), following [the runbook](../operations/ops02-cutover.md). Checks ran with `scripts/ops02-check.sh` (curl 8.7.1 from a developer machine, one request every 150 ms) against `fixtures/ops02/expectations.csv`, 4,082 rows.

| Step | Result |
| --- | --- |
| Before: nginx, from outside | 4,082 as recorded, 0 failed. The check script agrees with the fixture capture |
| Admin host | `redirects.coderscantina.com`, CNAME to `ops02.coderscantina.com` at Namecheap, served by a temporary nginx vhost until the cutover |
| Import, 6 files into 4 projects | 9 new domains, 675 rules on schlafteq.ch, 138 on slaapteq.nl, 0 refused |
| Fixture against `127.0.0.1:8081` on the host | 4,046 as recorded, 28 in one hop, 8 without a bare `?`, 0 failed |
| Address confirmed in the UI | All 9 domains `active` within a second (the certificate check saw nginx's certbot certificates on 127.0.0.1:443) |
| Cutover at 15:43:38 UTC | nginx stopped, Caddy started in about a second. First https request per host took 5 to 10 s while Caddy got its certificate, Let's Encrypt YE2 for all 14 names |
| After: ApexSSL, from outside | 4,046 as recorded, 28 in one hop, 8 without a bare `?`, 0 failed |
| Unknown host | https: TLS alert internal error; http: connection closed; `/.well-known/acme-challenge/x`: 404 |
| Rollback rehearsal, 16:03:34 | Caddy stopped, nginx answering 2 s later. The fixture ran against nginx until 16:14:03, when Mike needed the admin UI back and Caddy took over again. 4,081 rows as recorded, 1 connection refused during that switch. A follow-up check of the 70 certbot-domain rows on Caddy: 34 as recorded, 28 in one hop, 8 without a bare `?`, 0 failed |
| Memory after cutover | apexssl 15 MB, Caddy 55 MB resident, about 600 MB available |

nginx and certbot.timer are disabled. The earliest certbot certificate (fahrzeuge.motormobil.at) expires 2026-12-29, so the rollback works over https until then.

### Found

- `apexssl import nginx <file>` with a bare file name fails with "cannot make an empty path absolute". Absolute paths work.
- The runbook's first vhost used `http2 on`, which nginx 1.24 doesn't know. `nginx -t` caught it and the running nginx kept its config.
- Confirming the address is on the domain page only. Opening the domain list doesn't offer it, and until it is confirmed every domain waits in `pending_dns` and Caddy would get no certificates.
- The admin UI is offline while a rollback is in place, because only Caddy serves it.
- Bots requested the admin host's sign-in page minutes after its certificate reached the CT logs.

## Not verified yet

- The targets on ops02 (item 7). `apexssl-bench` always builds the 1,000,000-rule data set, which used 470 to 620 MB on the developer machine, too close to the 600 MB free on ops02 with no swap to run next to the live services.
- IPv6 from outside: the developer machine had no IPv6 route. Caddy listens on `[::]` and `redirects.coderscantina.com` has an AAAA through its CNAME.
