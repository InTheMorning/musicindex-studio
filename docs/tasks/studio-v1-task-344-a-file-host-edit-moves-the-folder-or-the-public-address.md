# Studio v1 Task 344: A File Host Edit Moves The Folder Or The Public Address

Source: finding 167 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0348](../adr/0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md) items 1 to 12.

Priority: after task 343. Do part a first, then part b. The main session reviews and commits each part before the next part starts.

Part b uses **Write to the Folder** and the sheet of **Check the Addresses** of ADR 0336 items 19 to 21. The operator accepted these items on 2026-12-16. [Task 347](studio-v1-task-347-write-to-the-folder-and-check-the-addresses.md) builds them. Part b starts after task 347. Part a does not wait.

Status: part a is built. Part b waits for task 347.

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
