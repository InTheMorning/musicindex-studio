# Studio v1 Task 364: Review, The Upload Sheet And The Card Of A Temporary Area

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), part 201e. The person had no way from the temporary area to the upload of the files.

Decision: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 39, 61, 63 and 64. Read it first. It owns each rule and each text of this task. Items 13 to 16 and 45 of that ADR own the upload sheet, and [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) owns the Warning of a missing file. In the text below, an item number with no ADR is an item of the archived ADR 0360. The item map of ADR 0366 gives the new item.

Priority: second of four, after [task 363](studio-v1-task-363-a-write-to-a-temporary-area-with-a-final-address.md). The main session reviews and commits the task.

Status: built. The check on a real site is open, in the [operator human checks](../runbooks/operator-human-checks.md).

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

## Corrections After The Review

The independent review of 2026-12-22 gave these defects. The main session confirmed each one in the code. Correct only these four. Keep each other part of the working tree diff.

1. The .zip of an area reads a removed file. On a server with `--hold-assets off`, `pipeline::remove_sent_assets` removes the library file after the write. `manual_upload::package` gives the saved package, and each media entry has a `source` path in the library. Correction: for a temporary area with a final public address, each entry with a `source` reads the file in the area at the path of the entry. Examine the path with `connector::relative_path`, and do not use the stored `source` path. Do not hold a full audio file in memory. The SHA-256 comparison stays.
2. A second write drops the files that the person did not upload. `manual_upload::record_folder_package` replaces the saved package. Correction: the new package keeps an entry of the saved package when all of these conditions are true: the new package has no entry with that path, the setting `host_checks_{connector}` does not record `true` for that path, the entry has no `pointer_url`, and the file host still has a file at that path. This applies only to a temporary area with a final public address. A folder file host keeps the rule of its test `a_folder_upload_check_keeps_only_the_files_of_its_last_write`, because its folder holds each file and the person uploads the folder. Technical choice of the main session, 2026-12-22.
3. Review skips an address below the final address that gives no safe path in the area, for example a segment with `%2F`. Correction: `feed_reads::TemporaryFiles::for_feed` keeps such an address as a file that the area does not have, so that Studio reads the site for it.
4. The upload session of an area gives a ticket for an empty .zip when no feed of the session has a saved package. Correction: the session gives `"zip_ticket": null` then, and the sheet model gives no enabled **Download as .zip** with no ticket.

Mechanical criteria of the corrections:

1. A server test with `hold_assets: false`: import `tagged.mp3` and an image into a release on an area with a final public address, and write. The library file is removed. The .zip route gives status 200. Read the answer with the `zip` crate, and compare the name and the bytes of each entry with the files of the area.
2. A server test: the session with `?with=` of two written feeds of the area gives one ticket, and its .zip has the files of the two feeds.
3. A core test for an area with a final public address: after a first write with an audio file and a second write that changes only the title, the saved package has the feed file and the audio file. After a check that finds the audio file at its address, a third write gives a package with no audio file.
4. A core test: an address below the final address with the segment `album%2Ftrack.mp3` gets a request to the site, and a 404 gives the Warning.
5. A server test: the session of a feed of the area with no write gives `zip_ticket` null. A Node test: the sheet model with no ticket gives no enabled download.
6. The tests of the two crates that this task changes pass: `cargo test -p studio-core --test pipeline temporary` and `cargo test -p studio-api temporary`. The Node tests pass. Do not run the full gate.

## Corrections After The Second Review And The Walk

The second independent review of 2026-12-22 examined the four corrections. The main session then walked each screen with `tools/drive-ui.mjs`. A third review examined the corrections below.

Corrected defects:

1. A new feed got the upload package of a removed feed, because SQLite can give the ID of a removed feed again. `Collection::add_feed_in_creation` now removes the package, the held announcement and the address move of its new ID. The test is `a_new_feed_with_the_id_of_a_removed_feed_has_no_upload_package`.
2. An entry that the area keeps from an earlier write kept its old address after a change of the final public address. `manual_upload::record_folder_package` now gives each kept entry the address below the current final address. The test changes the address to a parent folder. The test is `a_kept_file_of_a_temporary_area_follows_a_changed_final_address`.
3. An error of the file read for a kept entry stopped the write after the draft was removed. The write now continues and keeps the entry. Only a file that the area does not have leaves the package. No test: a test cannot make a file permission fault in a safe way.
4. The card of an area with a final address had no way back to the upload sheet and the .zip. **Check the Upload** now opens the sheet "Upload it yourself · {host}" for each feed of the area that has files of a write, and the sheet makes the check at once.
5. The card of an area did not show its final public address. It now has the line "Final public address".
6. In the upload sheet, the result line "{n} of {m} match" had no space, and a rule divided it from its button. The line is now in the block of the button. This applies to each mode of the sheet.
7. A check on a card with no file to check showed "0 of 0 match". The card now shows "Studio has no file to check here yet." This applies also to a folder file host.

Not corrected, with the reason:

- A symbolic link in the area can point to a file outside the area. Only Studio writes the folder of the area, and no API makes a link there. The folder connector has the same behavior.
- A public address can hold a password. This existed before the task.
- The open menu **⋯** of a card gives two axe findings of the shared menu control. `tools/ui-baseline.json` has the same findings for the other menus.

Choices of the main session, 2026-12-22. Each one is open for the operator:

- Review of an area keeps the words of a folder file host: "Studio writes {count} feeds to a folder" and **Write to the Folder** (ADR 0336 item 19). The person does not see a folder. Recommended: the words of "Upload it yourself".
- The card of an area with a final address keeps the line "Kept for 7 days. Pick a real file host to keep your pages." The 7 days of such an area are an open point of ADR 0360.
- The announcement goes out when the feed file is at its address, also when a media file is not there yet (task 363).

The example `crates/desktop/examples/walk_server_rules.rs` runs the API with the rules of a server and a file reader with no network policy, for a walk with a site on a loopback address. It uses the feature `testing` of `studio-api` and `studio-core` as a dev-dependency of `studio-desktop`.

Screens of the walk, each at 1280 px and at 390 px: the card with no final address and its Edit form, the card with a final address, its open menu **⋯**, Review with the Warning of a missing file, the dialogs after the write, the sheet from the card before and after the upload. `$edges()` gave no finding. The fit check at 390 px and 761 px gave no finding for the page, the Review sheet and the upload sheet.

## Report

Give each changed file, the result of each criterion, the result of work step 7, and each rule that you could not build as written.
