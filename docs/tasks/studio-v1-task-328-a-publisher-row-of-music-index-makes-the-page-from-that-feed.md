# Studio v1 Task 328: A Publisher Row Of Music Index Makes The Page From That Feed

Finding: [UI finding 189](../reviews/2026-11-23-ui-findings.md) part 189b, from the [desktop check walk](../reviews/2026-12-14-desktop-check-walk.md) of 2026-12-14, check 2. Part 189a has no decision and is not in this task.

Decision: [ADR 0297](../adr/0297-find-on-music-index-in-an-add-form.md) item 18 and [ADR 0298](../adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) item 3. A publisher feed of the group "Publisher feeds on Music Index" with the line "Makes a new {role} page from it" keeps ADR 0297 items 6 to 12. The new page gets the role of the form. The code sends the row to the step of a found release (ADR 0298 items 7 to 12) in its place. This task is a defect correction. It needs no decision record.

Status: built. The orchestrator ran the gate and a walk at 1280 px, 761 px and 390 px in both themes: the row "Rey Dante (Wavlake)" of "Publisher feeds on Music Index" opened the form of a new artist page with that name and the copy lines of that feed. Human check open: the same pick on the desktop app.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pick of a result | extend | crates/api/ui/app.js | `pick` near line 1739. The branch `type === 'publisher' && role && isFeed` sends each row to `found`. A row with `action: 'make-page'` must go to `copy`. |
| Copy of a found feed | reuse | crates/api/ui/app.js | `copy` near line 1696 reads the copy preview and gives `onPick`, as ADR 0297 items 8 to 12 need. |
| Found release step | reuse | crates/api/ui/app.js | `found` near line 1719 stays for the rows of the group "Releases on Music Index". |
| Page search groups | reuse | crates/api/ui/addfeeds.js | `addPageSearchGroups` near line 54 gives `action: 'make-page'` or `action: 'add'` for each publisher row. |
| Group rows | extend | crates/api/ui/app.js | The publisher rows near line 1790 call `pick(row, true)`. They must give the row action to `pick`, or call the correct function. |
| Add sheet tests | extend | crates/api/ui-tests/addfeeds.test.mjs | Add the tests of this task. |

## Rules

1. Read `AGENTS.md`, finding 189, ADR 0297 items 6 to 21 and ADR 0298 items 1 to 14.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. A row of the group "Publisher feeds on Music Index" with `action: 'make-page'` opens the form of a new page of the role of the sheet, with the values of that publisher feed (ADR 0297 items 8 to 12 and 19 to 21). It does not open the step "‹ Results · {title}".
2. A row with `action: 'add'` (the mark "Yours") adds the feed as now (ADR 0297 item 6).
3. A row of the group "Releases on Music Index" goes to the found release step as now.
4. Put the choice of the step in a pure function in `addfeeds.js`, so that a Node test can examine it. `pick` calls that function.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/api/ui-tests/addfeeds.test.mjs`:

- The step function gives "copy" for a publisher row with `action: 'make-page'`. The test fails if it gives the found release step.
- The step function gives "add" for a publisher row with `action: 'add'`.
- The step function gives the found release step for a row of the group "Releases on Music Index".

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` against TestRelay: in the sheet "Find an artist page", select a publisher row of Music Index. The form of a new artist page opens with the title of that feed in "Name". Both themes, 1280 px and 390 px.

Human, for the operator, on the desktop with the collection tj: **Make an Artist Page** on a group of "No artist yet", search "elija", and select "Elijah Lied". The form of a new artist page opens with the name Elijah Lied.
