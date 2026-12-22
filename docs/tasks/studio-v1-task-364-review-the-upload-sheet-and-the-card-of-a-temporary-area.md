# Studio v1 Task 364: Review, The Upload Sheet And The Card Of A Temporary Area

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), part 201e. The person had no way from the temporary area to the upload of the files.

Decision: [ADR 0360](../adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) items 3, 4, 7 and 10. Read it first. It owns each rule and each text of this task. [ADR 0359](../adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 14 to 16 own the upload sheet, and [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) owns the Warning of a missing file.

Priority: second of four, after [task 363](studio-v1-task-363-a-write-to-a-temporary-area-with-a-final-address.md). The main session reviews and commits the task.

Status: open.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. Add no new color, dimension or marker: use the classes of the host card and of the upload sheet. No feed rule in the UI (ADR 0065). `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it. The mockups a to d are in `.studio-dev/mockup-201/`. They are not in Git. ADR 0360 applies where a mockup and the ADR are different.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| File reads | extend | crates/core/src/feed_reads.rs | `gather` near line 371 reads each file address of a draft and records 404 and 410 as a missing file. An address below the final address of the area must first look for the file in the area. |
| Missing file findings | reuse | crates/core/src/missing_file.rs | `fields` near line 21 and `findings` near line 121 make the Warning from the facts. |
| Review rows | reuse | crates/core/src/review.rs | `missing_file_rows` near line 2590 gives the Warning rows of Review. |
| Upload session | extend | crates/core/src/manual_upload.rs | `start`, `view`, `package`, `write_zip`, `check_package` and `check_upload` give the session, the .zip file and **Check**. The area must get the parts of a site that keeps the names. |
| Session routes | extend | crates/api/src/routes.rs | `start_manual_upload_session` near line 7242 and `get_manual_upload_session` near line 7264. The flag `folder_upload` near line 7291 selects the sheet. |
| Zip response | reuse | crates/api/src/media.rs | `upload_response` near line 960 sends the .zip file as a stream. |
| Upload sheet model | extend | crates/api/ui/manualupload.js | `uploadSheetModel` near line 61 selects the actions of the sheet. |
| Upload sheet | extend | crates/api/ui/editor.js | The sheet near lines 2979 and 3058 loads the session and shows **Download as .zip** and **Check**. |
| Host card model | extend | crates/api/ui/hostcard.js | `hostCardModel` near line 33 gives **Move All Releases…** to each temporary area. |
| Host card editor | extend | crates/api/ui/app.js | The field "Final public address" and its text near lines 4049 and 4197. |
| Card model tests | extend | crates/api/ui-tests/hostcard.test.mjs | The test "the host card gives its primary button from its condition". |
| Sheet model tests | extend | crates/api/ui-tests/manualupload.test.mjs | The tests of the sheet actions. |
| File actions | extend | crates/core/src/host_files.rs | The add near line 254 gives the public address of the new file to `pipeline::confirm_new_file`, which requests it. An add or a move in the area must keep the size check and make no request. |
| Folder upload | reuse | crates/core/src/manual_upload.rs | `temporary_base` gives the final public address of an area. |
| User guide | extend | docs/user-guide/hosts.md | The text of the temporary area. |

## Rules

- The core decides if an address has a file. The UI calculates nothing (ADR 0065).
- An address below the final address has a file when the area has the file at that path. It also has a file when the site gives the file at that address at that time (item 3).
- The read of an address that is not a file in the area uses the guard of ADR 0057 on a server.
- The .zip file is a stream, and Studio does not keep it (ADR 0359 item 21).
- A temporary area with no final public address keeps **Move All Releases…** and gets the line of item 10.

## Work

1. The core: this part applies to a feed on a temporary area with a final public address. Each address below that address is a file in the area or a read of the site (item 3). An address with no file in the two places gives the Warning of ADR 0352.
2. The core and the API: the upload session of the area gives each file of the write at the path of its final address, **Download as .zip** and **Check** (item 4).
3. The UI: after the write, the sheet "Upload it yourself · {host}" opens with the parts of a site that keeps the names.
4. The UI model: the primary button of item 7, and the two texts of item 10.
5. The user guide: the steps from the write to **Check**.
6. The core: an add, a move or a rename of a file in an area with a final public address makes no request to that address. The size check on the area stays. Choice of the main session, from the review of task 363: the file is not public before the upload, as in ADR 0360 item 2.
7. Examine what the mark and the notice of a change from outside show for a feed on the area between the write and **Check**. The UI asks for that check after each write (`OUTSIDE_RECHECK` in `crates/api/ui/app.js`). Change nothing there. Give the result in the report.

## Acceptance Criteria

Mechanical:

1. A core test: Review gives the Warning for an address below the final address with no file in the area and a 404 from the site.
2. A core test: Review gives no Warning for a file that is in the area, and the site gets no request for it.
3. A core test: Review gives no Warning for a file that is not in the area and that the site gives.
4. A core test: the package of the area has each file of the write at the path of its final address, and each entry uses the method STORE.
5. A server test: the session of a feed on the area gives the parts of a site that keeps the names, and the .zip route gives the files.
6. A Node test: the card model gives **Check the Upload** for a temporary area with a final public address. It gives **Move All Releases…** with the line of item 10 for an area with no address.
7. A Node test: the sheet model gives **Download as .zip**, the upload step and **Check** for the area on a server.
8. A core test: an add of a file to an area with a final public address passes, and the test server of that address gets no request (`TestServer::total_requests`).
9. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual:

1. The card of the temporary area with a final address and with no final address, at 1280 px and at 390 px.
2. The sheet "Upload it yourself · {host}" of the area after a write, at 1280 px and at 390 px.
3. The fit check at 390 px and 761 px, and `$edges()` of `tools/drive-ui.mjs`, pass for the card and the sheet.

The main session does the visual checks. A run that cannot do them reports them as open.

## Report

Give each changed file, the result of each criterion, the result of work step 7, and each rule that you could not build as written.
