# Studio v1 Task 344: A File Host Edit Moves The Folder Or The Public Address

Source: finding 167 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0348](../adr/0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md) items 1 to 12.

Priority: after task 343. Do part a first, then part b. The main session reviews and commits each part before the next part starts.

Part b uses **Write to the Folder** and the sheet of **Check the Addresses** of ADR 0336 items 19 to 21. The operator accepted these items on 2026-12-16. [Task 347](studio-v1-task-347-write-to-the-folder-and-check-the-addresses.md) builds them. Part b starts after task 347. Part a does not wait.

Status: part a and part b are built.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host card and its Edit form | extend | crates/api/ui/app.js | `HostCard` near line 3575. `startEdit` and `save` send `PUT /connectors/{id}`. |
| Folder chooser | reuse | crates/api/ui/app.js | **Choose Folder…** near lines 970 and 2344. Use the same call for the Folder field. |
| Host update route | extend | crates/api/src/routes.rs | `update_connector` near line 1880 and `set_connector_base_url` near line 1985. |
| File moves on one host | reuse | crates/api/src/routes.rs | `change_host_layout` near line 1769 and `host_layout_move_plan` give a move of files with a change set. Use the same plan form for a list of paths. |
| Copies between places | reuse | crates/core/src/pipeline.rs | `temporary_copy` near line 7644 and `put_uploads_and_copies` near line 7695. |
| Pointer file | reuse | crates/core/src/pipeline.rs | `put_moved_feed_file` near line 7385 and `pointer_bytes` near line 7600 give the pointer file with `itunes:new-feed-url`. |
| Move Review | reuse | crates/api/ui/editor.js | `ReviewSheet` near line 2072 shows a move. **Save the Pointer File** of ADR 0299 item 68 is part of it. |
| Move all releases | reuse | crates/api/src/routes.rs | `move_all_releases` near line 9291, route `/change-sets/move`. It gives one change set for many feeds. |

## Rules

1. Read `AGENTS.md` and ADR 0348. Read ADR 0299 items 7, 64, 68 and 168. Read ADR 0336 items 15 and 19 to 21, and ADR 0339 items 7 and 29.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core applies each rule (ADR 0065). The UI only shows the result.
4. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Part a: A New Folder (Items 1 To 4)

1. In the Edit form of a folder file host, add the field Folder. On the desktop, it has **Choose Folder…**. On a server, it is a text field.
2. When the user selects a different folder, ask the API for a move plan. Show "Studio moves {n} files to this folder. The public addresses stay the same." Below it, the closed row "Show the {n} files" opens the list of the paths. With no files, show "The folder has no files. Nothing moves."
3. **Save** sends the new folder. The API copies each file to the same path below the new folder and compares each copy. Then it deletes each file in the earlier folder, and the host gets the new folder.
4. When a copy fails, delete no file. The host keeps the earlier folder.
5. When the new folder has a different file at one of the paths, move nothing. The error names that file.

## Part b: A New Public Address (Items 5 To 12)

1. A host with no public address gets one, as now.
2. When the host has feeds that Studio wrote, the Edit form shows "{n} feeds get a new address." for a changed address. **Save** opens the Review of the move of those feeds.
3. The draft of each feed gets its new self link and `itunes:new-feed-url` with the new address.
4. After the Review, a folder host uses **Write to the Folder** and the sheet of **Check the Addresses**. Studio announces only each feed that the check finds at its new address.
5. For each feed, the Review offers **Save the Pointer File**. Use `pointer_bytes`.
6. The sheet of **Check the Addresses** also lists each pointer file with its old address. It shows "✓ Points to the new address" when the file at the old address names the new address.
7. SFTP and S3 hosts follow the same steps.
8. On an SFTP or S3 host, the old and the new address can name the same stored file. Then write each feed at its path with the new self link and `itunes:new-feed-url`, and write no separate pointer file. The Review then says "Apps that use the old address find the new address only while the old address gives these files."
9. A feed that Studio did not write gets the new address with no Review.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- A test folder goes below `target/` and is deleted at the end of the test.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Part a. An API test: a folder change moves each file to the same path, and the earlier folder has no file of the host after it.
- Part a. An API test: a copy that fails deletes no file, and the host keeps the earlier folder.
- Part a. An API test: a different file at a path in the new folder stops the move, and the error names that file.
- Part b. An API test: an address change of a host with written feeds gives a move change set. Each draft has the new self link and `itunes:new-feed-url` with the new address.
- Part b. An API test: a feed that Studio did not write gets the new address with no change set.
- Part b. A Node test: the model of **Check the Addresses** gives "✓ Points to the new address" for a pointer file that names the new address.

`bash tools/gate.sh` passes after each part.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- Part a. The Edit form with a different folder shows the line and the closed row of the files.
- Part b. The Edit form with a changed address shows "{n} feeds get a new address.", and **Save** opens the Review of the move.
- Part b. The sheet of **Check the Addresses** lists the pointer files.

Human, on the desktop app with a real folder that a web server gives:

- The operator uploads a pointer file at the old address. **Check the Addresses** shows "✓ Points to the new address".

## Implementation Record

### Part a

Built on 2026-12-16. Part b waits for task 347.

- **Edit** of a folder file host has the Folder field. The desktop uses the existing **Choose Folder…** call.
- `POST /connectors/{id}/folder-move-plan` gives the paths and the message from the core. The list is closed at the start.
- The core reads all file paths and hidden files. The limits of the usual file list do not apply to this move.
- The core checks each destination before it copies a file. A different destination file stops the move and names the path.
- The core copies each file with the existing connector write method. It compares each copy before it removes a source file.
- When a copy fails, all source files and the earlier folder stay. A new try can use matching copies.
- A copy error gives a step. The technical details stay closed until the user opens them.
- The API saves the folder after the move. It keeps the public address and each file path.
- Four API tests passed. They examine the move, the public address, a copy that fails, a conflicting file, and an empty folder.
- An empty folder cannot be changed to a file path. A move with no files makes the new folder.
- The changed UI files passed syntax checks as `.mjs` copies.
- Headless Chromium checks passed at 1280 px and 390 px in the dark and light themes.
- These checks examined the file list closed and open. The fit checks found no overflow or overlap.
- The last checks at 390 px and 761 px found no defect.
- The shared STE checker found no defect in the new core prose.
- `cargo test -p studio-core` and `cargo test -p studio-api` passed.
- All 1,357 Node tests passed.
- `bash tools/gate.sh` passed with `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=16`.

Main session correction: the move has three steps now. `copy_to_folder` copies and compares each file, and examines each source file again. The API then saves the new folder. `CopiedFolder::remove_sources` then deletes the earlier files. Before this correction, a failed save after the deletes left the host with an empty folder. A delete that fails after the save leaves a copy in the earlier folder. The API writes a log line and the save stays complete. The new folder must be an absolute path, as for a new folder file host.

Open: the visual checks of the Folder field come only from the report of the delegate.


### Part b

Built on 2026-12-16.

- A changed public address gives the written feeds one move change set. The connector keeps its address until a reviewed write succeeds.
- Each move draft has the new self link and `itunes:new-feed-url`. A feed with no Studio write gets its new address without **Review**.
- **Review** uses `folderWriteReview` for the feed sequence and **Write to the Folder**.
- The upload sheet extends `manualUploadRows`, `uploadSheetModel`, `folderUploadView` and `ManualUploadSheet` from task 347.
- Each pointer row has the type `pointer_file`, its earlier address and **Save the Pointer File**.
- The pointer file uses `pointer_bytes` with the last written feed. Its check compares `itunes:new-feed-url` with the new address.
- A matching pointer shows “✓ Points to the new address”. It cannot release an announcement for a feed that is not uploaded.
- `folder_destination`, `defer_folder_announcement` and `announce_checked_folder` keep the announcement selection until the new feed file matches.
- The pending announcement uses the existing key `folder_announcement_{id}`. Each matching feed check releases its announcement. A second check adds no announcement.
- An SFTP or S3 address change keeps each stored path. **Review** gives the address warning. Studio writes only the feed file at its stored path.
- Discard restores the drafts and removes each pending address move. A completed write keeps the pointer file available for download.
- New API, core and Node tests examine the move, discard, pointer checks and announcements. Existing announcement tests keep their host kinds.

Checks:

- `cargo test -p studio-core` passed.
- `cargo test -p studio-api` passed: 689 API tests and one test from `build_info.rs`.
- All 1,369 Node tests passed.
- The four changed UI files passed syntax checks as `.mjs` copies.
- The shared STE checker examined the new prose. Its remaining findings name the required UI control **Review**.
- `bash tools/gate.sh` passed with `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=16`.

Fix round:

- A retry that passes completes the pending address move after a confirmation that fails.
- The connector changes after the last pending feed completes or is discarded. A discarded feed keeps its earlier read address.
- A refused check restores the earlier bytes with a conditional write. Retry uses the version of the restored file.
- An address collision gives 409 `conflict` and names the two feeds. It makes no draft or change set.
- `cargo test -p studio-core` passed. All 691 API tests and the test in `build_info.rs` passed.
- All 1,369 UI model tests passed with `tools/node --test crates/api/ui-tests/*.test.mjs`.
- The Node directory argument gave `MODULE_NOT_FOUND`. The wildcard command examined all UI model test files.
- `bash tools/gate.sh` passed with `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=16`.
- The shared STE checker found no defect in the new prose.

Main session check:

- A pointer row has the path of its feed. The host file list and the recorded path checks now skip the pointer row. Only its earlier address gets its check result.
- Only the address records with the same new address complete the connector change. A completed record of an earlier address change does not count.
- A change set with the same file host on the two sides has the title "Change the Public Address" and says that the files stay at their paths.
- The announcement hint of a folder write says that Studio sends it after Check the Addresses finds the feed. Node tests examine the two texts.
- The Review rows of the folder write use the row style of task 347. The count line is singular for one feed.
- Own walk with real data on a folder file host: the Edit form, the count line and the Review with **Save the Pointer File** at 1280 px dark and 390 px light. `$edges()` gave `[]`, and the fit check found nothing.
- The walk could not write: stage 1 of ADR 0126 refuses the address `127.0.0.1`, because it is not public. Thus the sheet with the pointer rows has no own screenshot. The Node test of item 9 examines its model.

Main session check on 2026-12-16: a test build serves the router with no link reader, so stage 1 lets the write continue. The sheet "Upload 4 files to Music folder" shows each pointer row with its earlier address, "✓ Points to the new address" and **Save the Pointer File**. Each feed row shows its new address and "✓ Uploaded". The screenshots are at 1280 px dark and 390 px light, and `$edges()` gave `[]`.

Open: the operator upload check at the earlier public address after the deploy.

### Part b Fix Round

The main session found these defects in the review of part b. Correct each one in the working tree. Do not change the other parts of part b.

Operator choice: the main session decides the corrections below. They apply ADR 0348 items 6, 10 and 11 to failed writes and to discards.

1. A failed address confirmation must not stop the completion of the address move. `keep_draft_after_failed_confirmation` removes the draft feed move. Then the retry skips `complete_host_address_move` in `pipeline.rs`. Correct the condition so that a successful retry completes a pending address move without the draft feed move.
2. The connector gets the new public address only when no pending address move that is not complete stays for that connector. Thus the last completed feed of the move changes the connector. A discard of one feed also applies this rule to the other feeds. A discarded written feed keeps its earlier public address. Use the existing address sources for this. If no existing address source can keep the earlier address, stop and report. Do not add a new address rule.
3. On an SFTP or S3 file host, a refusal of stage 2 after the same-path write must put the earlier file back. Write the earlier bytes with a conditional write on the version that Studio wrote. Do not mark the feed file as a placed file at its own path. The retry must not give a conflict, and **Discard** must leave the earlier file on the host.
4. Refuse an address change when the earlier address of a written feed is equal to the new address of a feed of the same file host. Give 409 with a code and a message that names the two feeds. Make no draft and no change set.
5. Tests:
   - A core test of item 1: a failed confirmation, then a successful retry, changes the connector address.
   - An API or core test of item 2 with two written feeds. One write succeeds and the second feed is discarded. The connector changes, and the discarded feed keeps its earlier address.
   - A core test of item 3 with a local test connector for the SFTP or S3 kind: the refused check puts the earlier bytes back, and a retry succeeds.
   - An API test of item 4.

Checks: `cargo test -p studio-core`, `cargo test -p studio-api`, `tools/node --test crates/api/ui-tests/*.test.mjs`, then `bash tools/gate.sh`.

Main session correction on 2026-12-16: part b passed `setError` to `HostAddressReview`, and `ReviewSheet` has no `setError`. The Review sheet stopped with a `ReferenceError`. The error now goes through `run`, as on the change set page. The older call in the notice of a manual source host had the same defect, and it has the same correction.
