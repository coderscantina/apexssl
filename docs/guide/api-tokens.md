# API tokens

A token lets a script read or change one project's domains and rules without a passkey. It belongs to one project and acts with one role, editor or viewer. It never reaches instance settings, users or other projects.

## Create one

Project owners manage tokens under **Settings**, **API tokens**. Choose **Create a token**, give it a name that says where it is used, and pick what it can do:

- **Viewer** reads the project's domains, rules and stats.
- **Editor** also changes rules and the domains' targets.

ApexSSL shows the token once. Store it where the script reads it. Create one token per script, so you can revoke them one by one. The list shows when each token was last used, and revoking one deletes it at once.

## Use it

Send the token in the `Authorization` header. It uses the same JSON API as the UI, described in the [API contract](../contracts/api.md).

```bash
export APEXSSL_TOKEN=apx_...
api=https://redirects.example.com/api/v1

# The project's domains, with their ids.
curl -fsS -H "Authorization: Bearer $APEXSSL_TOKEN" "$api/domains"

# A domain's rules as CSV.
curl -fsS -H "Authorization: Bearer $APEXSSL_TOKEN" "$api/domains/<domain_id>/rules.csv" > rules.csv

# Replace them from the edited file. ?dry_run=true reports the changes without saving them.
curl -fsS -X PUT -H "Authorization: Bearer $APEXSSL_TOKEN" -H 'Content-Type: text/csv' \
  --data-binary @rules.csv "$api/domains/<domain_id>/rules?dry_run=true"
```

A rule change is live before the call answers.

Lists answer in pages of up to 100 items, with `next_cursor` for the next page. Calls that only a signed-in person may make, such as creating tokens or inviting people, answer a token with 403 `forbidden`.
