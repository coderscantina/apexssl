# ApexSSL guide

ApexSSL runs as two processes on one host: Caddy terminates TLS and gets certificates, and `apexssl` answers redirects and serves the admin UI. Pick one way to install them, then follow the rest in order.

## Install

- [Binary with systemd](install-systemd.md): the static binary and Caddy from its official packages. Fits a host with 1 GB of memory and no Docker.
- [Docker compose](install-compose.md): the ApexSSL image beside the official Caddy image.

Both need a Linux host with ports 80 and 443 free and reachable from the internet, and a DNS name for the admin UI, such as `redirects.example.com`, that points at the host.

## Use

1. [First admin](first-admin.md): create the first account with an invite link from the host.
2. [Onboarding a domain](domains.md): add a domain, set its DNS records, get the certificate.
3. [Importing from nginx](import-nginx.md): bring existing nginx redirect configs over.
4. [API tokens](api-tokens.md): let scripts read and change a project's rules.

## Operate

- [Backup and restore](backup.md): the SQLite database and Caddy's certificates.
- [Upgrading](upgrading.md): a new release, with a backup first.
