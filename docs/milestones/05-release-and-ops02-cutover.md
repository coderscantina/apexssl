# Milestone 05: Release and ops02 cutover

## Outcome

The first public release is on GitHub and ghcr.io, a stranger can install it from the guide on a fresh host, and ops02 serves all its redirects from ApexSSL with nginx disabled.

## Dependencies and ownership

Requires 02, 03 and 04. The integration role owns `release.sh`, `.github/`, `deploy/`, `Dockerfile`, `docs/guide/`, `docs/operations/` and the community files.

## Work

1. Packaging per [0007](../decisions/0007-distribution-and-release.md): static musl binaries for amd64 and arm64, web tarball, systemd unit, Caddyfile, Dockerfile, compose file in which the `apexssl` service shares Caddy's network namespace (the ask URL and the certificate check use `127.0.0.1`).
2. CI and release workflows, `release.sh` copied from holocron and adapted.
3. Community files in the house style (README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, issue forms, PR template, dependabot).
4. User guide in `docs/guide/`: install with systemd, install with compose, first admin, onboarding a domain, importing from nginx, API tokens, backup and restore, upgrading.
5. Fresh-host install test: a throwaway VM from the guide only, steps and timings recorded.
6. ops02 cutover per [0008](../decisions/0008-ops02-cutover.md), with a runbook in `docs/operations/ops02-cutover.md`. Every write on ops02 needs Mike's yes at the time.
7. Measure the [targets](../technical-briefing.md#targets) on ops02.

## Acceptance criteria

- A release tag produces binaries, the image and a GitHub release with the changelog.
- The fresh-host install from the guide reaches an active domain with a real certificate.
- On ops02 after cutover, every row of `fixtures/ops02/expectations.csv` passes against the live host.
- Rollback was rehearsed once (Caddy off, nginx on, fixture passes, back again).
- The targets hold on ops02, or the report names the miss and Mike decides.

## Evidence and handoff

Report in `docs/evidence/m05-release-and-ops02-cutover.md`. Update barkeep's inventory and Scaleway runbook for ops02 (in the barkeep repo).
