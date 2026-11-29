# Upgrading

A new release starts on the old database: ApexSSL applies its migrations when it starts. Read the release notes on [GitHub](https://github.com/coderscantina/apexssl/releases) first, they say when the Caddyfile, the systemd unit or the compose file changed. Take a [backup](backup.md) before every upgrade, since a migrated database doesn't go back to an older release.

## With systemd

Download the release as in [the install](install-systemd.md#2-download-apexssl), then in that directory:

```bash
sudo tar -xzf "apexssl-linux-$arch.tar.gz" --no-same-owner -C /usr/local/bin apexssl
sudo rm -rf /usr/local/share/apexssl/web
sudo install -d /usr/local/share/apexssl/web
sudo tar -xzf apexssl-web.tar.gz --no-same-owner -C /usr/local/share/apexssl/web
sudo systemctl restart apexssl
curl -fsS https://redirects.example.com/health
```

The web directory is replaced, not unpacked over, so old files don't pile up. If the release notes say the unit or the Caddyfile changed, install them as in the install guide and run `sudo systemctl daemon-reload` and `sudo systemctl reload caddy`.

To go back, install the older release's files and restore the backup you took before.

## With compose

With `APEXSSL_IMAGE` unset, compose runs `latest`:

```bash
docker compose pull
docker compose up -d
curl -fsS https://redirects.example.com/health
```

With a pinned release, set the new tag in `.env` first, for example `APEXSSL_IMAGE=ghcr.io/coderscantina/apexssl:26.12.3`. If the release notes say `compose.yml` or the Caddyfile changed, download them again before `up -d`.
