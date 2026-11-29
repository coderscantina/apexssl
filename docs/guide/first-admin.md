# First admin

A fresh install has no account. The first admin signs up through an invite link made on the host, and registers a passkey with it.

With systemd:

```bash
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl invite --admin'
```

With compose:

```bash
docker compose exec apexssl apexssl invite --admin
```

The command prints the link, for example `https://redirects.example.com/invite#...`. It works once, within 7 days (`APEXSSL_INVITE_TTL_DAYS`). Open it in the browser you want to sign in with, enter your name and email, and register a passkey.

Everyone else joins through invite links made in the UI: an admin invites other admins under **Settings**, **Users**, and a project owner invites people to a project under **Members**. Admins create projects under **Settings**, **Projects**.

## Lost passkeys

When someone lost every passkey, an admin issues a recovery link under **Settings**, **Users**. When no admin can sign in any more, make one on the host. It replaces their earlier unused recovery link and works once, within 24 hours (`APEXSSL_RECOVERY_TTL_HOURS`).

With systemd, then with compose:

```bash
sudo -u apexssl sh -c 'set -a; . /etc/apexssl/apexssl.env; exec apexssl recover person@example.com'
docker compose exec apexssl apexssl recover person@example.com
```

Next: [onboard a domain](domains.md).
