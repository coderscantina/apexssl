# ApexSSL agent guide

ApexSSL is a self-hosted redirect manager for apex domains. Caddy issues certificates on demand, a Rust service answers each request with one redirect, and a Vue admin UI lets operators and their clients onboard domains and maintain rules, with passkey sign-in and per-project roles. It replaces hand-written nginx and certbot redirect hosts, starting with ops02.

## Start here

Read [docs/STATUS.md](docs/STATUS.md), then [docs/README.md](docs/README.md) and follow its reading order. The technical briefing owns scope, the milestone index owns sequence and status, the development workflow owns how you take, change and hand back work, and [docs/design.md](docs/design.md) owns visual rules.

## Rules that apply to every task

- Work from an assigned milestone or brief. Before editing, state the files you own, the interface you consume, the behavior you add and the check that proves it.
- Stay inside your file ownership. Changes to shared files (protocol types, migrations, tokens, `en.json`) go to their owner as a request.
- Regenerate generated files (`apps/web/src/generated/*.ts`, `crates/protocol/openapi.json`) with `cargo run -p apexssl-protocol --bin export-types`. Never edit them by hand.
- Scope changes, relaxed targets and anything touching passkeys, tokens, certificates or personal data go to Mike. Routine choices inside the contract are yours.
- Any write on ops02 goes through barkeep's rules and needs Mike's yes at the time.
- A subagent in its own worktree commits its checked task to its task branch. Everything else waits until Mike asks for a commit.
- Hand back with the [completion report](docs/development-workflow.md#completion-report) and update `docs/STATUS.md`.

## Checks

Run the checks for the paths you changed:

- Rust: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo run -p apexssl-protocol --bin export-types -- --check`
- Web (`apps/web`, after `bun install`): `bun run typecheck`, `bun run lint`, `bun run test`, `bun run build`. `scripts/e2e.sh` builds the server and the UI, starts both on a temp data dir and runs the Playwright journeys with a virtual passkey authenticator; `bun run e2e` alone skips them.

Documentation names a command only after the code adds it.

## Demo

Filled in once the app runs. The data source is the real ops02 config from `fixtures/ops02`, imported with `apexssl import nginx`.

## Gotchas

- `prototype/` is a throwaway design prototype for milestone 04's review. Don't build on it; it is deleted when 04 closes.

## Writing

Plain words, sentence case headings, straight quotes, no em dashes. Gitmoji commits with a lowercase plain-language subject, for example `✨ answer prefix rules with their remainder`.
