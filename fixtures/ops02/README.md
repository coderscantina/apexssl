# ops02 fixture

The nginx redirect config of the host ops02 and what that host answered. It is the source for `apexssl import nginx` tests, and the engine, the importer and the milestone 05 cutover test against it.

Captured 2026-11-29 from nginx 1.24.0 (Ubuntu), read-only.

## Config

`redirects/` is a copy of `ops02:/etc/nginx/conf.d/redirects/`, checked against the host with SHA-256 after copying:

```sh
ssh ops02 'tar -C /etc/nginx/conf.d/redirects -cf - .' | tar -C fixtures/ops02/redirects -xf -
```

The certificate paths in the files point to `/etc/letsencrypt`. Nothing from that directory is here.

Two things that affect behaviour live outside this directory and are not copied:

- `/etc/nginx/nginx.conf` includes `conf.d/redirects/*.conf`.
- `/etc/nginx/sites-enabled/default` defines `limit_req_zone ... zone=redirect_limit:10m rate=10r/s` and the port 80 default server, which answers unknown hosts with `return 444`. It has no 443 default server.

## Expectations

`expectations.csv` has the columns `url,status,location`. It has 4,082 rows, and all of them answered 301. There were no timeouts, 444s or rate limit refusals.

Each row came from this command, run from a developer machine against the live host (curl 8.7.1):

```sh
curl -s -g -o /dev/null -w '%{http_code}\n%header{location}' --max-time 10 "$url"
```

A temporary script, since deleted, started one request every 150 ms (under 6.7 per second).

`location` is the raw `Location` header (`%header{location}`). `%{redirect_url}` is not used because it drops a trailing empty `?`: the 8 fahrzeuge.motormobil.at rows without a query answer `.../lagernde-fahrzeuge/?`. Those were the only rows where the two values differed.

`url` is what curl was given. Map entries with non-ASCII characters appear twice: as listed in the map (curl sent the raw UTF-8 bytes) and percent-encoded with uppercase hex, as browsers send them. A test must send or parse both forms without changing them first.

### What is covered

Hosts are the apex for the five certbot domains, and apex and `www` for the four schlafteq domains, each over http and https. For every one of those combinations:

- `/`, `/` with a query, and the unknown path `/apexssl-fixture-unknown` (plain, trailing slash, query, both, and with `/deeper/page.html`).
- On schlafteq.ch and slaapteq.nl, every map entry as listed, plus the percent-encoded form of non-ASCII entries.
- For every 20th map entry and the first two non-ASCII entries (encoded form) of each map: trailing slash, query, and both.

The query is `?utm_source=fixture&q=a%20b`.

| Domain | Rows |
| --- | --- |
| schlafteq.ch (675 map entries, 28 non-ASCII) | 3,256 |
| slaapteq.nl (138 map entries, 4 non-ASCII) | 700 |
| schlafteq.at | 28 |
| schlafteq.de | 28 |
| coderscantina.com | 14 |
| ravnmail.com | 14 |
| rockhouse.at | 14 |
| schmidtauto.at | 14 |
| fahrzeuge.motormobil.at | 14 |

somniteq.ch was removed from ops02 on 2026-11-28 and is not part of the fixture. `www` of the five certbot domains is not served by ops02.

## Where the live host differs from the redirect contract

These are recorded as ops02 answers them. They need a decision on the contract or the importer before the fixture can gate the engine.

### Visible in expectations.csv

The comparison assumed the obvious import: one domain record per host, map entries as exact rules, `$request_uri` as a keep-path and keep-query default, `$args` as keep-query.

1. **http on four certbot domains takes two hops.** coderscantina.com, ravnmail.com, rockhouse.at and schmidtauto.at answer `http://<host>/x` with `https://<host>/x`. The contract goes straight to `https://www.<host>/x`. This affects all 7 http rows of each domain (28 rows). fahrzeuge.motormobil.at takes one hop on http already.
2. **`$request_uri` keeps the trailing slash.** On https, the same four domains answer `/p/` with `.../p/`. Contract normalization removes the slash from a keep-path default. This affects the 2 trailing-slash https rows of each domain (8 rows).
3. **fahrzeuge's `?`.** nginx sends `.../lagernde-fahrzeuge/?$args`: `.../?` without a query and `.../?a=1` with one. If the importer keeps the `?` in `default_target`, the contract gives `.../?&a=1` for a query (6 rows). If it drops the `?`, the 8 rows without a query differ.
4. **Non-ASCII map keys.** nginx matches the decoded path, so the raw and the percent-encoded request both hit `/schlafexperte/düsseldorf`. The contract neither decodes non-ASCII sequences nor encodes raw bytes, so one stored form can only match one of the two request forms. Both forms of all 32 non-ASCII keys are in the CSV.

### Not in expectations.csv

Found with single requests on 2026-11-29. The CSV has no rows for them.

| Request | Live answer | Contract |
| --- | --- | --- |
| `https://schlafteq.ch/Schlafexperte/WIEN` | `.../de-ch/standorte/wien`: map keys match without regard to case | Case-sensitive, so the default `.../de-ch`. The contract's "case-sensitive, like nginx" does not hold for `map` string keys |
| `https://slaapteq.nl/MATRAS-OP-MAAT`, `https://slaapteq.nl/RUGKLACHTEN-MATRAS/` | The lowercase entry's target | The default |
| `https://schlafteq.ch/schlafexperte/D%C3%9CSSELDORF`, `https://slaapteq.nl/schlafqualit%C3%84t-blog` | The default: only ASCII letters are folded | The default |
| `https://schlafteq.ch/schlafexperte%2Fwien` | `.../standorte/wien`: `%2F` is decoded | `%2F` stays encoded, so the default |
| `https://schlafteq.ch/schlafexperte//wien` | `.../standorte/wien`: slashes are merged | Silent |
| `https://schlafteq.ch/./schlafexperte/x/%2E%2E/wien` (curl `--path-as-is`) | `.../standorte/wien`: dot segments are resolved | Silent |
| `https://schlafteq.ch/schlafexperte/d%c3%bcsseldorf` | `.../standorte/duesseldorf` | Silent on hex case |
| `https://coderscantina.com/%7Ea/%c3%bc//` (curl `--path-as-is`) | `https://www.coderscantina.com/%7Ea/%c3%bc//`: path unchanged | `.../~a/%c3%bc` |
| `https://coderscantina.com/x?` | `https://www.coderscantina.com/x?`: the empty `?` stays | Silent |
| `https://schlafteq.ch/home?` | No `?` in `Location` (`$is_args` is empty) | Silent |
| Unknown host over https (`curl -k --resolve nope.example:443:<ip>`) | 301 to `https://www.coderscantina.com/<path>` after a certificate mismatch: that vhost is the implicit 443 default | Connection closed |
| Unknown host over http | Connection closed (444) | Connection closed |

Also seen, outside the contract's matching rules:

- The https vhosts of the five certbot domains add `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff` and `X-XSS-Protection: 1; mode=block`. The contract names no response headers.
- `/.well-known/acme-challenge/<missing file>` on schlafteq.ch answers 404 over http and https. The contract leaves this path to Caddy.
