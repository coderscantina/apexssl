# Importing from nginx

`apexssl import nginx` reads the `*.conf` server blocks of an nginx redirect directory, and the files they include, and saves each domain with its default target and rules into one project. A new domain is added waiting for DNS, a domain the project already holds gets its default and rules replaced. Running it again changes nothing.

Create the project first, as an admin under **Settings**, **Projects**. The command takes the project by name or id.

## Look first

`--dry-run` prints what would change and writes nothing. It ends with a line like `3 new, 0 changed, 0 unchanged, 1 refused: dry run, nothing written` and exits with 1 when a domain was refused, with the reason above.

With systemd:

```bash
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl import nginx /etc/nginx/conf.d/redirects --project Clients --dry-run'
```

The `apexssl` user has to be able to read the directory. With compose, mount it into a one-off container:

```bash
docker compose run --rm -v /etc/nginx/conf.d/redirects:/import:ro apexssl \
  import nginx /import --project Clients --dry-run
```

## Import

Run the same command without `--dry-run`. A running `apexssl serve` picks up the result after its next start, so restart it:

```bash
sudo systemctl restart apexssl     # systemd
docker compose restart apexssl     # compose
```

The imported domains wait for DNS like any new domain. Those whose DNS already points at this host pass their first check and get their certificates.

## Rules from CSV

For other sources, the domain's **Rules** page imports a CSV file. `apexssl export example.com` prints a domain's default and rules in the same format, and `--out <file>` writes them to a file.
