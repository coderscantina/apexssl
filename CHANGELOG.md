# Changelog

All notable changes to ApexSSL are documented here.
Commits follow the [Gitmoji](https://gitmoji.dev/) convention.

## 26.11.30.2

A new project role, manager, adds and removes domains without managing people. "Try a link" moves to its own page under Test.

This release migrates the database on start (it rebuilds the memberships and invites tables), so take a [backup](docs/guide/backup.md) before upgrading. The Caddyfile, the systemd unit and the compose file are unchanged.

### Features

- ✨ add a manager role that handles domains but not people
- ✨ give "Try a link" its own page and keep the rules page to the rules

### Interface

- 💄 put new grid rows on top and keep them in view under a filter

### Other changes

- 📝 record release 26.11.30 and the ops02 upgrade in the status

## 26.11.30

### Performance

- ⚡️ shrink the readme animation to 1.8 MB

### Interface

- 💄 redraw the mark: a shorter shield and a free-standing A

### Other changes

- 📝 record release 26.11.29.4 in the status

## 26.11.29.4

`apexssl import nginx` now takes a bare file name, such as `apexssl import nginx example.com.conf` run from the nginx directory. The admin UI has the new shield logo as its mark and favicon. Dependencies are updated.

### Fixes

- 🐛 read a bare file name in the nginx import

### Interface

- 💄 use the shield logo for the mark and the favicon

### Other changes

- 📝 record the release and the fresh-host install test
- 🔧 keep dependabot on typescript 5 until vue's compiler supports 7
- Bump the cargo group across 1 directory with 7 updates (#3)
- Bump the actions group across 1 directory with 2 updates (#1)
- Bump the web group in /apps/web with 17 updates (#4)
- 🙈 use made-up client names in the browser journeys and their screenshots
- 📝 show the logo and a demo animation in the readme
- 📝 record the ops02 cutover

## 26.11.29.3

Fixes the domain page for a fresh install whose DNS already points at the server: it now asks to confirm the server address instead of asking to delete the right records.

### Fixes

- 🐛 ask for the server address when dns already points here

## 26.11.29.2

The first published release. ApexSSL answers each request to an apex or redirect domain with one redirect, while Caddy gets certificates on demand. Operators and their clients onboard domains and keep rules in a web UI with passkey sign-in and per-project roles, and `apexssl import nginx` brings existing nginx redirect hosts across. The full list of changes is under 26.11.29, whose build failed before publishing.

### Other changes

- 💚 add the musl target to the pinned toolchain in the release build

## 26.11.29

The first release. ApexSSL answers each request to an apex or redirect domain with one redirect, while Caddy gets certificates on demand. Operators and their clients onboard domains and keep rules in a web UI with passkey sign-in and per-project roles, and `apexssl import nginx` brings existing nginx redirect hosts across.

### Features

- 🎉 this is where the fun begins
- ✨ resolve requests against the rule snapshot
- ✨ describe the identity, project, token and audit api in the protocol
- ✨ sign in with a passkey, invite by link and check access per project
- ✨ answer redirects from the live snapshot and run the domain lifecycle
- ✨ sign in with a passkey and manage people, tokens and accounts
- ✨ count hits in memory, flush them every 5 seconds and serve the stats routes
- ✨ serve the built admin ui from APEXSSL_WEB_DIR
- ✨ import nginx redirect configs and export rules as csv from the cli
- ✨ read and write domains and rules from the web app
- ✨ onboard domains from home with live dns checks
- ✨ maintain rules as sentences, in a grid, or from a csv file
- ✨ show links with no rule from the stats api
- ✨ add the api calls, strings and review switch for the round 4 screens
- ✨ show a domain's visits over time, busiest rules and links with no rule
- ✨ pick the project from a filterable popover
- ✨ jump to a domain, rule, project, person or setting with cmd+k
- ✨ show admins the instance activity log
- ✨ let admins move a domain to another project from its settings
- ✨ refuse regex rules too large to compile together
- ✨ delete expired sessions and links in the daily job
- ✨ add apexssl backup and use it in the backup guide
- ✨ store why caddy could not get a certificate
- ✨ show why caddy could not get a certificate

### Fixes

- 🐛 mark a passkey used when a recovery or invite registration opens a session
- 🐛 count a project's domains instead of answering zero
- 🐛 start without the domains that do not build
- 🐛 write no audit entry for a replace that changes nothing
- 🐛 refuse the admin host in the nginx import
- 🐛 wrap the domain page links on narrow screens

### Performance

- ⚡ benchmark the engine and the redirect listener on a million rules
- ⚡️ compile regex rules without one-pass dfas
- ⚡️ load the snapshot one domain at a time
- ⚡️ recheck dns for 16 domains at a time

### Other changes

- 🎨 keep the design review prototype as the reference for the admin ui
- 🏗️ scaffold the cargo workspace
- 🔧 generate the first api contract
- 📝 name the rust checks as available
- 📄 add the mit license and name the export command
- 🏗️ scaffold the admin ui with the bold tokens
- 🧪 capture ops02 redirects as fixtures
- 🧪 add rule fixtures for the redirect contract
- 📝 match paths the way nginx does so ops02 links keep working
- 📌 pin caddy, webauthn-rs and regex to current releases
- 📝 record the caddyfile and how certificate state is read
- 📝 write the api and storage contracts
- ✅ add the access fixture for every call and principal
- 📝 settle the contract follow-ups and record milestone 01 evidence
- ✅ revise rule fixtures to the nginx-aligned contract
- 📝 align the api contract with stored sources and the enabled column
- ✅ close milestone 01 now that every rule case passes
- 🗃️ add the identity tables
- ➕ add webauthn-rs and the crates sessions and tokens need
- 🔧 regenerate the api types and openapi document
- ✅ test the access matrix, passkey ceremonies, links and audit log
- 📝 record milestone 03 evidence and let owners step down
- 🗃️ add the redirects migration from the storage contract
- 🏷️ add domain, rule, tester and settings types to the protocol
- ✅ run the redirect path through the pinned caddy
- 📝 note how check now behaves and how dns answers are stored
- ✅ run the identity journey with virtual passkeys
- ✅ close milestone 03 with the browser passkey journey
- ✅ run every access matrix row with a route
- 📝 list the write routes that leave no audit entry
- 📝 record the gaps found while building stats
- ♻️ share the rule replace plan and the domain insert outside the routes
- ✅ pass the ops02 fixture end to end through caddy after the import
- ✅ run the redirect journey from a new domain to a read-only viewer
- 📝 record the milestone 02 benchmark
- 📝 record the ops02 replay result
- 📦 package static binaries, the image, a systemd unit and a compose file
- 👷 check every change in ci and release tagged commits
- 📝 add the readme and community files
- 📝 write the install and operations guide
- 📝 mark the packaging part of milestone 05 as done
- ♻️ read audit entries the same way on every activity page
- 📝 record the benchmark after the regex and startup changes
- 📝 record the benchmark rerun and settle the regex docs
- ✅ close milestone 02
- 📝 hand over where the first release stands
- 🔥 keep the round 4 winners and drop the review switch
- ✅ test audit sentences, stats day ranges and search ranking
- ✅ look at the round 4 screens at every reviewed width
- 🔥 delete the design prototype
- 📝 record the round 4 rules and the milestone 04 evidence
- 📝 settle the open decisions and close milestone 04
- 📝 drop the cleanup and backup gaps from the milestone index
- 📝 note two domain tests that depend on timing
- ♻️ page every list with one keyset cursor
- ✅ wait for the members page after creating a project and name what overflows

