# Studio v1 Task 365: Keep This File Host

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), part 201e. The operator wants an easy change from the temporary area to "Upload it yourself".

Decision: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 66 to 68. Read it first. It owns each rule and each text of this task. Items 6, 9, 10, 40 and 66 of that ADR own the `manual` file host that keeps the names and the card menu. In the text below, an item number with no ADR is an item of the archived ADR 0360. The item map of ADR 0366 gives the new item.

Priority: third of four, after [task 364](studio-v1-task-364-review-the-upload-sheet-and-the-card-of-a-temporary-area.md). The main session reviews and commits the task.

Status: built on 2026-12-22. The section "Result" gives the checks and the open point.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. Add no new color, dimension or marker. No feed rule in the UI (ADR 0065). `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it.

## Result Of The First Examination

The main session examined the place of the files on 2026-12-22, with the code search `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T134123Z-10.txt`.

- The default of the server is `--hold-assets off` (`crates/server/src/config.rs` near line 180). After a write, the folder `temporary/` of the user folder holds the only copy of each audio file and each picture.
- A `manual` file host on a server has no folder. Its upload package reads the media from the release library (`package` in `crates/core/src/manual_upload.rs` near line 1432).
- Thus a change of the stored kind to `manual` can lose each file that the person did not upload yet.

ADR 0360 item 9 has the technical choice: the stored kind stays `temporary`, and the configuration gets the mark `kept`. The folder does not move. Do not change the kind and do not move a file.

Choices of the main session, which the operator can change:

- The name field of the sheet starts with the host name of the final public address, for example `example.com`. It is a start value only, and the person can change it.
- The button of the sheet has the label **Keep This File Host**. **Cancel** closes the sheet.
- The sheet has two lines above the field, which say what the change does. ADR 0360 item 9 has the text. The walk of the first build showed a sheet with only a name field, and a person could not see the result of the button.
- The card of the kept file host names its address "Public address", as the cards of the other file hosts do. The form keeps the label "Public address of the folder". At 390 px, the long label left a column of 3 to 4 characters for the address.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector update | extend | crates/api/src/routes.rs | `update_connector` near line 2193 changes the name, the config and the address of a file host. The new route sets the name and the mark `kept`. A kept file host refuses an empty public address. |
| Connector rows | reuse | crates/core/src/collection.rs | The collection stores the name and the config of each connector. The change is one update of the row. |
| Kept mark | extend | crates/core/src/connector.rs | `is_expired_temporary` near line 472 reads a mark of the config of the area. Add a function that gives true for the mark `kept`. |
| Temporary area sweep | extend | crates/api/src/temporary.rs | `sweep` near line 77 deletes the files of the area after 7 days. It ignores a kept file host. |
| Storage limit | reuse | crates/api/src/workspace.rs | `ServerRules` near line 549 counts the files of the user folder against `storage_limit`. |
| Host card model | extend | crates/api/ui/hostcard.js | `hostCardModel` near line 33 builds the menu. Add **Keep This File Host** after **Edit**. The model also gives if the file host is kept, and the words of a kept file host. |
| File hosts page | extend | crates/api/ui/app.js | The sheets of a host card. Add the sheet of item 9 with the name field and one button. The card and the form near lines 4072 to 4255 show the words of the area. A kept file host gets the words of "Upload it yourself" from the model. |
| Sweep tests | extend | crates/api/src/tests.rs | `the_sweep_keeps_the_drafts_and_expires_the_area_after_7_days` near line 20645. |
| Card model tests | extend | crates/api/ui-tests/hostcard.test.mjs | The tests of the card menu. |
| User guide | extend | docs/user-guide/hosts.md | The text of the temporary area. |

## Rules

- **Keep This File Host** changes no feed (the third invariant of ADR 0360). Each feed keeps its GUID, its address and the path of each file, and no draft changes.
- The change needs no Review (item 9).
- The menu item shows only on a temporary area with a final public address (item 8).
- After the change, the account can add no new temporary area (item 9, technical choice). The picker does not show the type, as for an account with an area.
- A kept file host shows no text about 7 days: not on its card, not in its form and not in Review.
- Each write, the upload sheet, the .zip file and **Check** of the file host work as before the change.
- The sheet is a sheet of Studio, not the browser box `confirm()` (musicindex ADR 0085 R-CONFIRM-1).

## Work

1. The core: a function that gives true for a kept file host.
2. The API: the route `POST /api/v1/connectors/{id}/keep` with the name. It refuses the desktop and a file host that is not a temporary area. It also refuses an area with no final public address, an expired area and an empty name. It sets the name and the mark in one update, and it changes no feed and no draft.
3. The API: **Edit** of a kept file host refuses an empty public address.
4. The server: the sweep ignores a kept file host. The storage limit counts its files, because they are in the user folder.
5. The UI model: the menu item of item 8, only for an area with a final public address that is not kept. For a kept file host, the model gives the type words of "Upload it yourself" and the field label "Public address of the folder", and no text of the area.
6. The UI: the sheet of item 9, and the card and the form of a kept file host. Find each place that shows a text of the area for the kind `temporary`, and give a kept file host the words of "Upload it yourself" there.
7. The user guide: the change and its result.

## Acceptance Criteria

Mechanical:

1. A core or server test: after the change, each feed of the area has the same GUID, the same address and the same path of each file. No feed has a new draft change.
2. A server test: after the change, the connector has the new name, the mark `kept` and the final address as its public address. A write to it succeeds, and its upload package has the files of the write.
3. A server test: the sweep after 7 days deletes no file of the changed file host, and the file host is not expired.
4. A server test: the route refuses a temporary area with no final public address, and **Edit** refuses an empty public address for a kept file host.
5. A server test: after the change, the add of a temporary area gives 409 `temporary_exists`.
6. A Node test: the card model gives **Keep This File Host** after **Edit** for an area with a final public address. An area with no address and a kept file host do not get the item. A kept file host gets no text of the area.
7. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual:

1. The card menu with **Keep This File Host**, at 1280 px and at 390 px. The menu is open in the 390 px screenshot.
2. The sheet of item 9, at 1280 px and at 390 px.
3. The card and the form of the kept file host, at 1280 px and at 390 px.
4. The fit check at 390 px and 761 px, and `$edges()` of `tools/drive-ui.mjs`, pass for the sheet.

The main session does the visual checks. A run that cannot do them reports them as open.

## Result

Built on 2026-12-22. ChatGPT (`gpt-6.2-sol`) wrote the code, and `gpt-6.3-astra` reviewed the diff. The main session corrected the confirmed review findings, walked the screens and ran the gate.

Review findings and their results:

| Finding | Result |
| --- | --- |
| The files of a removed kept file host stay in the folder, and a new temporary area deletes them after 7 days. | Not changed. The behavior of **Remove** is older than this task. ADR 0360 has it as an open point. |
| The full sheet walk does not open the new sheet, because its entry needs the data set `temporary-area`. | The walk of this task ran the entry with a server and an area with a final address. The next fit walk of a candidate needs that case. |
| The address check accepted `https://` with no host name. | Corrected with a test. The check applies to each file host. |
| The direct file route had no storage limit check for the area. | Corrected with a test. |
| The test of the 7 days did not examine a file from before the change. | Corrected. |
| The sheet heading used title case. | Corrected: "Keep this file host". |
| The form of the kept file host had no required mark on the address. | Corrected. |
| Three error texts used "Enter". | Corrected to "Type". |

The main session also found that **Edit** changed the name before it refused an address. The route now examines the address first.

Screens walked with `tools/drive-ui.mjs`, at 1280 px and at 390 px: the card of the area, its menu, the sheet with a name and with no name, the card of the kept file host, its menu, its form with values and with no address, and Review of a page on the kept file host. The fit check at 390 px and 761 px and `$edges()` gave no finding.

Places examined for the same defects: each place of the UI and of the API that reads the kind `temporary`, each text with "7 days", and each check before a write in the **Edit** route of a file host.

Open for a person: the check of the change on the deployed server with a real site, together with Server item 18 of the [operator human checks](../runbooks/operator-human-checks.md).

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
