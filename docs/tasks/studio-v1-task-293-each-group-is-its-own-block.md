# Studio v1 Task 293: Each Group Is Its Own Block

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0314](../adr/0314-each-group-is-its-own-block.md) items 1 to 5.

Status: Packet 293a is implemented. Verification is recorded below.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Group heading | extend | crates/api/ui/editor.js | `GroupHeading` becomes the one function that gives the block of a group: the heading, the hint, then a `div.group` with the rows of the group. |
| Channel fields | extend | crates/api/ui/editor.js | `ChannelFields` with `groups` gives one group block for each group. |
| Track page | extend | crates/api/ui/editor.js | The section `track` gives one group block for each group, with the field map that it has now. |
| Page section styles | reuse | crates/api/ui/styles.css | `.page-section > h2` and the hint style of a section heading give the look of the group heading above a block. |

## Packet 293a: The Group Blocks

Files: `crates/api/ui/editor.js`, `crates/api/ui/styles.css` only when a style is missing, `crates/api/ui-tests/pages.test.mjs`, and the guides in `docs/user-guide/` that name the heading of the kind above the release fields or the heading "Track" above the track fields.

1. In `editor.js`, change `GroupHeading` into one function that gives the block of a group (for example `GroupBlock({ group, children })`). It gives a `section.page-section` with the `h2` of `group.heading`, then `p.hint` with `group.hint` when the group has one, then `div.group` with the rows. Use the markup and the classes of the other sections of the page (for example the section `feed`), so that a group heading looks the same as a section heading.
2. `ChannelFields` with `groups` gives one group block for each group, with the rows of `group.fields` in it.
3. In `AlbumPage`, the section `album` of a release has no `h2` and no outer `div.group`. It gives only the group blocks of `ChannelFields`. The section `album` of an album that is not a release keeps its `h2` "Album" and its one `div.group` (ADR 0314 item 5).
4. In `TrackPage`, the section `track` has no `h2` "Track" and no outer `div.group`. It gives one group block for each group of the section, with the field map that it has now.
5. The page has the gap of `.page` between the blocks, as between the other sections. Do not add a wrapper element that removes that gap.
6. Remove each CSS rule that only the group heading row of ADR 0313 used. Keep a rule that another element uses.
7. Each comment about the group blocks cites ADR 0314.
8. `pages.js` does not change.

## Acceptance Criteria

Mechanical:

1. A source test in `pages.test.mjs` finds one definition of the group block function in `editor.js`, and two callers: `ChannelFields` and the section `track` of `TrackPage`. It replaces the test of ADR 0313 item 6 that counts `GroupHeading`. The failure message names ADR 0314 item 1 and the fix.
2. A source test finds no `<h2>Track</h2>` in `editor.js`, and no `feedKind(feed).label` in the `h2` of the section `album`. The failure message names ADR 0314 item 2 and the fix.
3. The Node tests, the workspace tests, `cargo clippy` and `cargo fmt --check` pass. The ADR link check passes.

Visual:

1. The first tab of a release at 1280 px and at 390 px in Dark: the headings "This release", "Artist and label" (with the hint "Links to other pages"), "Tracks" and "Feed", each above its own block. No heading of the kind is above "This release".
2. The tab Track at 1280 px and at 390 px in Dark: the headings "This track" and "Files", each above its own block. No heading "Track" is above "This track".

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.

## Verification Record

- Main session: 1220 Node tests, the workspace tests, Clippy, the format check and the ADR link check pass.
- Independent review (gpt-6-astra, high) found no defect.
- Screenshots in Dark of a release and the tab Track at 1280 px and at 390 px are in `.studio-dev/pages-1205/shots293/`. The section headings of the release are "This release", "Artist and label", "Tracks", "Feed", "From Music Index" and "Retire and remove". The headings of the tab Track are "This track" and "Files". `$edges()` and the fit checks at 390 px and 761 px show no finding.
- The row "Artwork" of the tab Track keeps the inset of UI finding 117. This task does not change it.
- Operator visual check passed on 2026-12-05: visual criteria 1 and 2, from the screenshots of the release (with the hint changes of e0c5d4a and 927ce7d) and of the tab Track.
