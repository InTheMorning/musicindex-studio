# Studio v1 Task 291: The First Tab Of A Release Groups Its Fields

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0312](../adr/0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md) items 1 to 10.

Status: Packet 291a is implemented. Verification is recorded below.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page sequence model | extend | crates/api/ui/pages.js | The section `album` with `release: true` gets a `groups` list in place of its flat `fields` list. |
| Channel fields | extend | crates/api/ui/editor.js | `ChannelFields` shows each group with its heading, and keeps the flat list for the other pages. |
| Release credit fields | extend | crates/api/ui/editor.js | `ReleaseCreditFields` loses its own heading "Credits". The group heading takes its place. |
| Credit list | extend | crates/api/ui/editor.js | `Persons` shows `PersonArt` in the summary row and drops `PersonPicture` from the open entry. |
| Person art | reuse | crates/api/ui/peoplepages.js | `PersonArt` with `small` shows the picture, or the initials when the picture does not load. |
| Credit model | extend | crates/api/ui/credits.js | A pure function `creditSummary(person, roleLine, hasProposal)` gives the title, the role line and the picture address. |

## Packet 291a: The Groups And The Credit Head

Files: `crates/api/ui/pages.js`, `crates/api/ui/editor.js`, `crates/api/ui/credits.js`, `crates/api/ui/styles.css` when a group heading needs a style, `crates/api/ui-tests/pages.test.mjs`, `crates/api/ui-tests/credits.test.mjs`, and the guides in `docs/user-guide/` that name the heading "Credits" of the first tab of a release.

1. In `pages.js`, the section `album` of a release has `groups`:
   - `{ id: 'release', heading: 'This release', fields: ['title', 'kind', 'artwork', 'description', 'link', 'explicit'] }`
   - `{ id: 'links', heading: 'Artist and label', hint: 'Links to other pages', fields: ['release-credits'] }`
   - `{ id: 'feed', heading: 'This feed', fields: ['nostr', 'listing'] }`
   The album page with `release: false`, the publisher page and the playlist page keep their flat `fields` list.
2. `pageSequence` and the tier test do not change. The groups are in the one section of the tier `identity`.
3. `ChannelFields` shows each group: the heading, the hint when the group has one, then the fields of the group. Use the heading markup of the current heading "Credits" (`div.section-head`). Then the three headings look the same.
4. `ReleaseCreditFields` has no heading of its own. Remove `<h2>Credits</h2>` and its wrapper.
5. `credits.js` exports `creditSummary(person, roleLine, hasProposal)`. It gives `{ title, line, img }`: the name or "New person", the role line with " · From People" when `hasProposal` is true (use `fromPeopleSummary`), and `person.img` or null.
6. `Persons` uses `creditSummary` for its summary row, and puts `PersonArt` with `small` before the title. The open entry has no `PersonPicture`. Remove `PersonPicture` and its CSS when no other caller is left.
7. Each comment about the moved fields cites ADR 0312.

## Acceptance Criteria

Mechanical:

1. `pages.test.mjs`: `pageSequence('album', { release: true })` gives a first section with the three groups of step 1, with their fields in that sequence. `pageSequence('album')`, `pageSequence('publisher')` and `pageSequence('playlist')` give no `groups`. The failure message names ADR 0312 item 1 and the fix.
2. `pages.test.mjs`: the first section of a release has each field of the old flat list one time, and no other field.
3. `credits.test.mjs`: `creditSummary` gives the picture address of a credit with `img`, null for a credit with no `img`, "New person" for an empty name, and the words "From People" only when `hasProposal` is true.
4. A source test finds no `<h2>Credits</h2>` in `ReleaseCreditFields`.
5. The Node tests, the workspace tests, `cargo clippy` and `cargo fmt --check` pass. The ADR link check passes.

Visual:

1. The first tab of a release at 1280 px and at 390 px, in Light and Dark: the headings "This release", "Artist and label" and "This feed", in that sequence, and no field of the release below "Artist and label".
2. The tab Credits of a release: a closed credit with a picture, a closed credit with no picture (initials), and an open credit with no second picture.


## Verification Record

- All gate checks passed: workspace tests, Node tests, Clippy, format check and ADR link check.
- The browser check used an isolated data copy in `.studio-dev/task-291/`.
- The release groups passed `$edges()` at 1280 px and 390 px in Light and Dark.
- The credit page passed the fit checks at 390 px and 761 px.
- The credit summaries show a picture or initials through `PersonArt`. The open credit has no second picture.
- The existing page model, field renderer, release credit fields and credit list were extended.
- The credit model exports `creditSummary`.
- No feed rule was added to the UI (ADR 0065).
- Main session review: the hint "Links to other pages" was a separate row below its heading, with a divider between them. The hint is now in the row of the heading, with the same inset. Screenshots in `.studio-dev/task-291/shots2/` and `$edges()` show no finding.
- Independent review (gpt-6-astra, high) found no defect.
- Operator visual check passed on 2026-12-05: visual criteria 1 and 2, from the screenshots of the release groups and the credit heads.
