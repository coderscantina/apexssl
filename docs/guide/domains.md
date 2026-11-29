# Onboarding a domain

A domain goes from added to serving in three steps, and the domain's page shows each one: add it, point its DNS here, get the certificate. Adding a domain needs the owner role in its project.

## Confirm the server's address once

DNS records point at this server's public IPv4 address. The first time an admin opens a domain's page, ApexSSL shows the address it detected and asks to confirm it. Until then, other users see a note that an admin has to confirm it.

## 1. Add the domain

Open **Domains** and choose **Add a domain**. Enter:

- the domain, for example `example.com`
- where its visitors go, for example `https://www.example.com/`
- the project it belongs to
- whether it also answers for `www.example.com`

Links without a rule go to the target. Rules for single links come afterwards, on the domain's **Rules** page.

If another project already holds the domain, ApexSSL offers a transfer instead: the domain moves to your project with its rules once you add the TXT record it shows.

## 2. Point DNS here

The page lists the records to add, change or remove where the domain's DNS is managed, usually at the company it was bought from:

| Name | Type | Value |
| --- | --- | --- |
| `example.com` | A | this server's IPv4 address |
| `www.example.com` | CNAME | `example.com`, when the domain answers for `www` |

An AAAA record on the domain has to go unless it points at this server too. **Copy as a message** puts the steps into a text for whoever manages the DNS.

ApexSSL checks the records on its own through public resolvers, every 30 seconds for the first 10 minutes, then less often. **Check now** runs a check at once. DNS changes can take a while to reach every resolver.

## 3. Get the certificate

Once the records are right, the domain shows "Issuing certificate", and ApexSSL makes Caddy get the certificate right away instead of on the first visit. It usually takes under a minute. Then the domain shows a check, and its redirects answer over http and https.

If it shows "Certificate failed", the page says why when Caddy logged a reason, for example a CAA record or a rate limit, with Caddy's message below it. Caddy sends these errors to ApexSSL on `127.0.0.1:8083`, set up by the shipped Caddyfile. The full log is under `tls.obtain` and `tls.renew`:

```bash
journalctl -u caddy | grep -E 'tls\.(obtain|renew)'     # systemd
docker compose logs caddy | grep -E 'tls\.(obtain|renew)'   # compose
```

Common causes are a firewall that blocks port 80 or 443, a CAA record that names another certificate authority, and Let's Encrypt's rate limits. Fix the cause and choose **Check now**.

## Trying it

The domain's **Rules** page has **Try a link**: enter any URL of the domain and it shows which rule answers and where the visitor goes, before you change DNS. From outside:

```bash
curl -sI http://example.com/some/path
```
