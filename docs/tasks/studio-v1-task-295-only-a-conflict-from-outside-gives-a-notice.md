# Studio v1 Task 295: Only A Conflict From Outside Gives A Notice

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0315](../adr/0315-only-a-conflict-from-outside-gives-a-notice.md). Source: finding 119 of [the UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done. The main session did the visual walk with the real `studio-desktop` binary and a local file host. After a take, Overview has no notice and no tile mark. The notice with **Show the List** shows in Light, in Dark and at 390 px.

Main-session corrections:

- After a take with the result `taken`, the feed list did not load again, so the tile kept the old title. `useOutsideChecks` now calls `onListChanged` after `taken` and `merged`. A Node test in `outsidecheck.test.mjs` is the guard.
- The grep of criterion 3 also finds the start step `take_outside_change`, a variable in `page_change.rs` and the button **Show What Changed** of the conflict notice (ADR 0269). Each stays by ADR 0315 item 7 or by ADR 0269.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Start notice model | extend | crates/api/ui/outsidecheck.js | `startNotice` keeps only the text of the feeds that wait for a choice. |
| Overview notice | reuse | crates/api/ui/app.js | The notice with **Show the List** stays. Only the notice with **What Changed** goes. |
| Start step | reuse | crates/core/src/pipeline.rs | `take_outside_change` and `take_outside_change_public` keep each case. Only the record calls go. |
| Collection migrations | extend | crates/core/src/collection.rs | Migration 64 at the end of `MIGRATIONS` removes the two tables. |

## Changes

### Core (`crates/core`)

1. `pipeline.rs`: remove `record_start_change` and each call of it. Remove each read of `outside_copy` in `take_outside_change` and `take_outside_change_public` that only feeds the record. Keep each result: `taken`, `merged`, `choose` and `same`.
2. `outside.rs`: `record_read` and `record_write` no longer call `set_outside_copy`. Remove the test `read_and_write_replace_the_saved_outside_copy`.
3. `collection.rs`: remove `set_outside_copy`, `outside_copy`, `clear_outside_changes`, `add_outside_change`, `outside_changes`, `outside_change`, the type `OutsideChangeRecord`, and the `DELETE FROM outside_copies` and `DELETE FROM outside_changes` lines of the feed delete. Add migration 64 at the end of `MIGRATIONS`: `DROP TABLE IF EXISTS outside_changes; DROP TABLE IF EXISTS outside_copies;`. Do not change migrations 1 to 63, `SHIPPED_MIGRATIONS` or its hash. Remove or change each test that uses the removed functions. Add the test of ADR 0315 "Mechanical Guards" item 3. Name ADR 0315 item 5 in its failure message.
4. `tests/pipeline.rs`: remove the assertions on the copy and on the records. Keep the assertions on the results of the start step.

### API (`crates/api`)

5. `lib.rs` and `routes.rs`: remove the routes `/outside/start`, `/outside/changes` and `/outside/changes/{id}` and their functions `start_outside_session`, `outside_changes` and `outside_change_lines`.
6. `src/tests.rs`: remove the tests of these routes.

### UI (`crates/api/ui`)

7. `outsidecheck.js`: `startNotice(feeds, takes)` gives `null` when no feed waits for a choice. It gives `{ chooseText, feeds, choose }` otherwise, with the text of ADR 0315 item 2. Remove `completedText` and `completed`. Remove `outsideChangeRow` and `outsideChangeSheetTitle`, and each other function that only the removed sheets use.
8. `app.js`: remove the notice with **What Changed**, the states `whatChanged`, `outsideRecords` and `outsideRecord`, the sheet "What changed outside Studio" and the read-only sheet of one change. Remove the call of `/outside/start` in `useOutsideChecks`. Remove the names that are then not used from the import of `./outsidecheck.js`. Keep the notice with **Show the List**.
9. `ui-tests/outsidecheck.test.mjs` and `ui-tests/movelink.test.mjs`: remove the tests of the removed functions. Change the tests of `startNotice` to ADR 0315 items 1 and 2. Add the test of ADR 0315 "Mechanical Guards" item 2: no UI module has the text `What Changed` or `/outside/changes`. Name ADR 0315 in each failure message.
10. `tools/sheets.json`: remove each entry of the removed sheets.

Do not change any other behavior. Do not change the start step cases of ADR 0288 items 2 to 5.

## Acceptance Criteria

Mechanical:

1. `tools/node --test crates/api/ui-tests/*.test.mjs` passes.
2. `cargo test --workspace`, `cargo clippy --workspace --all-targets` and `cargo fmt --check` pass.
3. `grep -rn 'outside_copy\|outside_change\|What Changed\|outside/start' crates tools` finds only migration 63, migration 64, the new guard tests and the test of item 3.
4. `startNotice` gives `null` for a list with only `taken` and `merged` feeds (ADR 0315 item 1).

Visual (the main session does these with the harness):

1. Overview after a start step that took a feed: no notice, and no mark on the tile.
2. Overview with a feed that waits for a choice: the warning notice with **Show the List**, in Dark and in Light.

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.
