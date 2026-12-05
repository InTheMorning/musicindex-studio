# Studio v1 Task 288: A Live Show Has No Recording

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0308](../adr/0308-a-live-show-has-no-recording.md). Each item number below is an item of ADR 0308, unless the text names a different record.
Source: finding 102 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done. The walk of 2026-12-04 checked the page of an ended show with an MP3 stream in Light and Dark, at 1280 px and at 390 px.

- Main session choice (2026-12-04): the main session does this task itself. The change removes code and tests only, and the main session read each location before it wrote this task.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Live page | extend | crates/api/ui/editor.js | `LivePage` renders the sections of a show. Remove the section "Recording" and show the Stream section for each status. |
| Live model | extend | crates/api/ui/live.js | `canRecord`, `hasRecording` and `problemGroup`. Remove the first two, and remove the Stream section argument of `problemGroup`. |
| File picker model | extend | crates/api/ui/picker.js | `KINDS` gives the kind of each file field. Remove `recording`. |
| Live show guide | extend | docs/user-guide/live-shows.md | The table of the page sections and the section "Add the recording". |

## Packet 288a: Remove The Recording Of A Live Show (Items 1 To 6)

Files: `crates/api/ui/live.js`, `crates/api/ui/editor.js` (only the live page, its import line and the field label table), `crates/api/ui/picker.js`, `crates/api/ui-tests/live.test.mjs`, `crates/api/ui-tests/picker.test.mjs`, `crates/api/src/tests.rs` (only the test of the recording upload), `crates/core/src/pipeline.rs` (only the comment of `feed_addresses`), `docs/user-guide/live-shows.md`.

1. Remove `canRecord` and `hasRecording` from `live.js`, with their tests. Remove the second argument of `problemGroup`, so that a `stream` problem always goes to the Stream group (item 4).
2. Remove the section "Recording", `pickRecording` and `recordingBefore` from the live page. The Stream section shows for each status (item 3).
3. Remove the field kind `recording` from `picker.js` and its label from `editor.js` (item 6).
4. Delete the API test `an_ended_live_item_gets_the_enclosure_of_an_uploaded_recording`. It asserts the rule of ADR 0303 item 41 that ADR 0308 item 1 changes.
5. The comment of `feed_addresses` names the enclosure of a live item as its stream, not a recording.
6. The user guide: the Stream row shows for each status, and the row "Recording" goes. The section "Add the recording" tells the person to add a recording as a track of a release (item 2).

## Acceptance Criteria

Mechanical:

1. A Node test reads `editor.js` and finds no `<h2>Recording</h2>` and no file pick of the kind `recording`. Its failure message names ADR 0308 item 1 and the fix.
2. The Node test of ADR 0173 gives the Stream group for each `stream` problem.
3. `fieldKind('recording')` gives `null`.
4. The workspace tests, the Node tests, `cargo clippy` and `cargo fmt --check` pass.

Visual:

1. The page of an ended show with an MP3 stream shows the Stream section with the stream address, and no section "Recording". Light and Dark, at 1280 px and at 390 px.

## Constraints

- No feed rule in the UI (ADR 0065).
- A live item with an audio file in its enclosure from an earlier version keeps it (item 5). No migration.
- A delegate does not commit. The main session reads the diff, runs the checks and commits.
- Write prose in Simplified Technical English by `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
