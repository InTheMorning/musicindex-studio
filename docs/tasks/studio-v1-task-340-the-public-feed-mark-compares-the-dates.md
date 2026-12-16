# Studio v1 Task 340: The Public Feed Mark Compares The Dates

Source: finding 170 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0343](../adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) items 3, 14 to 18, 24 and 25.

Priority: after task 326, because both tasks change `crates/api/ui/app.js`.

Status: not started.

Operator choice: none. Main session choice: the collection keeps the two dates of the last result (Part A item 4). Thus a result from the store after a restart gives the same words.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Outside result | extend | crates/core/src/outside.rs | `OutsideResult`, `apply_read`, `apply_result` and `stored_result`. |
| Build date parse | reuse | crates/core/src/outside.rs | `writer_for_version` gives `Writer.written_at` from `lastBuildDate`. Use the same parse for the copy of Studio. |
| Copy of Studio | reuse | crates/core/src/collection.rs | `written_xml` near line 2573, `snapshot_xml` near line 5408 and the `drafts.base_xml` column. |
| Check record | extend | crates/core/src/collection.rs | The table `outside_checks` and `OutsideRow`. A new migration at the end of `MIGRATIONS`. |
| Check route | extend | crates/api/src/routes.rs | `outside_check` near line 3310. |
| Marks and notice | extend | crates/api/ui/outsidecheck.js | `outsideMark`, `outsideNotice`, `outsideWriterLine` and `stateMark`. |
| Draft label | extend | crates/api/ui/shell.js | `draftLabel`, `DRAFT_LABELS` near line 1165 and the status of the toolbar near line 576. |
| Notice render | extend | crates/api/ui/app.js | The render of the outside notice on a feed page. |

## Rules

1. Read `AGENTS.md` and ADR 0343. Read ADR 0288 items 1 to 6 and ADR 0315 for the start step.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

### Part A: The Core

1. Find the bytes of the last file that Studio read or wrote for a feed. Examine `written_xml`, the snapshot of `feeds.last_version` and `drafts.base_xml`. Use the source that is correct after a read and after a write. If no source is correct for the two cases, stop and report.
2. For the result "changed", read the `lastBuildDate` of the public bytes and of the bytes of item 1. Give the direction:
    - `newer` when the public date is later.
    - `older` when the public date is earlier.
    - `differs` when one date or the two dates are missing, or when the dates are the same.
3. The core gives the direction and the two dates with the result. Do not compare dates in the UI (ADR 0065).
4. A new migration at the end of `MIGRATIONS` adds `public_date INTEGER` and `studio_date INTEGER` to `outside_checks`. `apply_read` and `apply_result` keep the two dates of a "changed" result. `stored_result` gives the same direction from them.
5. The result "moved" has no direction.

### Part B: The Route

1. The answer of `GET /feeds/{id}/outside` adds `direction`, `public_date` and `studio_date`. Each one is null when the state is not "changed".
2. Keep each key that the answer has today.

### Part C: The UI

1. `outsideMark` gives "Public feed is newer", "Public feed is older" or "Public feed differs" for the state "changed", from `direction`. A missing `direction` gives "Public feed differs". The state "moved" gives "Moved to a new address".
2. `stateMark` gives the same words for a set with one direction. A set with more than one direction gives "Public feed differs". A set with a moved feed gives "Moved to a new address".
3. `outsideNotice` gives the first sentence of ADR 0343 item 17 from `direction`. With `draft_edited` true, it adds "You have edits that are not written." The buttons do not change.
4. The notice adds the date line: "Public feed: DATE, TIME. Copy in Studio: DATE, TIME." A missing date gives "no date". Use the date format of `outsideWriterLine`.
5. The writer line of `outsideWriterLine` does not change.
6. The feed text "No changes" becomes "No edits in Studio" in `draftLabel`, `DRAFT_LABELS` and the toolbar status. Do not change `pendingStatus` in `people.js`: it is the bar of a person page (ADR 0305 item 79).
7. Change each comment that cites ADR 0259 or ADR 0269 in a changed function. Cite the item of ADR 0343. The Item Map of ADR 0343 gives the new number.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A `studio-core` test: a public file with a later `lastBuildDate` than the copy of Studio gives `newer`. An earlier date gives `older`. A missing date on one side gives `differs`. The same date with different bytes gives `differs`.
- A `studio-core` test: `stored_result` after a "changed" read gives the same direction and dates.
- A `studio-core` test: a collection at the schema before this task gets the new migration, and `outside_checks` then has the two columns.
- A `studio-api` test: the answer of `GET /feeds/{id}/outside` has `direction`, `public_date` and `studio_date`, with the values of a "changed" result.
- A Node test: `outsideMark` gives the three words of the state "changed" and the words of the state "moved".
- A Node test: `stateMark` of a set with a `newer` feed and an `older` feed gives "Public feed differs".
- A Node test: `outsideNotice` gives the first sentence for each direction, the date line with "no date" for a missing side, and the two or three buttons by `draft_edited`.
- A Node test: `draftLabel` of a feed with no edits gives "No edits in Studio".
- A Node test: no UI file has the text "Changed outside Studio" or "Moved outside Studio".

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The mark "Public feed is newer" on an Overview row and on a Catalog row, with its tooltip.
- The notice on a release page, with the date line and the writer line.
- The text "No edits in Studio" in the head of a release page.

## Implementation Record

Not started.
