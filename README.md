<div align="center">

<img alt="" src="apps/web/public/favicon.svg" width="88">

# ApexSSL

**Self-hosted redirect manager for apex domains.**

Point a domain at your server, and ApexSSL gets it a certificate and sends every visitor to the right URL in one hop. Your clients manage their own redirects in a web UI, you stop editing nginx configs and certbot runs. Caddy handles TLS, one Rust binary and one SQLite file handle the rest.

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/coderscantina/apexssl/actions/workflows/ci.yml/badge.svg)](https://github.com/coderscantina/apexssl/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/coderscantina/apexssl?include_prereleases)](https://github.com/coderscantina/apexssl/releases)

[Install](docs/guide/README.md) · [Features](#features) · [Development](#development) · [Changelog](CHANGELOG.md)

<img alt="The rules of a domain in ApexSSL, with a link tester above a grid of rules" src="docs/evidence/m04/redirect-grid-dark-1440.png">

</div>

## What it does

You add a domain in the admin UI, and it shows the DNS records to set and checks them until they are right. Once DNS points at your server, Caddy gets a certificate on demand, but only for domains ApexSSL knows, so nobody can make your server request certificates for names it doesn't hold. Every request then gets one redirect straight to its final URL, from a rule set held in memory.

<img alt="Adding a domain in ApexSSL, adding a rule for a single link and one for a whole section, then trying a link" src="docs/media/demo.gif">

## Install

Two ways, both in the [guide](docs/guide/README.md):

- [Binary with systemd](docs/guide/install-systemd.md): static Linux binaries for amd64 and arm64 and Caddy from its official packages. Fits a 1 GB host.
- [Docker compose](docs/guide/install-compose.md): the `ghcr.io/coderscantina/apexssl` image beside the official Caddy image.

## Features

- **Redirect rules.** A default target per domain, exact paths, whole sections by prefix, and regex patterns with captures. Each rule keeps or drops the path and query and answers with 301, 302, 307 or 308.
- **One hop.** http and https, apex and `www`, all answered with the final URL. Unknown hosts get their connection closed.
- **Domain onboarding.** The UI lists the records to set, rechecks DNS on its own and follows the certificate until it is in. A TXT record moves a domain between projects.
- **Projects and roles.** Owners, editors and viewers per project, plus instance admins. Clients only see their own projects.
- **Passkeys only.** No passwords. People join through invite links and get back in with recovery links.
- **API tokens.** One project, one role, the same JSON API the UI uses.
- **Link tester, stats and activity.** See which rule a URL hits, daily hits per rule and domain, the links that have no rule, and who changed what.
- **Imports.** Rules from CSV, and `apexssl import nginx` for existing nginx redirect configs.

## Development

You need Rust 1.100 or newer and Bun 1.4 or newer.

```bash
export APEXSSL_PUBLIC_URL=http://localhost:5173 APEXSSL_ALLOW_HTTP_LOCALHOST=true
cargo run -p apexssl-server --bin apexssl -- invite --admin   # prints the first admin's link
cargo run -p apexssl-server --bin apexssl -- serve
cd apps/web && bun install && bun run dev
```

Open the printed link on `http://localhost:5173` to register a passkey. [CONTRIBUTING.md](CONTRIBUTING.md) has the checks CI runs, and [docs/README.md](docs/README.md) the contracts and decisions behind the code.

## Community

- [GitHub Discussions](https://github.com/coderscantina/apexssl/discussions) for questions and ideas
- [GitHub Issues](https://github.com/coderscantina/apexssl/issues/new/choose) for bugs and feature requests

Please report vulnerabilities privately, as described in the [security policy](SECURITY.md).

## License

ApexSSL is licensed under the [MIT license](LICENSE).

## Acknowledgements

- [Caddy](https://caddyserver.com), which gets and renews every certificate
- The people behind the Rust and Vue libraries ApexSSL is built on

---

<div align="center">
  <p>Maintained by <a href="https://github.com/badmike">badmike</a> at Coder's Cantina</p>
</div>
