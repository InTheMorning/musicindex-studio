# Studio v1 Task 353: The Line Under A File Field

Source: [UI findings 198 and 199](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 5, 7, 8, 10, 11, 12 and 29, in the UI. [ADR 0301](../adr/0301-a-changed-field-has-an-undo-button.md) for the Undo of a field, [ADR 0065](../adr/0065-the-core-applies-each-feed-rule.md) for the split of the core and the UI, and [ADR 0042](../adr/0042-ui-models-with-node-tests.md) for the model modules.

Priority: after task 352. The main session reviews and commits the task. Task 354 adds the Files sheet.

Status: built. The visual checks passed on 2026-12-18.

Main session choice, 2026-12-18: the UI has no value of the hosted version. Thus the old address of item 8 is the value of the field when the field gets the focus. **Undo** of item 11 puts back that value with the change function of the field, removes the move, and closes the line. This gives the same result as the Undo button of ADR 0301 when the field had no change before.

Main session choice, 2026-12-18: the Warning of item 29 shows in Review only, from the key `file_moves` of the diff. Task 352 gives it there.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text field with an address | extend | crates/api/ui/editor.js | `TextField` near line 88. Its blur repairs a short address. The line of this task comes after that repair, in the children of the field. |
| Field body with its lines | reuse | crates/api/ui/app.js | `Field` near line 583 gives the lines `.hint` and `.field-error`. |
| File pick of a field | extend | crates/api/ui/editor.js | `useFilePick` near line 970 serves each file field: the enclosure, the cover, an image, the track image, the image of a show and a lyrics file. Its result `pick` goes to each field. Add the missing-file finding of the field and the address question to this one place. |
| File field components | reuse | crates/api/ui/editor.js | `Enclosure` near line 449, `PickedImageField` near line 1248, `PickedFileField` near line 1259. |
| Context of the file fields | extend | crates/api/ui/editor.js | `PickerContext` near line 917 and its provider in `AlbumEditor` near line 6756. Add the feed check result and the action of a finding button. |
| Feed check of the page | reuse | crates/api/ui/app.js | `useFeedCheck` near line 2841. `AlbumEditor` gets it as `check`. The button action is `pressFinding` near line 3107, which `AlbumEditor` gets as `onPressFinding`. |
| Rows of the feed check | reuse | crates/api/ui/feedcheck.js | `checkRows` gives the row and its action for each finding. Use the same row for the button under the field. |
| Undo of an operation | reuse | crates/api/ui/draft.js | `recordOperation` near line 382. An example is at editor.js near line 3779. |
| Review rows of a missing file | extend | crates/api/ui/review.js | `missingFileRows` near line 599, shown in editor.js near line 2712. Add `fileMoveRows` in the same form. |
| Warning line of a field | reuse | crates/api/ui/styles.css | `.field-warning` and `.field-note` near line 429 and 441. `.notice.missing-file` of task 351 for a Review row. |
| API client | reuse | crates/api/ui/app.js | `api` near line 241. |
| File address routes | reuse | crates/api/src/file_address.rs | Task 352: `POST /api/v1/feeds/{id}/file-address`, `POST` and `DELETE /api/v1/feeds/{id}/file-moves`, each with the body `{ "old": ..., "new": ... }`. |
| Address field state | new | crates/api/ui/fileaddress.js | Searched editor.js, feedcheck.js, review.js, changemark.js and address.js: no module gives the state of a line under a file field. A new model module with Node tests keeps the logic out of Preact (ADR 0042). |

## Rules

1. Read `AGENTS.md` and ADR 0352 items 5 to 12 and 29. Then read ADR 0301, ADR 0065 and ADR 0042.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core gives each condition: `movable`, `status` and `index_has_old` from the route, and the level, the text and the repair of the finding. The UI only selects the line from these facts (ADR 0065). No feed rule in the UI (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
6. Do not change a Rust file, except when an API answer does not give a fact that this task needs. Then stop and report.

## Work

1. A new model module `crates/api/ui/fileaddress.js` with Node tests in `crates/api/ui-tests/fileaddress.test.mjs`. It has no Preact and no browser state. It gives:
   - `missingFileFinding(findings, field, entry, url)`: the finding `missing_file` of a field, when its `field` path, its `entry` and its `url` agree with the field and its current value. Else null.
   - `addressLine(state)`: the line under a changed address field, from the old address, the new address, the facts of the route and the move state. The result names the texts, the level and the buttons:
     - No line when `old` is equal to `new`, and when the facts are not read yet.
     - When the draft has the move: "Was: {old}" and "Studio moves the file to this address with the next write." with **Keep It There**.
     - When `status.kind` is `missing`: the Warning "No file at this address. Apps get an error." with "Was: {old}", **Move the File** only when `movable` is true, and **Undo** (items 10 and 11).
     - When `movable` is true and the status is not missing: "Was: {old}" and the question "Move the file to the new address?" with **Keep It There** and **Move the File** (items 7 and 8).
     - Else no line (item 12).
2. Each file field shows the line of a missing file (item 5) under the field, with the mark of a Warning. The text is the `reason` of the finding, for example "Not on the file host (404)". The button is the repair of the finding: **Upload the File** for `upload_the_file`, and **Choose a File…** for `choose_a_file`. Each button does the same action as the button of the row in the sheet "Feed check". The line goes away when the field value is not the address of the finding.
3. When the person leaves a file address field with a changed address, the field sends `POST /feeds/{id}/file-address` with the old address of the main session choice and the new address. The request goes after the repair of a short address. A newer change of the field cancels the line of an older request. An answer `stale_revision` gives no line, and the next blur asks again.
4. The field shows the line of Work item 1 below the field:
   - **Move the File** sends `POST /feeds/{id}/file-moves`, then shows the new state. It records an operation in the undo history: its undo sends `DELETE /feeds/{id}/file-moves`, and its redo sends `POST` again.
   - **Keep It There** sends `DELETE /feeds/{id}/file-moves` when the draft has the move, and closes the line. The address stays.
   - **Undo** sends `DELETE /feeds/{id}/file-moves` when the draft has the move, puts back the old address with the change function of the field, and closes the line.
   - After each request, call `onOpsChanged` of `PickerContext`, so the other views of the operations read them again.
   - An error shows in the line, with the step of ADR 0222: the action, one step, and the raw error in a closed fold.
5. Review shows each row of `diff.file_moves` as a Warning notice in the same form as a missing file row: the alert icon, then one span with the old address in a code element and the text of the row. The row has no button. Add `fileMoveRows(rows)` to `review.js`, with a Node test.
6. The lines and their buttons work from the keyboard (ADR 0010). Each button has a name that names the file, for example "Move the File: the audio file", from `FIELD_NOUN`. The line has `role="status"`.
7. The line fits at 390 px. Its buttons wrap below the text. Use the existing classes. Add a class only when no existing class fits.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- No feed rule in the UI (ADR 0065).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each labeled button has one of the roles of ADR 0037. **Move the File** and **Upload the File** are actions. **Keep It There**, **Undo** and **Choose a File…** are ordinary buttons.
- Check each changed UI file with a `.mjs` copy and `node --check`, because `node --check` does not read a template in a `.js` file of this folder.
- Run `tools/node --test crates/api/ui-tests/`, `cargo test -p studio-api` and `bash tools/gate.sh`.

## Acceptance Criteria

Mechanical:

- A Node test: `missingFileFinding` gives the finding when the field, the entry and the URL agree, and null when the value of the field is a different address.
- A Node test: `addressLine` gives no line for an equal address and for facts that are not read.
- A Node test: `addressLine` gives the question with **Keep It There** and **Move the File** for a movable change with the status present or unknown.
- A Node test: `addressLine` gives the Warning with **Move the File** and **Undo** for a movable change with the status missing, and the Warning with **Undo** only for a change that is not movable.
- A Node test: `addressLine` gives no line for a change that is not movable with the status present.
- A Node test: `addressLine` gives the moved state with **Keep It There** when the draft has the move.
- A Node test: `fileMoveRows` gives one Warning row for each row of the diff, with its old address and text.
- The existing tests pass, or a test changes only where ADR 0352 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`, at 1280 px and 390 px in both themes:

- The audio file field of a missing file with **Choose a File…**, and with **Upload the File**.
- The question under a changed address field, the moved state, and the Warning of a new address with no file.
- The Review row of a move with the Warning of item 29.

## Implementation Check

Sol built the task. The main session added `fileaddress.js` to the served UI files in `crates/api/src/ui.rs`, because the API serves only the files of that list.

Changed files:

- `crates/api/ui/fileaddress.js` and `crates/api/ui-tests/fileaddress.test.mjs`: the model of the line and its tests.
- `crates/api/ui/editor.js`: the line under each file field, the requests and the Review row of a move.
- `crates/api/ui/review.js` and `crates/api/ui-tests/review.test.mjs`: `fileMoveRows` and its test.
- `crates/api/ui/styles.css`: the line and the gap of its Warning icon.
- `crates/api/src/ui.rs`: the served file.

The independent review of 2026-12-18 found three defects. The main session confirmed them and corrected them:

1. **Keep It There** after **Move the File** left the move in the undo history. Now it removes that step with `forgetOperation`.
2. and 3. A late answer `stale_revision` kept a retry state that stopped the next request or changed the old address of a later edit. Now the field sends the request one more time at once, and keeps no retry state.

The walk found two layout defects. The main session corrected them:

- The Warning icon of the line touched its text. The line now has a gap of 6 px.
- In Review, the old address and the Warning text were one line. The old address is now a separate line "Old address:".

Visual check, 2026-12-18: the main session walked the UI in headless Chromium with a temporary ignored API test. The test served a feed with scripted file reads and a scripted Music Index, because the desktop reads refuse a loopback address (ADR 0057). The walk did not go into the commit. It examined these states in the dark and light themes at 1280 px and 390 px:

- The audio file field of a missing file with **Upload the File**. **Choose a File…** shows in Review for the second track.
- The question after a change on the same file host, the moved state after **Move the File**, and the closed line after **Keep It There**.
- The Warning "No file at this address. Apps get an error." with **Undo**, and the old address after **Undo**.
- No line for a new address on a different host (item 12).
- The Review row of item 29 with the old address.

Each `$fit()` and each fit check at 390 px and 761 px gave no finding. The console had no error.

Known limit: the old address is the value at the focus. After **Keep It There**, a second change uses the kept address as the old address. That address is not a library file, so the line gives no **Move the File**.

Results: `tools/node --test crates/api/ui-tests/*.test.mjs` passed with 1391 tests. `cargo test -p studio-api` passed. `bash tools/gate.sh` passed.
