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

The `design-variants` skill adds a rule here when a surface reaches the bar: the rule, the date, and the rejected variants with the reason each lost.

### Direction: bold, task-first

Settled on 2026-11-29 in round 3 (Fuchsia 9 of 10 on every screen).

- **Palette.** Electric Fuchsia `#fe36ab` and Midnight Navy `#011837`. Dark is the main look: navy page, cards one step lighter. Light uses white surfaces with navy ink and fuchsia blocks and actions, never cream.
- **Contrast.** Text on fuchsia is always navy, never white. Small fuchsia text on dark cards is the tightest pair (4.7); use it for short labels only. Every pair passes WCAG AA in both themes and for the Mint preset (`#54E6D4` on Carbon `#101516`, text on mint always carbon).
- **Problem color.** Amber marks things that are broken ("Points to the wrong server"), because fuchsia is too close to red to mean danger. With the Mint preset, coral takes that role.
- **Words.** Status in plain words: "Working", "Needs a DNS change", "Getting certificate", "Points to the wrong server". Healthy is a quiet check plus "Working".
- **Type.** Big, confident headings (64 to 72px on page titles) that say what the page is for ("Two things need you", "Point schlafteq.de here"). Few elements per screen, large hit areas.
- **Navigation.** One top bar: mark, Home, Domains, Rules, Members, Settings with icons, the project picker, the avatar. Below 1024px the destinations fold into a menu button.
- Rejected: the same layouts in Mint on Carbon (8, kept as an accent preset); the monochrome, Vercel-style direction of round 2 (9, replaced at Mike's request for a bold, easier approach).

### Mark

Settled on 2026-11-30 in round 3 of the website's logo ratings (C). The full rule and the rejected versions are in the website repo's `docs/design.md`, "Mark".

- A shorter shield (about 1.18:1) with sharp corners, and a broad A floating inside it, with diagonal feet and a gap to the shield equal to the shield's stroke. Navy on fuchsia.
- `AppMark.vue` and `public/favicon.svg` carry the same paths as the website's `app/assets/mark.svg`. Change the mark there first.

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
- The page holds the rules only. "Try a link" has its own top bar destination, reached from the rules page's More menu too (Mike, 2026-11-30).
- Rules read as sentences ("When someone opens /x, send them to y"; "When a link starts with /blog/, send it to … and keep the rest of the link"), busiest first, with visits. Filters use plain names: Single links, Whole sections, Patterns.
- A toggle switches to the dense grid for bulk work: one row per rule, spreadsheet editing (Enter edits, Tab moves, Cmd+S saves), unsaved changes counted beside Discard and Save. The grid takes the bold palette.
- "Add a row" puts the new row on top, newest first, and rows not saved yet stay visible whatever the filter (Mike, 2026-11-30). Saved, a new pattern still runs after the others until dragged.
- Below 1024px the grid keeps all its columns and scrolls sideways inside its card; the page never does. The sentence list is the phone view (Mike, 2026-11-29).
- "Links with no rule" sits beside the list, each path with a one-click "Rule".

### Try a link

- The domain is the heading, with "All rules" beside it. A large "Try a link" block answers in one line ("Goes to …"), with the reason below (which rule, whether the query is kept).
- Below it, the rule that sent the link as a sentence with "Change this rule", or for a link no rule catches, "Add a rule for it" with the path filled in. Viewers see the sentence without the button.

### Members and invites

- People as large rows with the role as a word, open invites under "Waiting to join".
- "Invite" opens a side sheet that asks "What can they do?" with four large role choices (Viewer, Editor, Manager, Owner), each explained in one sentence, an optional email, "Create invite link", then the link with Copy and "Works once, for 7 days."
- Rejected: invite in a dialog, an always-visible invite panel, cards per role.

### Sign-in and invite accept

- Sign-in: the mark, a large "Sign in to ApexSSL", one tall "Sign in with a passkey" button, one line for people without an account.
- Invite accept keeps the round 2 structure (inviter and project joined by a dashed line, "Join <project>", the role in one sentence, name and email, "Create passkey and join", the expiry) in the bold palette and type.

### Stats

Settled on 2026-11-29 in round 4 (B 9 of 10).

- The work leads. Three figures (visits, share sent by a rule, share with no rule, the last as a fuchsia block), then the links with no rule as large rows, each with "Add a rule". The chart of visits per day and the busiest rules sit beside them. Picking a rule shows its own days in the chart.
- Reached from the domain page's "Visits" button. The range control (7, 30, 90 days) sits beside the heading.
- Rejected: the chart first with busiest rules and links with no rule side by side below (A, 8, no note).

### Instance activity

Settled on 2026-11-29 in round 4 (A 9 of 10).

- The project Activity table, grouped by day, with what changed under each entry ("Public IPv6: None → 2001:db8::24"). An admin tab under Settings.
- Rejected: a feed of sentences under day headings with initials and changes as chips (B, 8, no note).

### Project picker

Settled on 2026-11-29 in round 4 (B 9 of 10).

- Each project names its domains, and in amber how many need the user, so a project is recognised by what it holds. "All projects" first, "Manage projects" last for admins, a filter field once the list is long.
- Rejected: one line per project with its domain count (A, 8, no note).

### Search

Settled on 2026-11-29 in round 4 (B 9 of 10).

- Cmd+K or Ctrl+K anywhere, or the search button in the top bar. One ranked list of the best 8, whatever their kind, in large two-line rows with the kind as a word on the right, under a big query line. Ranking: title starts with the query, then a word in it does, then it holds it, then the detail does; ties by kind (domain, rule, project, person, page), then title.
- Rules come from each domain's rule search on the server.
- Rejected: results grouped by kind in compact rows, three per group (A, 8, no note).

### Move a domain

Settled on 2026-11-29 in round 4 (A 9 of 10).

- An admin opens it from the domain's settings. A side sheet lists the projects it can go to as large choices with their owners, then one sentence on what follows (rules, stats and settings go along; people of the old project lose access).
- Rejected: from and to with the people in each, naming who loses and gains access (B, 8, no note).
