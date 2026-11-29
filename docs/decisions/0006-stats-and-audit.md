# 0006: Daily counters for 13 months, and a project audit log

Status: Adopted by Mike on 2026-11-29

## Problem

Operators need to know which redirects still get traffic, which old paths have no rule, and who changed what once clients edit their own rules.

## Constraints

- No personal data: no IPs, user agents or referrers.
- The redirect path must not wait on a database write.

## Choice

- Counters per rule per day, per domain per day (with the default target counted separately), and per unmatched normalized path per domain per day. Kept for 13 months, pruned daily.
- In memory, counters are atomics on the snapshot's rules. A flusher writes them in one transaction every 5 seconds and on shutdown. A crash loses at most those seconds.
- Unmatched paths are capped at 1,000 distinct paths per domain per day; beyond that only the total counts, so scanners cannot grow the table.
- The audit log records actor (user or token), time, action, target and a JSON before and after for every write. Kept as long as the project exists. Owners and admins read it.

## Rejected alternatives

- **Counters kept forever.** Small, but grows without bound and nobody asked for it.
- **Full request log.** Personal data and far more storage.

## Consequences

- Stats are approximate by up to one flush interval after a crash. The UI does not claim exactness.
- Bulk rule replaces (CSV, CI) write one audit entry with a summary diff, not one per rule.

## Affected contracts

[Redirect rules, hits](../contracts/redirect-rules.md#hits), [access](../contracts/access.md).
