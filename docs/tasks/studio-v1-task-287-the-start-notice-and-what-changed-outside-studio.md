# Studio v1 Task 287: The Start Notice And What Changed Outside Studio

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: findings 63 and 64 of the [UI findings](../reviews/2026-11-23-ui-findings.md).
Decision: [ADR 0307](../archive/adr/0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md). Each item number below is an item of ADR 0307, unless the text names a different record.

Status: done. Each packet is done. The walk of 2026-12-04 checked the notice, the sheet "What changed outside Studio", the read-only sheet and a record with no earlier copy, in Light and in Dark at 1280 px and 390 px. The walk data has no local file host, so a fetch patch gave the answers of the outside check, the start step and the records. Rust tests prove the records and the routes. [ADR 0315](../adr/0315-only-a-conflict-from-outside-gives-a-notice.md) removed the notice, the sheets and the records in task 295. Thus the operator check of this task has no object.

- Main session choice (2026-12-04): the read-only sheet uses `DiffView` of `editor.js`, and the route of one record gives the whole Review answer with no generator notice.
- Open point (2026-12-04): the tables `outside_copies` and `outside_changes` have no foreign key to `feeds`. A removed feed keeps its copy, and the routes skip a record of a removed feed. A subsequent change can delete the copy with the feed.

- Main session choice (2026-12-04): the core cannot see the start of a session. The UI calls `POST /api/v1/outside/start` once at each start, before the first start step, and that route deletes the records of the earlier start (ADR 0307 item 9). A load of the page in a browser is a start, as for the start step of ADR 0288 item 1.

The packets change shared files. Run them in this sequence: 287a and 287b. Start packet 287b only after packet 287a is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Read and write records | extend | crates/core/src/outside.rs | `record_read` and `record_write` see each read and each write of a feed. Keep the copy of item 6 there. |
| Schema | extend | crates/core/src/collection.rs | `MIGRATIONS` and the access functions of the collection. |
| Start step | extend | crates/core/src/pipeline.rs | `take_outside_change` and `take_outside_change_public` give `taken` and `merged`. |
| Review lines | reuse | crates/core/src/review.rs | `review(base, draft)` gives the lines of a Review from two files. `changed_places` gives the places for the count. |
| Writer name | reuse | crates/core/src/outside.rs | The writer of a hosted file of ADR 0269. |
| Start route | extend | crates/api/src/routes.rs | `take_outside_change` is the route of the start step. |
| Start notice | extend | crates/api/ui/outsidecheck.js | `startNotice` gives the text of the notice. |
| Notice and list | extend | crates/api/ui/app.js | The notice of Overview and its list sheet. |
| Review line view | reuse | crates/api/ui/review.js | The model of the lines of a Review. |
| Sheet list | extend | tools/sheets.json | The fit walk opens each sheet. |

## Packet 287a: The Copy, The Records And The Routes (Items 6 To 10 And 14, Core And API)

Files: `crates/core/src/collection.rs` (only a new migration at the end of `MIGRATIONS`, its access functions and their tests), `crates/core/src/outside.rs` (only `record_read`, `record_write` and new functions of the records), `crates/core/src/pipeline.rs` (only `take_outside_change` and `take_outside_change_public`), `crates/api/src/routes.rs` (only the start route and two new routes), `crates/api/src/lib.rs` (only the new routes), `crates/core/tests/` and `crates/api/src/tests.rs` (the tests of this packet).

1. A new migration at the end of `MIGRATIONS` adds the copy of item 6 (feed, version, bytes) and the records of item 7 (feed, earlier copy or none, new file, writer or none, count, time). Do not change a shipped migration. Raise no constant of the guard test `a_new_migration_goes_at_the_end_of_the_list`.
2. `record_read` and `record_write` replace the copy of the feed with the bytes and the version of the file (item 6).
3. When the start step gives `taken` or `merged`, the core records one change from outside (item 7). The earlier copy is the copy of item 6 before the step. The count is the count of `changed_places` between the earlier copy and the new file (item 8). A feed with no earlier copy gets a record with no earlier copy and the count 0 (item 10).
4. A new route `POST /api/v1/outside/start` deletes the records of the earlier start (item 9). The UI calls it once at the start, before the first call of the start step. It writes nothing to a file host and changes no draft.
5. `GET /api/v1/outside/changes` gives the records of the last start: the feed ID, the title, the kind words of the feed as the list of ADR 0269 gives them, the count, the writer and whether an earlier copy exists. `GET /api/v1/outside/changes/{record}` gives the lines of `review(earlier, new)` for one record, or an empty list with no earlier copy (item 14).
6. Tests: a read and a write replace the copy; a take records the earlier copy, the new file, the writer and the count; a feed with no earlier copy; the next start deletes the earlier records; the two routes, with a changed title and a changed duration. Each failure message names ADR 0307 with its item and the fix. No test sends a request to a host outside the computer.

## Packet 287b: The Notice And The Sheets (Items 1 To 5 And 11 To 13, UI)

Start after packet 287a is committed.

Files: `crates/api/ui/outsidecheck.js`, `crates/api/ui/app.js` (only the notice of Overview, its list sheet and the new sheets), `crates/api/ui/review.js` (only if the line view needs a read-only form), `crates/api/ui/styles.css` (only if a new sheet needs a style), `tools/sheets.json`, `crates/api/ui-tests/outsidecheck.test.mjs`.

1. `startNotice` gives the texts of items 2 to 4 with the count words of `kindsText`, and the button **What Changed** (item 5). The notice of the feeds that wait for a choice does not change.
2. The UI calls `POST /api/v1/outside/start` once at each start, before the first call of the start step (packet 287a step 4).
2a. **What Changed** opens the sheet "What changed outside Studio" with the records of `GET /api/v1/outside/changes`. Each row gives the title and "{count} changes · {writer}", "1 change · {writer}", or only the count with no writer. A record with no earlier copy says "Studio has no earlier copy" (items 10 and 11).
3. A row opens the read-only sheet "{title}: {count} changes · {writer}" with the lines of `GET /api/v1/outside/changes/{record}`, shown with the Review line view, with "Before" and "After" (item 13). The sheet has **Close** and no **Write**. With no earlier copy, the sheet says "Studio cannot show the changes of this file, because it has no earlier copy."
4. The banner of ADR 0269 item 17 keeps its own list (item 12).
5. Add each new sheet to `tools/sheets.json`.
6. Tests: the four notice texts, the row texts with and without a writer and with no earlier copy, and the title of the read-only sheet. Each failure message names ADR 0307 with its item and the fix.

## Constraints

- The core calculates each difference, and the UI calculates none (ADR 0278 item 70, ADR 0065).
- The records write nothing to a file host and change no draft.
- A read and a write with no edit keep the bytes (ADR 0008).
- A new schema migration goes at the end of `MIGRATIONS` in `crates/core/src/collection.rs`.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true.
- Do not change an existing test so that it asserts new behavior unless ADR 0307 changes that behavior, and name each such assert in the report.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0307 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 287a: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packet 287b: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark. They are open until that check runs.

- Packet 287b: the notice with **What Changed**, the sheet "What changed outside Studio" and the read-only sheet of one feed.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-287-the-start-notice-and-what-changed-outside-studio.md` (this file), the packet named in the note of the run
- `docs/adr/0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md`
- `docs/adr/0288-studio-takes-each-change-from-outside-at-the-start.md`
- `AGENTS.md`, section "Working Rules"
- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for code comments

Goal:
- The steps of the packet named in the note of the run.

Constraints:
- The section "Constraints" of this file.

Do not touch:
- Any file that the packet does not name. `docs/`, `tools/fit-check.mjs`, `crates/api/ui/assets/tokens.json`.

Acceptance criteria:
- The section "Mechanical Acceptance Criteria" for the packet.

Test commands:
- `cargo test -p studio-core`, `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings`, `tools/node --test crates/api/ui-tests/*.test.mjs`, `tools/gate.sh`

At the end, report:
1. files changed
2. tests run
3. behavior changed
4. deviations from task
5. unresolved concerns
