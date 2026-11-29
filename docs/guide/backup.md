# Backup and restore

Two things hold state:

- **ApexSSL's database**, `apexssl.sqlite` in the data directory: users, passkeys, projects, domains, rules, stats and activity. Losing it loses everything.
- **Caddy's data directory**: the certificates and the ACME account. Losing it is not fatal, Caddy gets new certificates, but with many domains that can run into Let's Encrypt's rate limits. Back it up too.

The database can be copied while ApexSSL runs. `apexssl backup <file>` writes a consistent, compact copy in one file and refuses to overwrite an existing one. Don't copy `apexssl.sqlite` with `cp` while the service runs: recent writes are still in `apexssl.sqlite-wal` beside it.

## With systemd

Install the SQLite shell once with `sudo apt install sqlite3`, which the restore needs. Then:

```bash
backup=apexssl-$(date +%F-%H%M).sqlite
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl backup "/var/lib/apexssl/$0"' "$backup"
sudo install -d -m 0700 /var/backups/apexssl
sudo mv "/var/lib/apexssl/$backup" /var/backups/apexssl/
sudo tar -czf "/var/backups/apexssl/caddy-$(date +%F-%H%M).tar.gz" -C /var/lib/caddy .local/share/caddy
```

Copy `/var/backups/apexssl` to another machine as well, and keep it as private as the host: it holds every account and project.

To restore, stop ApexSSL and load the backup into the database file. The backup has to be readable by the `apexssl` user:

```bash
sudo systemctl stop apexssl
sudo install -o apexssl -m 0600 /var/backups/apexssl/apexssl-2026-11-29-0300.sqlite /var/lib/apexssl/restore.sqlite
sudo -u apexssl sqlite3 /var/lib/apexssl/apexssl.sqlite ".restore /var/lib/apexssl/restore.sqlite"
sudo rm /var/lib/apexssl/restore.sqlite
sudo systemctl start apexssl
```

To restore Caddy's certificates:

```bash
sudo systemctl stop caddy
sudo tar -xzf /var/backups/apexssl/caddy-2026-11-29-0300.tar.gz -C /var/lib/caddy
sudo chown -R caddy:caddy /var/lib/caddy/.local
sudo systemctl start caddy
```

## With compose

The image carries the SQLite shell. Run these in the directory of `compose.yml`:

```bash
backup=apexssl-$(date +%F-%H%M).sqlite
docker compose exec apexssl apexssl backup "/tmp/$backup"
docker compose cp "apexssl:/tmp/$backup" .
docker compose exec apexssl rm "/tmp/$backup"
docker compose cp caddy:/data "./caddy-$(date +%F-%H%M)"
```

To restore the database, stop ApexSSL and load the backup in a one-off container. The file has to be readable by the container's user, uid 10001:

```bash
docker compose stop apexssl
chmod 0644 apexssl-2026-11-29-0300.sqlite
docker compose run --rm --no-deps -v "$PWD/apexssl-2026-11-29-0300.sqlite:/restore.sqlite:ro" \
  --entrypoint sqlite3 apexssl /data/apexssl.sqlite ".restore /restore.sqlite"
docker compose start apexssl
```

To restore Caddy's certificates, stop Caddy, copy the directory back and start it:

```bash
docker compose stop caddy
docker compose cp ./caddy-2026-11-29-0300/. caddy:/data
docker compose start caddy
```
