# Studio v1 Task 365: Keep This File Host

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), part 201e. The operator wants an easy change from the temporary area to "Upload it yourself".

Decision: [ADR 0360](../adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) items 8 and 9. Read it first. It owns each rule and each text of this task. [ADR 0359](../adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 8 and 29 own the `manual` file host that keeps the names and the card menu.

Priority: third of four, after [task 364](studio-v1-task-364-review-the-upload-sheet-and-the-card-of-a-temporary-area.md). The main session reviews and commits the task.

Status: open.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. Add no new color, dimension or marker. No feed rule in the UI (ADR 0065). `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it.

## Examine First

The section "Open Points" of ADR 0360 has the point "The place of the files of the changed file host on the server". Do this step before the code, and report the result before part 2 of the work.

- The search of 2026-12-22 gives an inference: a `manual` file host on the server has no folder of its own. `package` in `crates/core/src/manual_upload.rs` near line 1432 reads the media from the release library and the feed bytes from the session.
- Find where each file of a feed on the area is after a write: only in the folder `temporary/`, or also in the release library.
- Give the files that the person can lose when the server deletes the folder `temporary/` after the change. If there is such a file, stop and report. The main session then decides where the files go.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector update | extend | crates/api/src/routes.rs | `update_connector` near line 2193 changes the name, the config and the address of a file host. It has no change of the kind. |
| Connector rows | extend | crates/core/src/collection.rs | The collection stores the kind and the config of each connector. Add the change of the kind in one transaction. |
| Temporary area sweep | extend | crates/api/src/temporary.rs | `sweep` near line 77 deletes the files of the area after 7 days. It must not delete a file of the changed file host. |
| Storage limit | reuse | crates/api/src/workspace.rs | `ServerRules` near line 549 counts the files of the user folder against `storage_limit`. |
| Host card model | extend | crates/api/ui/hostcard.js | `hostCardModel` near line 33 builds the menu. Add **Keep This File Host** after **Edit**. |
| File hosts page | extend | crates/api/ui/app.js | The sheets of a host card. Add the sheet of item 9 with the name field and one button. |
| Sweep tests | extend | crates/api/src/tests.rs | `the_sweep_keeps_the_drafts_and_expires_the_area_after_7_days` near line 20645. |
| Card model tests | extend | crates/api/ui-tests/hostcard.test.mjs | The tests of the card menu. |
| User guide | extend | docs/user-guide/hosts.md | The text of the temporary area. |

## Rules

- **Keep This File Host** changes no feed (the third invariant of ADR 0360). Each feed keeps its GUID, its address and the path of each file, and no draft changes.
- The change needs no Review (item 9).
- The menu item shows only on a temporary area with a final public address (item 8).
- After the change, the user can add a new temporary area (ADR 0122 item 9).
- The sheet is a sheet of Studio, not the browser box `confirm()` (musicindex ADR 0085 R-CONFIRM-1).

## Work

1. The step "Examine First".
2. The core and the API: a route that changes the area into a `manual` file host that keeps the names. The final address becomes the public address of its folder (item 8).
3. The server: the sweep deletes no file of the changed file host, and the storage limit counts its files (item 9).
4. The UI: the menu item of item 8 and the sheet of item 9.
5. The user guide: the change and its result.

## Acceptance Criteria

Mechanical:

1. A core or server test: after the change, each feed of the area has the same GUID, the same address and the same path of each file. No feed has a new draft change.
2. A server test: the connector has the kind `manual`, keeps the names, and has the final address as its public address.
3. A server test: the sweep after 7 days deletes no file of the changed file host.
4. A server test: the route refuses a temporary area with no final public address.
5. A server test: after the change, the user can add a new temporary area.
6. A Node test: the card model gives **Keep This File Host** after **Edit** for an area with a final public address. An area with no address does not get the item.
7. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual:

1. The card menu with **Keep This File Host**, at 1280 px and at 390 px. The menu is open in the 390 px screenshot.
2. The sheet of item 9, at 1280 px and at 390 px.
3. The fit check at 390 px and 761 px, and `$edges()` of `tools/drive-ui.mjs`, pass for the sheet.

The main session does the visual checks. A run that cannot do them reports them as open.

## Report

Give the result of "Examine First", each changed file, the result of each criterion, and each rule that you could not build as written.
