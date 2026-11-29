# 0004: A domain belongs to one project, DNS proves control, TXT moves it

Status: Adopted by Mike on 2026-11-29

## Problem

Project owners add domains themselves. The instance must not issue certificates for domains nobody controls, and one project must not be able to take over another project's domain.

## Constraints

- Onboarding should feel like Vercel: show the records, check live, done.
- A domain that already points at the instance may be claimed by the wrong project.

## Choice

- A domain name (with its `www`) exists once per instance.
- Adding a free domain needs only DNS pointing at the instance. The wizard shows the expected records and rechecks them (see the [domain lifecycle contract](../contracts/domain-lifecycle.md)).
- Adding a domain another project holds starts a transfer: the new project gets a TXT record `_apexssl.<domain>` with a token. When it resolves, the domain moves with its rules, and both projects' audit logs record it. The old project's owners see the pending transfer.
- Admins can move a domain directly.

## Rejected alternatives

- **TXT for every domain.** One extra step for every client, for a risk only transfers carry.
- **DNS only, admins settle conflicts.** Makes the admin a bottleneck on a public product.
- **Only admins add domains.** Clients could not onboard themselves.

## Consequences

- The lifecycle has a `pending_transfer` state and the UI a transfer flow.
- A domain's history spans projects; the audit log keeps both sides.

## Affected contracts

[Domain lifecycle](../contracts/domain-lifecycle.md), [access](../contracts/access.md).
