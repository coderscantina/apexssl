# Install with systemd

This installs Caddy from its official packages and the `apexssl` binary as a systemd service on Debian or Ubuntu. Other distributions work the same way once Caddy is installed, see [Caddy's install page](https://caddyserver.com/docs/install).

Before you start:

- Ports 80 and 443 are free. Stop and disable anything that holds them, such as nginx.
- The admin host name, `redirects.example.com` below, has an A record (and an AAAA record if the host has IPv6) pointing at this host.

## 1. Install Caddy

ApexSSL is tested with Caddy 2.11.9.

```bash
sudo apt install -y debian-keyring debian-archive-keyring apt-transport-https curl
curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/gpg.key' | sudo gpg --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt' | sudo tee /etc/apt/sources.list.d/caddy-stable.list
sudo chmod o+r /usr/share/keyrings/caddy-stable-archive-keyring.gpg /etc/apt/sources.list.d/caddy-stable.list
sudo apt update
sudo apt install caddy
```

The package creates the `caddy` user and the `caddy` service, and starts it with a placeholder Caddyfile.

## 2. Download ApexSSL

Every release carries the binary for amd64 and arm64, the web UI, the systemd unit, the Caddyfile, an example settings file and their checksums.

```bash
arch=$(dpkg --print-architecture)
base=https://github.com/coderscantina/apexssl/releases/latest/download
cd "$(mktemp -d)"
for file in "apexssl-linux-$arch.tar.gz" apexssl-web.tar.gz apexssl.service caddy-apexssl.conf \
  apexssl.env.example Caddyfile SHA256SUMS; do
  curl -fsSLO "$base/$file"
done
sha256sum --check --ignore-missing SHA256SUMS
```

Stay in this directory for the next steps.

## 3. Install the binary and the web UI

```bash
sudo tar -xzf "apexssl-linux-$arch.tar.gz" --no-same-owner -C /usr/local/bin apexssl
sudo install -d /usr/local/share/apexssl/web
sudo tar -xzf apexssl-web.tar.gz --no-same-owner -C /usr/local/share/apexssl/web
apexssl --version
```

## 4. Create the user and the settings

The service runs as its own user and keeps its database in `/var/lib/apexssl`.

```bash
sudo useradd --system --home-dir /var/lib/apexssl --shell /usr/sbin/nologin apexssl
sudo install -d -o apexssl -g apexssl -m 0750 /var/lib/apexssl
sudo install -d -m 0755 /etc/apexssl
sudo install -m 0640 -g apexssl apexssl.env.example /etc/apexssl/apexssl.env
sudoedit /etc/apexssl/apexssl.env
```

Set `APEXSSL_PUBLIC_URL` to the admin UI's address, for example `https://redirects.example.com`. Passkeys are bound to this host name, so changing it later means every user registers a new passkey. The other settings are explained in the file and can stay as they are.

## 5. Enable both services

The unit starts `apexssl serve`. The drop-in gives Caddy the same settings file, because the Caddyfile reads `APEXSSL_PUBLIC_URL` for the admin site. The Caddyfile also sends Caddy's certificate errors to `apexssl` on `127.0.0.1:8083`, so the domain page can say why a certificate failed. Caddy keeps running while `apexssl` is stopped.

```bash
sudo install -m 0644 apexssl.service /etc/systemd/system/apexssl.service
sudo install -D -m 0644 caddy-apexssl.conf /etc/systemd/system/caddy.service.d/apexssl.conf
sudo install -m 0644 Caddyfile /etc/caddy/Caddyfile
sudo systemctl daemon-reload
sudo systemctl enable --now apexssl
sudo systemctl restart caddy
```

Caddy gets the admin UI's certificate within a minute. Then this answers with the version:

```bash
curl -fsS https://redirects.example.com/health
```

If it doesn't, read the logs with `journalctl -u apexssl` and `journalctl -u caddy`.

## Running commands on the host

The `apexssl` commands read the same settings as the service and have to run as its user, so the database stays readable for the service. Load the settings file into the environment first:

```bash
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl --help'
```

Next: [create the first admin](first-admin.md).
