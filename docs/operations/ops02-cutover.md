# ops02 cutover

Replaces nginx on ops02 with Caddy and ApexSSL in place, per [0008](../decisions/0008-ops02-cutover.md). DNS stays as it is: all 9 domains already point at 51.15.233.237. Every step on the host is a write and needs Mike's yes at the time.

The admin UI runs at `https://$ADMIN`, the host name in `APEXSSL_PUBLIC_URL`. Passkeys are bound to it.

## Why the order matters

Importing needs a project, a project needs an admin, and the admin registers a passkey in the browser over https. nginx holds 80 and 443 until the cutover, so before it nginx serves the admin UI for a few minutes from a temporary vhost with its own certbot certificate. Caddy takes over that name at the cutover and gets its own certificate.

## 1. Install next to nginx

Caddy's package starts Caddy right away, which fails while nginx holds port 80. Mask it first, so nothing tries to bind:

```bash
systemctl mask caddy
```

Then guide steps 1 to 4 of [install with systemd](../guide/install-systemd.md), with `APEXSSL_PUBLIC_URL=https://$ADMIN`, and install the unit, the drop-in and the Caddyfile from step 5 without starting Caddy:

```bash
install -m 0644 apexssl.service /etc/systemd/system/apexssl.service
install -D -m 0644 caddy-apexssl.conf /etc/systemd/system/caddy.service.d/apexssl.conf
install -m 0644 Caddyfile /etc/caddy/Caddyfile
systemctl daemon-reload
systemctl enable --now apexssl
```

`apexssl` listens on 127.0.0.1 only (8080 to 8083). Its certificate check asks 127.0.0.1:443, which is nginx until the cutover. nginx presents the certbot certificates, so imported domains show as active before Caddy has its own.

## 2. Temporary admin vhost on nginx

```bash
certbot certonly --nginx -d $ADMIN
cat > /etc/nginx/conf.d/apexssl-admin.conf <<EOF
server {
    listen 443 ssl;
    listen [::]:443 ssl;
    server_name $ADMIN;
    ssl_certificate /etc/letsencrypt/live/$ADMIN/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/$ADMIN/privkey.pem;
    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host \$host;
    }
}
EOF
nginx -t && systemctl reload nginx
curl -fsS https://$ADMIN/health
```

The file sits in `conf.d/`, not in `conf.d/redirects/`, so the import doesn't see it. nginx 1.24 has no `http2` directive, so the vhost leaves it out.

## 3. First admin and projects

```bash
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl invite --admin'
```

Mike opens the link, registers a passkey and creates the projects under **Settings**, **Projects**. There is no command for projects. Moving a domain between projects later needs a TXT record, so the split is settled before the import:

| Project | nginx file | Domains |
| --- | --- | --- |
| Coders Cantina | `coderscantina.com.conf`, `ravnmail.com.conf` | coderscantina.com, ravnmail.com |
| Schlafteq | `schlafteq.conf` | schlafteq.ch, schlafteq.at, schlafteq.de, slaapteq.nl, each with `www` |
| Rockhouse | `rockhouse.at.conf` | rockhouse.at |
| Autohaus Digital | `schmidtauto.at.conf`, `fahrzeuge.motormobil.at.conf` | schmidtauto.at, fahrzeuge.motormobil.at |

## 4. Import and check against apexssl

One import per file. Release 26.11.29.3 failed on a bare file name ("cannot make an empty path absolute"), so the commands use absolute paths; later releases take either. Dry run first, then without `--dry-run`:

```bash
imp() { sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl import nginx "$0" --project "$1" --dry-run' "$@"; }
R=/etc/nginx/conf.d/redirects
imp $R/coderscantina.com.conf "Coders Cantina"
imp $R/ravnmail.com.conf "Coders Cantina"
imp $R/schlafteq.conf Schlafteq
imp $R/rockhouse.at.conf Rockhouse
imp $R/schmidtauto.at.conf "Autohaus Digital"
imp $R/fahrzeuge.motormobil.at.conf "Autohaus Digital"
systemctl restart apexssl
```

Expect 9 new domains, 675 rules on schlafteq.ch, 138 on slaapteq.nl, 0 refused. The "include skipped" notes for `options-ssl-nginx.conf` are expected. Then run the fixture against the redirect listener, on the host, with the script and the CSV copied to `/root`:

```bash
bash /root/ops02-check.sh --csv /root/ops02-expectations.csv --local 127.0.0.1:8081 --delay 0
```

It has to end with 0 failed. Rows "in one hop" and "without a bare ?" are the intended differences: 4046, 28 and 8.

## 5. Confirm the address

An admin opens a domain's page (not the list) and chooses "Use 51.15.233.237". Until then every domain stays in `pending_dns` and the ask endpoint answers 404, so Caddy would get no certificates. Check that it answers 200 for all 13 hosts:

```bash
curl -s -o /dev/null -w '%{http_code}\n' 'http://127.0.0.1:8082/internal/tls-allowed?domain=schlafteq.ch'
```

## 6. Cut over

```bash
mv /etc/nginx/conf.d/apexssl-admin.conf /root/apexssl-cutover/
systemctl stop nginx
systemctl unmask caddy
systemctl enable --now caddy
```

Redirects stop answering between stopping nginx and Caddy binding, about a second. Caddy then gets a certificate per host on its first https request, 5 to 10 seconds each on 2026-11-29. Make those requests at once instead of waiting for visitors:

```bash
for host in $ADMIN coderscantina.com ravnmail.com rockhouse.at schmidtauto.at fahrzeuge.motormobil.at \
  schlafteq.ch www.schlafteq.ch slaapteq.nl www.slaapteq.nl schlafteq.at www.schlafteq.at \
  schlafteq.de www.schlafteq.de; do
  curl -s -o /dev/null -w "$host %{http_code}\n" "https://$host/"
done
```

Then, from outside, every row against the live host:

```bash
scripts/ops02-check.sh
```

## Rollback

Seconds, and the certbot certificates are still on disk:

```bash
systemctl stop caddy
systemctl start nginx
```

Rehearse it once after the cutover: roll back, `scripts/ops02-check.sh` passes with every row as recorded, then cut over again with `systemctl stop nginx && systemctl start caddy`. The admin UI is offline while nginx serves, so tell its users first. A rollback after edits in the UI loses them, since nginx still has the config of the cutover.

## After the cutover

```bash
systemctl disable nginx certbot.timer
```

nginx and certbot stay installed and disabled until 30 days after the cutover, then:

```bash
apt purge nginx certbot python3-certbot-nginx
```

Keep `/etc/nginx` and `/etc/letsencrypt` in `/root/removed-<date>/` when purging.
