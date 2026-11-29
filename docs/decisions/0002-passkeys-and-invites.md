# 0002: Passkeys only, with invite and recovery links

Status: Adopted by Mike on 2026-11-29

## Problem

Clients sign in to manage their own redirects. The product is public, so it needs secure sign-in without depending on an email service or an identity provider.

## Constraints

- No passwords to store, reset or leak.
- No email delivery and no external auth dependency.
- A user who loses every passkey must be able to get back in without the database being edited.

## Choice

- Sign-in uses WebAuthn passkeys through `webauthn-rs`, discoverable credentials, user verification required. A user can register several passkeys and name and remove them. The last passkey cannot be removed.
- New users join only through an invite link (see the [access contract](../contracts/access.md#invites)). The first admin comes from `apexssl invite --admin`, which prints a link on the host.
- A user who lost every passkey gets a recovery link from an admin in the UI, or from `apexssl recover <user>` on the host. Opening it registers a new passkey. Recovery links work once and expire after 24 hours.
- Sessions are opaque tokens in an HttpOnly, Secure, SameSite=Lax cookie, copied from holocron.

## Rejected alternatives

- **Password plus TOTP**, as in holocron. More to build and more to leak.
- **Email recovery links.** Needs SMTP configuration in every install.
- **OIDC or GitLab login.** Ties a public product to one identity provider.

## Consequences

- WebAuthn needs a stable relying party ID: the admin hostname is fixed at install (`APEXSSL_PUBLIC_URL`). Changing it invalidates every passkey, and the guide says so.
- Browsers without passkey support cannot sign in. That is accepted.
- E2E tests need a virtual authenticator (Playwright's CDP WebAuthn domain).

## Affected contracts

[Access](../contracts/access.md), [technical briefing security](../technical-briefing.md#security-and-privacy).
