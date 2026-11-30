# Status

Updated 2026-11-30. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main` on GitHub (`coderscantina/apexssl`, public): milestones 01 to 04 complete, 05 in progress. Latest release `v26.11.29.4-06f3e92` (bare file names in the nginx import, the shield logo, anonymized journeys and screenshots, README animation). CI green.
- `integration/first-release`: merged into `main` (local only, can be deleted).
- No task branches, no worktrees.

## Uncommitted work

- `scripts/readme-demo.sh` and `docs/media/demo.gif`: the README animation at 800 px, 10 fps, 64 colors, with repeated frames dropped. 1.8 MB, down from 4.6 MB. Recorded again on 2026-11-30 with the new mark.
- The new logo mark (round 3, C, from the website's logo ratings): `apps/web/src/components/app/AppMark.vue`, `apps/web/public/favicon.svg`, and a "Mark" rule in `docs/design.md`. Lint and typecheck pass.

## Running

- ops02 is live on ApexSSL since 2026-11-29 15:43 UTC, upgraded to 26.11.29.4 at 20:19 UTC (backup in `/var/backups/apexssl/*-2026-11-29-2019*`, release files in `/root/apexssl-26.11.29.4/`): `caddy.service` on 80 and 443, `apexssl.service` on 127.0.0.1:8080 to 8083, data in `/var/lib/apexssl`. Admin UI at https://redirects.coderscantina.com. nginx and certbot.timer are disabled; rollback per the runbook until 2026-12-29.
- Nothing runs locally.

## Waiting on Mike

- Make the ghcr.io package public (github.com/orgs/coderscantina/packages/container/apexssl/settings, Danger zone, Change visibility). GitHub has no API for it and the agent browser isn't signed in. Until then the compose install fails for anyone else.
- How to measure the targets on ops02 (item 7): recommend a `--max-rules` option for `apexssl-bench` and a 100,000-rule run on ops02, with the 1,000,000-rule run on a throwaway STARDUST1-S, since that data set needs about 600 MB, all the free memory ops02 has.

## Next

1. Milestone 05 item 7: the targets on ops02, see [the milestone](milestones/05-release-and-ops02-cutover.md) and the evidence's "Not verified yet".
2. Real client names remain in unit tests (`useAuditText.test.ts`, `search.test.ts`) and in `docs/design.md`; swap them for made-up ones like the journeys.
3. After 2026-12-29: purge nginx and certbot on ops02 per [the runbook](operations/ops02-cutover.md#after-the-cutover). That is a write on ops02, so it needs Mike's yes then.
