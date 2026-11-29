# Design rules

ApexSSL's admin UI started from v1per's design document and holocron's v2 design contract (pinned in [sources/manifest.json](../sources/manifest.json)), and Mike's app design rules. This file holds the defaults agreed at kickoff and the rules settled for ApexSSL on top of them. Where they differ, this file wins.

## Defaults

Agreed on 2026-11-29 at kickoff.

- **Theme.** Follows the system, with a toggle on the Appearance page. Designed and reviewed in dark first, light checked for real. README and marketing screenshots are dark.
- **Accent.** Electric Fuchsia by default (see the settled direction). Mint is the second preset on the Appearance page, saved to the account.
- **Widths.** Reviewed at 1440, 1024, 768 and 390 px. Nothing clips or scrolls horizontally.
- **Components and tokens.** UI primitives come from holocron's `apps/web` (MIT; v1per holds the same set under AGPL, so don't copy from it), not rebuilt. Colors and type come from the settled direction below. One shared table primitive.
- **Type.** 15px body, few sizes, hierarchy by weight and ink. Headings in Bricolage Grotesque (OFL), weight 800. Tabular figures for every number in a column or that updates.
- **Monospace.** Only for real paths, URLs, regex patterns and DNS values. Never for labels.
- **Status.** Domain states are written in words, with color as a second signal. An active domain shows a check and nothing else.
- **Language.** English only, all copy in `en.json`.
- **Selection.** Desktop feel: chrome, labels and buttons don't select. Paths, targets, DNS values and messages do.

## Settled rules

The `design-variants` skill adds a rule here when a surface reaches the bar: the rule, the date, and the rejected variants with the reason each lost. Prototype routes are in `prototype/` (`/v/<surface>/f` for the settled direction) until milestone 04 closes.

### Direction: bold, task-first

Settled on 2026-11-29 in round 3 (Fuchsia 9 of 10 on every screen).

- **Palette.** Electric Fuchsia `#fe36ab` and Midnight Navy `#011837`. Dark is the main look: navy page, cards one step lighter. Light uses white surfaces with navy ink and fuchsia blocks and actions, never cream.
- **Contrast.** Text on fuchsia is always navy, never white. Small fuchsia text on dark cards is the tightest pair (4.7); use it for short labels only. Every pair passes WCAG AA in both themes and for the Mint preset (`#54E6D4` on Carbon `#101516`, text on mint always carbon).
- **Problem color.** Amber marks things that are broken ("Points to the wrong server"), because fuchsia is too close to red to mean danger. With the Mint preset, coral takes that role.
- **Words.** Status in plain words: "Working", "Needs a DNS change", "Getting certificate", "Points to the wrong server". Healthy is a quiet check plus "Working".
- **Type.** Big, confident headings (64 to 72px on page titles) that say what the page is for ("Two things need you", "Point schlafteq.de here"). Few elements per screen, large hit areas.
- **Navigation.** One top bar: mark, Home, Domains, Rules, Members, Settings with icons, the project picker, the avatar. Below 1024px the destinations fold into a menu button.
- Rejected: the same layouts in Mint on Carbon (8, kept as an accent preset); the monochrome, Vercel-style direction of round 2 (9, replaced at Mike's request for a bold, easier approach).

### Home

- Leads with what needs the user: one color block per open problem (setup to finish in fuchsia, broken in amber), each with one action, plus an "Add a domain" block with the field built in.
- Then "Your domains" as large rows: domain and project, status in words, where it sends visitors, 30 days of bars, visits today. Problems sort first. Total visits today beside the heading.

### Domain onboarding

- A guided page per domain: three named steps (Add the domain, Point DNS here, Get the certificate), the heading "Point <domain> here", one sentence on where to make the change, and a live line "Waiting for 2 of 3 records" with the last check and "Check now".
- Each missing record is a large block: what to do ("Add this record", "Change this record"), Type, Name and Value in large text, and a Copy button. A record that points elsewhere is tinted and names its current value. Records already in fold to one line with a check.
- "Copy as a message" sends the steps to whoever manages the DNS.
- Rejected: the inline expanding row (round 1 and 2), the side sheet checklist, the stepper dialog.

### Rules

- The domain is the heading, with the default target as a sentence and an inline "Change".
- A large "Try a link" block on top answers in one line ("Goes to …"), with the reason below (which rule, whether the query is kept). The rule it used is highlighted in the list.
- Rules read as sentences ("When someone opens /x, send them to y"; "When a link starts with /blog/, send it to … and keep the rest of the link"), busiest first, with visits. Filters use plain names: Single links, Whole sections, Patterns.
- A toggle switches to the dense grid for bulk work: one row per rule, spreadsheet editing (Enter edits, Tab moves, Cmd+S saves), unsaved changes counted beside Discard and Save. The grid takes the bold palette.
- "Links with no rule" sits beside the list, each path with a one-click "Rule".

### Members and invites

- People as large rows with the role as a word, open invites under "Waiting to join".
- "Invite" opens a side sheet that asks "What can they do?" with three large role choices (Viewer, Editor, Owner), each explained in one sentence, an optional email, "Create invite link", then the link with Copy and "Works once, for 7 days."
- Rejected: invite in a dialog, an always-visible invite panel, cards per role.

### Sign-in and invite accept

- Sign-in: the mark, a large "Sign in to ApexSSL", one tall "Sign in with a passkey" button, one line for people without an account.
- Invite accept keeps the round 2 structure (inviter and project joined by a dashed line, "Join <project>", the role in one sentence, name and email, "Create passkey and join", the expiry) in the bold palette and type.
