# Security policy

ApexSSL is a self-hosted redirect manager. One instance answers requests for every domain its projects hold, asks Caddy to get certificates for them, and keeps the accounts, passkeys, API tokens and access rules of the operators and clients who manage them. We treat certificate issuance, redirect targets, project isolation, authentication and release integrity as security-sensitive.

Releases use calendar versions, e.g. `v26.11.29-1a2b3c4`.

## Supported versions

Security fixes are guaranteed for the latest release. Older releases do not receive backported patches.

| Release | Status        |
| ------- | ------------- |
| Latest  | Supported     |
| Older   | Not supported |

## Reporting a vulnerability

**Do not open a public GitHub issue for an unpatched vulnerability.**

Report suspected security issues through one of these channels, in order of preference:

1. **GitHub Security Advisories**, using private reporting:
   [Submit a security advisory](../../security/advisories/new)

2. **Email** to `security@coderscantina.com`
   Subject line: `ApexSSL security report`

Please include as much of the following as possible:

- ApexSSL version (`apexssl --version`, release tag or commit SHA)
- Environment: binary with systemd, compose or source build, OS, and the Caddy version
- Affected component (redirect listener, ask endpoint, certificate check, admin API, sign-in, invites, tokens, import, etc.)
- Reproduction steps or proof of concept
- Impact summary: what data or access is at risk and for whom
- Your estimated CVSS 3.1 score (optional, we may adjust)

You don't need to request a CVE. We handle that as part of the advisory process.

## Response expectations

- Acknowledgement within **72 hours**.
- Status update within **14 calendar days** if a fix is not yet available.
- We coordinate public disclosure after a fix or mitigation is ready.
- Credit is given to reporters in the advisory and release notes, with your consent.

## Disclosure policy

Once a fix is prepared:

1. A patch release is issued.
2. Release notes say that a security issue was addressed.
3. Detailed disclosure is delayed by 2 to 8 weeks depending on severity, so operators can upgrade.
4. The GitHub Security Advisory and CVE (if applicable) are published after the waiting period.

Please contact us before any public disclosure.

## What we consider a security issue

- **Certificate issuance.** The ask endpoint allowing a certificate for a name that is not an `issuing`, `active` or `cert_failed` domain, or the internal listener being reachable from outside the host
- **Domain takeover.** Adding, moving or serving a domain another project holds without the TXT record or an admin's move
- **Redirect injection.** A request whose path, query or `Host` header makes the redirect listener answer with a target its rules do not produce, or with a header the rule did not set
- **Project isolation.** Reading or changing another project's domains, rules, stats, members, tokens or activity without a role there
- **Authorization flaws.** Privilege escalation between viewer, editor, owner and admin, or an API token acting beyond its project and role, or on user-only or admin calls
- **Authentication and sessions.** Passkey sign-in bypass, invite or recovery links working twice, after expiry or for another person, session fixation or theft, cross-site request forgery on API writes
- **Personal data.** Visitor IP addresses, user agents or query strings written to storage or logs, or invite and recovery tokens reaching a log line
- **Resource exhaustion.** Rules, patterns or requests that get past the documented limits and stall the redirect listener
- **Import.** `apexssl import nginx` reading or writing outside the given path, or running anything from the files it reads
- **Injection.** SQL or command injection, or script running in the admin UI from domain names, rules or project names
- **Release integrity.** Tampered binaries, images or artifacts, or supply chain issues in the build

## What usually does not qualify

- Cosmetic UI defects
- Performance issues without a plausible security impact
- `/health` answering without sign-in. It is public by design
- A project editor sending visitors of their own domains anywhere they like. That is what redirects do
- Misconfiguration by an operator that goes against the guide, such as exposing the internal listener or changing a listener address without changing the Caddyfile
