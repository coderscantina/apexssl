# Access fixture

Who gets which answer from the API, derived from the [access contract](../../docs/contracts/access.md) and the routes of the [API contract](../../docs/contracts/api.md). Milestone 03 runs every row as an API test. If the server disagrees with a row, check the contracts first and don't edit the row to match the server.

## Files

| File | Holds |
| --- | --- |
| `matrix.csv` | One row per API call and principal with the expected status: 50 calls, 10 principals, 500 rows |
| `bodies.json` | The JSON request body of each call that needs one, by `call` |

## Columns of matrix.csv

| Column | Meaning |
| --- | --- |
| `action` | The row of the access contract's role table the call belongs to, word for word. Two actions come from elsewhere and say so: the admin's direct domain move ([0004](../../docs/decisions/0004-domain-ownership.md)) and admin invites (access contract, Invites) |
| `call` | A unique name for the API call. The key into `bodies.json` |
| `method`, `path` | The route, exactly as the API contract writes it. Fill the `{...}` parameters from the seed below |
| `principal` | Who sends the request, see below |
| `status` | The expected HTTP status. 200, 201 or 204 means allowed. 401 is `unauthenticated`, 403 `forbidden`, 404 `not_found` |
| `required_role` | On 403 rows, the value the error body carries in `error.required_role`. Empty otherwise |

## Seed

Each row runs against this state, freshly seeded, because many calls delete what other rows need.

| Parameter | Resolves to |
| --- | --- |
| `{project_id}` | Project A, the project every project and domain call targets |
| `{other_project_id}` | Project B (only in `bodies.json`) |
| `{domain_id}` | An `active` domain of project A with one exact rule and two regex rules |
| `{rule_id}` | The exact rule of that domain |
| `{regex_rule_1_id}`, `{regex_rule_2_id}` | Its regex rules at position 1 and 2 (only in `bodies.json`) |
| `{transfer_id}` | A pending transfer in which project A claims a domain held by project B |
| `{user_id}` | A spare user who is viewer in project A and is none of the principals |
| `{invite_id}` | Below `/projects/`: a pending invite to project A. Below `/admin/`: a pending admin invite |
| `{token_id}` | A spare API token of project A that is none of the principals |

## Principals

| Principal | Is |
| --- | --- |
| `viewer`, `editor`, `manager`, `owner` | A user with that role in project A and no other role |
| `admin` | An instance admin without a membership in project A |
| `non-member` | A user who is owner of project B and has no role in project A |
| `unauthenticated` | No cookie and no token |
| `token-editor`, `token-viewer` | An API token of project A with that role |
| `token-of-other-project` | An editor token of project B |

Users send the session cookie. Every request without a bearer token, the unauthenticated ones included, also sends `Origin` and `x-apexssl-request: 1` as the API contract requires. Without them a write answers 403 `bad_origin` before the access check runs.

## What the statuses follow from

- No session or token: 401.
- Calls on project A or its domain by a principal that cannot see project A (`non-member`, `token-of-other-project`): 404.
- A visible project and a role below the one the API contract names: 403 with that role. An admin counts as owner.
- Calls below `/api/v1/admin/` and `POST /api/v1/projects` by anyone but an admin: 403 with `admin`. Nothing is hidden there, so tokens and the non-member get 403, not 404.

## Not covered

- The `dry_run` preview of `rule.replace` uses the same route and role as the write.
- Calls every user may make on their own account (session, passkeys, sessions list) and the link calls that need no authentication.
- Conflicts such as the last owner or the last passkey. They are state rules, tested in milestone 03, not access rules.
