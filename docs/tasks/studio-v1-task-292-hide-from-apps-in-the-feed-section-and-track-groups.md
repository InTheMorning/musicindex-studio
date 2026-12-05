# Studio v1 Task 292: Hide From Apps In The Feed Section, And Track Groups

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0313](../adr/0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md) items 1 to 8.

Status: Packet 292a is implemented. Verification is recorded below.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page sequence model | extend | crates/api/ui/pages.js | The section `feed` of each feed page gets a `fields` list before its `rows`. The section `track` gets a `groups` list in place of its flat `fields` list. |
| Channel fields | extend | crates/api/ui/editor.js | `ChannelFields` shows the fields of the section `feed` with the renderers that it has for `nostr` and `listing`. |
| Group heading | extend | crates/api/ui/editor.js | The heading markup of the groups in `ChannelFields` (ADR 0312) becomes one function that `ChannelFields` and the tab Track both call. |
| Track page | extend | crates/api/ui/editor.js | The section `track` shows its groups with the group heading function and the field map that it has now. |

## Packet 292a: The Section Feed And The Tab Track

Files: `crates/api/ui/pages.js`, `crates/api/ui/editor.js`, `crates/api/ui/styles.css` only when a group needs a style, `crates/api/ui-tests/pages.test.mjs`, and the guides in `docs/user-guide/` that name the position of "Hide from apps", the groups of a release, or the field sequence of the tab Track.

1. In `pages.js`, remove `listing` from `FEED_FIELDS`. Then `explicit` is the last field of the first section of the publisher page, the playlist and an album that is not a release (ADR 0313 items 3 and 4).
2. In `pages.js`, the release groups are `release` and `links` of ADR 0312 item 1. Remove the group `feed` (ADR 0313 item 2).
3. In `pages.js`, the section `feed` of each feed page gets `fields` before its `rows: ['facts']`:
   - a release: `fields: ['nostr', 'listing']`
   - an album that is not a release, a publisher page and a playlist: `fields: ['listing']`
4. In `editor.js`, each of the three `feed` section renderers (the album page, the playlist page and the publisher page) shows `ChannelFields` with `fields=${s.fields}` first, then the rows of `showEach(s.rows, …)`. Give `ChannelFields` the props that the first section of that page gives it. Do not copy the renderers of `nostr` or `listing`.
5. In `pages.js`, the section `track` has `groups` in place of `fields`:
   - `{ id: 'track', heading: 'This track', fields: ['title', 'artwork', 'description', 'pub_date'] }`
   - `{ id: 'files', heading: 'Files', fields: ['audio', 'alternates'] }`
   `trackTabs`, `trackTabChangeCounts` and the tier of the section do not change.
6. In `editor.js`, move the group heading markup of `ChannelFields` into one function, for example `GroupHeading({ group })`. `ChannelFields` and the section `track` both call it. The section `track` shows each group: the heading, then `showEach(group.fields, …)` with the field map that it has now. The section keeps its `<h2>Track</h2>` above the groups, as the first section of a release keeps its heading.
7. Each comment about the moved fields cites ADR 0313.

## Acceptance Criteria

Mechanical:

1. `pages.test.mjs`: for `pageSequence('album', { release: true })`, the section `feed` has `fields` `['nostr', 'listing']` and `rows` `['facts']`. For `pageSequence('album')`, `pageSequence('publisher')` and `pageSequence('playlist')`, the section `feed` has `fields` `['listing']` and `rows` `['facts']`. The failure message names ADR 0313 items 1 and 2 and the fix.
2. `pages.test.mjs`: the first section of each of the four feed pages has no `listing`, and its last field is `explicit`. For a release, this is the last field of the group `release`. The release has the two groups `release` and `links` only.
3. `pages.test.mjs`: each field of the first section of each feed page before this task is in the first section or in the section `feed` one time, and no other field is there.
4. `pages.test.mjs`: `pageSequence('track')[0]` has the two groups of step 5, with their fields in that sequence, and no `fields`. Change the test of ADR 0312 item 1 and each test that reads `pageSequence('track')[0].fields` to read the groups.
5. A source test finds one definition of the group heading markup in `editor.js`.
6. The Node tests, the workspace tests, `cargo clippy` and `cargo fmt --check` pass. The ADR link check passes.

Visual:

1. A release, an artist page and a playlist at 1280 px in Dark: "Hide from apps" is the first row of the section "Feed", above "Feed facts". The release has "Nostr profile" above "Hide from apps". "Explicit" is the last field of the first section.
2. The tab Track at 1280 px and at 390 px in Dark: the headings "This track" and "Files", in that sequence, with the fields of step 5.

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.

## Verification Record

- Main session: 1219 Node tests, the workspace tests, Clippy, the format check and the ADR link check pass.
- Independent review (gpt-6-astra, high) found no defect.
- Screenshots in Dark of a release, an artist page, a playlist and the tab Track at 1280 px, and the tab Track at 390 px, are in `.studio-dev/pages-1205/shots292/`. `$edges()` and the fit checks at 390 px and 761 px show no finding.
- The row "Artwork" of the tab Track keeps the inset of UI finding 117. This task does not change it.
- Operator visual check on 2026-12-05: visual criterion 1 passed. For visual criterion 2, the operator selected one block for each group (ADR 0314). Task 293 builds that change and its visual check replaces this criterion.
