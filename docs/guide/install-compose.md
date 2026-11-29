# Install with Docker compose

The compose file runs the official Caddy image and the ApexSSL image. The `apexssl` container joins Caddy's network namespace, so Caddy reaches ApexSSL on `127.0.0.1`, including the certificate errors it sends to port 8083, and ApexSSL checks certificates against Caddy on `127.0.0.1:443`, the same as on a single host.

Before you start:

- Docker with the compose plugin.
- Ports 80 and 443 are free. Stop and disable anything that holds them, such as nginx.
- The admin host name, `redirects.example.com` below, has an A record (and an AAAA record if the host has IPv6) pointing at this host.

## 1. Download the compose file and the Caddyfile

```bash
mkdir apexssl && cd apexssl
base=https://github.com/coderscantina/apexssl/releases/latest/download
curl -fsSLO "$base/compose.yml"
curl -fsSLO "$base/Caddyfile"
```

## 2. Set the admin URL

Compose reads `.env` in the same directory:

```bash
echo 'APEXSSL_PUBLIC_URL=https://redirects.example.com' > .env
```

Passkeys are bound to this host name, so changing it later means every user registers a new passkey.

The file also takes these, all optional:

| Variable | Default | Use |
| --- | --- | --- |
| `APEXSSL_IMAGE` | `ghcr.io/coderscantina/apexssl:latest` | Pin a release, e.g. `ghcr.io/coderscantina/apexssl:26.11.29` |
| `APEXSSL_HTTP_PORT`, `APEXSSL_HTTPS_PORT` | `80`, `443` | Host ports, for a test setup only. Certificates need 80 and 443 |
| `APEXSSL_LOG` | `info,sqlx=warn` | Log filter |

The other `apexssl serve` settings can go into the `environment` of the `apexssl` service, see `docker compose run --rm apexssl serve --help`.

## 3. Start

```bash
docker compose up -d
docker compose ps
```

Caddy gets the admin UI's certificate within a minute. Then this answers with the version:

```bash
curl -fsS https://redirects.example.com/health
```

If it doesn't, read the logs with `docker compose logs apexssl caddy`.

## Running commands

`apexssl` is the image's entrypoint and reads the container's settings:

```bash
docker compose exec apexssl apexssl --help
```

Next: [create the first admin](first-admin.md).
