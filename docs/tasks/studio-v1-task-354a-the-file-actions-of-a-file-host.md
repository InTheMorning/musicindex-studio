# Studio v1 Task 354a: The File Actions Of A File Host

Source: [UI finding 200](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 15, 16 and 19 to 24 and 28, in the core and the API. [ADR 0043](../adr/0043-phase-9-connectors-and-the-interface-change.md) for the check of a new file before a delete, [ADR 0207](../adr/0207-recipients-change-sets-and-wallets.md) items 24 to 33 for a change set, [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) for the Files sheet, and [ADR 0003](../adr/0003-user-unlocked-secret-vault.md) and [ADR 0006](../adr/0006-connectors-and-the-v1-set.md) for the secrets of a connector.

Priority: after task 353. The main session reviews and commits the task. Task 354b adds the UI of the Files sheet.

Status: complete. The core tests, API tests and full gate passed.

Main session choice, 2026-12-18: the connector interface has no call that makes a folder. Thus **New Folder…** makes a folder in the UI only, on each file host, as item 22 gives for an S3 bucket. The folder stays when it gets a file. This task adds no connector call for a folder.

Main session choice, 2026-12-18: a file action that no feed uses occurs at once, as item 19 gives. No diff is necessary, because no feed changes (ADR 0007). A file that a feed uses changes only through the drafts of item 20.

Main session choice, 2026-12-18: the table `uploads` of the collection needs a feed ID, and it has no connector and no path. A large file needs the part upload (ADR 0204). Thus this task can add one collection migration that gives an upload a target of a connector and a path, with no feed. Each existing upload row stays valid, and the migration follows the existing migrations of the collection. No other schema change is allowed.

Main session choice, 2026-12-18: item 23 names Blossom. An nsite file host has paths, so it has the folder tree and each action. A `manual` file host has no action (item 24).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host file list | extend | crates/core/src/host_layout.rs | `files` near line 591 and `HostFile` near line 574. Add the facts that the actions need: the IDs of the feeds that use a file (the titles are there now), and the actions that the kind of the file host allows. |
| List route | extend | crates/api/src/routes.rs | `connector_files` near line 1695, the route `GET /connectors/{id}/files`. |
| Connector interface | reuse | crates/core/src/connector.rs | `read`, `write`, `write_from`, `stat` and `delete` near lines 511 to 647. Do not add a call. |
| Check of a new file | extend | crates/core/src/pipeline.rs | `confirm_new_addresses` near line 8141 checks a new file with `stat` and the public address. It is private and serves a feed write. Make its check of one file usable outside a feed write. Do not make a copy. |
| Move of one file address in a feed | reuse | crates/core/src/file_address.rs | `add` of task 352 puts a `Copy` and a `Hold` into a draft. |
| Change set of many feeds | reuse | crates/core/src/change_set.rs | `make_move_change_set` near line 1930 takes a change function for each feed. The route `POST /change-sets/move` near lib.rs line 629 is an example. |
| Part upload | extend | crates/api/src/uploads.rs | The routes `/feeds/{id}/uploads` and `/uploads/{upload}/parts/{n}` send a large file in parts (ADR 0204). Add a target of a file host path. Do not make a second part upload. |
| Download of a file | reuse | crates/api/src/media.rs | Near line 653 a connector read gives the bytes of a library file. |
| Unlocked network work | reuse | crates/api/src/routes.rs | `blocking_unlocked`, as in crates/api/src/file_address.rs. A connector call runs with no lock of the workspace. |

## Rules

1. Read `AGENTS.md` and ADR 0352 items 13 to 24 and 28. Then read ADR 0043, ADR 0207 items 24 to 33, ADR 0299 items 76 to 94, ADR 0065 and ADR 0057.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core decides each condition and each refusal. The API gives them to the UI (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report. If a step needs a schema change of the collection other than the migration of the main session choice, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
6. No test sends a request to a host outside the computer (ADR 0045). Use the local folder connector and the test servers of the core.
7. A connector call runs with no lock of the workspace.
8. A delete of a file on a file host occurs only after each new file passes the check (ADR 0043).
9. Do not change a file in `crates/api/ui/`. Task 354b owns the UI.

## Work

1. The list of `GET /connectors/{id}/files` gives for each file the feeds that use it, each with its ID and its title. It also gives the actions of the file host: `folders` (false for Blossom and `manual`), `rename_and_move` (false for Blossom and `manual`), `add` and `delete` (false for `manual`). Keep the fields that the sheet uses now.
2. **Add Files…** (item 15): a route puts a local file at a path of a file host. A large file goes in parts through the existing part upload, with a target of a connector and a path. The route refuses a path that has a file. The route checks the new file as Work item 4 gives.
3. **Download** (item 16): `GET /connectors/{id}/files/download?path=...` gives the bytes of the file with its name in `Content-Disposition`. The desktop app saves it as **Export People** does (task 321).
4. **Rename…** and **Move to Folder…** of a file that no feed uses (item 19): one route `POST /connectors/{id}/files/move` with `{ "from": ..., "to": ... }`. The core writes the file at the new path, checks it with the check of `confirm_new_addresses`, and then deletes the old copy. When the check fails, the old copy stays and the route gives the error. The route refuses a new path that has a file.
5. The same route for a file that a feed uses (items 20 and 28): the core changes nothing on the file host. For each feed that names the address, it changes each field with that address in the draft, and puts the move of task 352 into the draft with `file_address::add`. Many feeds make one change set with `make_move_change_set`. The answer names each feed and its draft, so that the UI can open Review. A file with no library record gives a refusal that names the file. Stop and report if that refusal occurs in a normal feed of the tests.
6. A folder rename: `POST /connectors/{id}/folders/move` with `{ "from": ..., "to": ... }` applies Work items 4 and 5 to each file in the folder. The files that no feed uses move at once, and the used files go into drafts.
7. **Delete…** (item 21): `POST /connectors/{id}/files/delete` with a list of paths. The route refuses the delete when a feed uses a file of the list, and the refusal names each feed with its ID and title. A folder delete sends each path of the folder. With no used file, the route deletes each file.
8. Each route refuses an action that the kind of the file host does not allow (Work item 1), with a clear error code.

## Constraints

- Write comments and error texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- No secret goes into a log, an API answer or the collection database (ADR 0003).
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `bash tools/gate.sh`.

## Acceptance Criteria

Mechanical:

- A core test: a rename of a file that no feed uses on a local folder file host puts the same bytes at the new path, checks it, and deletes the old path.
- A core test: when the check of the new file fails, the old file stays.
- A core test: a rename of a used file on a local folder file host gives a draft for each feed that names it, with the new address and a `Copy` and a `Hold`. Nothing changes on the file host before the write (ADR 0352 Checks).
- A core test: the delete of a used file is refused, and the answer names each feed (ADR 0352 Checks).
- A core test: a folder rename moves the unused files and gives drafts for the used files.
- An API test: the list gives the feed IDs and the actions of the kind. A Blossom file host gives `rename_and_move` false, and a `manual` file host gives no action.
- An API test: the move route refuses a new path that has a file, and refuses a rename on a Blossom file host.
- An API test: the download route gives the bytes and the file name.
- An API test: an add through the part upload puts the bytes at the path and refuses a path that has a file.
- An API test: a slow connector call does not hold the workspace lock, as `file_address_status_read_does_not_hold_the_workspace_lock` shows for task 352.
- The existing tests pass, or a test changes only where ADR 0352 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual: none in this task. Task 354b gives the visual checks.

## Partial Implementation, 2026-12-18

The file list keeps `groups` and `used_by`. Each file adds `used_feeds`, with `id` and `title`.
The answer adds `actions`, with the four flags of Work item 1.

`PUT /connectors/{id}/files?path=...` sends the bytes of one small file.
`POST /connectors/{id}/uploads` starts a part upload with `{ "path": ..., "size": ... }`.
The existing part, status, finish and cancel routes serve each upload target.
One migration keeps each existing upload and adds the target with no feed.

A move answer has `moves`, `feeds` and `change_set`.
Each feed row gives its ID, its title and its draft model and revision.
The change set uses the existing **Review** and **Discard** routes.
A file host with no public address uses its existing `pending:` addresses.
The shared address replacement keeps an OP3 prefix and changes each image source too.

The download uses the existing `Content-Disposition` header helper.
The desktop download handler opens the save sheet for this header.
Blossom stores each changed blob record.

New core tests:

- `unused_rename_checks_the_copy_and_deletes_the_old_file`
- `a_failed_check_keeps_each_old_file`
- `used_rename_changes_each_draft_and_keeps_the_host_files`
- `delete_refusal_names_each_feed_and_checks_the_whole_list`
- `folder_move_combines_unused_files_and_used_drafts`
- `host_upload_migration_keeps_old_rows_and_supports_a_target_without_a_feed`

New API tests:

- `host_file_list_gives_feed_ids_and_actions`
- `host_file_kinds_refuse_unavailable_actions`
- `host_file_move_refuses_an_existing_destination`
- `host_file_download_gives_the_bytes_and_file_name`
- `host_file_part_upload_adds_bytes_and_refuses_an_existing_path`
- `host_file_move_makes_a_draft_and_delete_names_the_feed`
- `host_file_download_does_not_hold_the_workspace_lock`
- `host_file_unused_actions_add_move_and_delete`
- `host_file_blossom_actions_keep_records_between_requests`

The existing test `an_upload_row_keeps_its_parts_in_sequence_and_without_a_double` uses `UploadTarget::Feed`.
Its assertions keep the same rules.

The existing test `a_new_database_gets_the_schema_and_opens_again_with_no_change` expects schema version 73 for the new migration.

## Main Session Decision On The Blocker, 2026-12-18

A feed file is not a media file of a draft. A move of a feed file is a feed move of ADR 0299, with its own steps (**Move This Release…**, ADR 0287 item 44 and ADR 0348). Thus:

- A rename or a move of a feed file is refused. A folder rename or a folder move that includes a feed file is refused, and nothing moves.
- The refusal has its own error code, and it names each feed with its ID and title. Its text: "This folder holds the feed file of {title}. Use Move This Release… on the release page to move it."
- A delete of a feed file is refused, as the delete of a used file (Work item 7).
- Change the test `a_normal_feed_file_has_no_library_record_for_a_folder_move` to examine this refusal. A media file with no library record keeps the refusal `file_missing` of Work item 5.

Complete the other work items and the acceptance criteria, then run the full checks.

## Blocker, 2026-12-18

A release folder holds the feed XML file.
The collection gives that file no library-file record.
The folder move thus gives `file_missing`, with the XML file path and the feed ID.
Work item 5 requires a stop and a report when a normal feed causes this refusal.
Rule 4 gives the architecture decision to the main session.

The test `a_normal_feed_file_has_no_library_record_for_a_folder_move` records this condition.
It checks the refusal for `Album/album.xml` during a move of `Album` to `Renamed`.
A complete folder move needs a decision for the feed XML file.

## Checks Before The Stop

- `cargo check -p studio-api`: passed.
- `cargo test -p studio-core host_files::`: five tests passed before the blocker test was added.
- `cargo test -p studio-api host_file_`: seven tests passed before the last API tests were added.
- `cargo test -p studio-core a_normal_feed_file_has_no_library_record_for_a_folder_move`: passed and confirmed the blocker.
- The first `cargo test -p studio-core` run passed 1,073 tests. Its schema-version assertion expected 72.
- That assertion expects version 73 in the changed source.
- The next core run and the API run were stopped after the blocker was confirmed.
- `bash tools/gate.sh` passed formatting and Clippy. Its workspace tests were stopped after the blocker was confirmed.

No full test pass is claimed. No commit was made. No file in `.git` was changed.

## Completion, 2026-12-18

The core refuses a move of a feed XML file with `feed_file_move_refused`.
The refusal names each feed with its ID and title.
A folder move checks each feed file before it changes a file or draft.
A delete of a feed XML file gives `file_in_use`.
A media file with no library record gives `file_missing`.

The test `a_normal_feed_file_refuses_a_folder_move` replaces `a_normal_feed_file_has_no_library_record_for_a_folder_move`.
It checks the refusal and the unchanged file and draft operations.

New tests:

- `feed_file_move_refusal_names_each_feed_before_media_checks`
- `a_media_file_without_a_library_record_still_refuses_the_move`
- `host_file_feed_move_refusal_keeps_the_whole_folder`

The API test checks a direct move of a feed XML file, a folder move and a delete.
Each refusal keeps the existing files and makes no draft.

The file list also matches the verified public addresses of files on a manual file host.
The test `host_file_manual_list_gives_feed_ids_for_a_verified_address` checks each value of `keeps_names`.

Completed checks:

- `cargo test -p studio-core`: passed.
- `cargo test -p studio-api`: passed.
- `bash tools/gate.sh`: passed after the last code change.
- The last gate passed 709 API tests and 1,077 core unit tests.
- Each integration test passed.
- All 1,391 UI model tests passed.
- The ADR link guard and the document link check passed.
- `git diff --check`: passed.

The shared STE checker reports no findings in the added text.
No commit was made. No file in `.git` was changed.

## Review And Corrections, 2026-12-18

The independent review found five defects. The main session examined each one.

1. Accepted with no change: a local folder path can go through a symbolic link.
   The server refuses a local folder host, and on the desktop the folder and its links belong to the user.
   The feed write uses the same joined paths.
2. Corrected: `relative_path` accepts `a//b` and `a/./b`, but the usage checks compare the text of a path.
   `validate_path` now refuses each empty, `.` and `..` part.
   `plan`, `check_delete` and `vacant` use it.
   The test `a_path_alias_is_refused_before_the_usage_check` checks it.
3. Corrected: a held old copy of a move had no protection (ADR 0299 items 76 to 94).
   `check_held` refuses a delete and a move of a path in `old_copies` with `FileInUse` and the names of the feeds.
   The test `a_held_old_copy_refuses_a_delete_and_a_move` checks it.
4. Made smaller: a draft can name a file while a delete has no workspace lock.
   The delete now runs `check_delete` again under the lock, directly before the deletions.
   Known limit: a draft save during the deletion requests is not stopped.
   A move plans again under the lock before it changes a draft.
5. Known limit: when a folder move fails after Studio deletes some old files, the answer gives only the error.
   Studio deletes no old file before each new copy passes its check (ADR 0043).
   The person reads the file list again to see the state.

Operator choice: the main session records limits 4 and 5 here and makes no new record.
