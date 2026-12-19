# Studio v1 Task 357: The Full Backup Of A File Host

Source: the operator request of 2026-12-19 for the file host tests of the next candidate.

Decisions: [ADR 0354](../adr/0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 13 to 22. [ADR 0339](../adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 13 for the save notice and item 21 for the stored .zip stream. [ADR 0019](../adr/0019-select-a-feed-from-the-host.md) for the list limits.

Priority: after task 356. The main session reviews and commits the task.

Status: open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host list | reuse | crates/core/src/connector.rs | `Connector::list` gives each path, size and stamp, with `truncated` and `file_limit_reached`. |
| Host read | reuse | crates/core/src/connector.rs | `Connector::read` reads one file. One file at a time keeps item 20. |
| Zip stream | extend | crates/core/src/manual_upload.rs | `write_zip` near line 1502 streams a stored zip of `PackageFile` entries with a local `source` or `bytes`. Add an entry source that reads from a connector, or a second function that takes a read callback. Do not copy the function. |
| Folder package | extend | crates/core/src/host_layout.rs | `folder_package` near line 880 gives the files of a folder host. The backup uses the list of the connector for each type. |
| Zip response | extend | crates/api/src/media.rs | `upload_response` near line 903 and the ticket `Target::HostFolder` near line 45. Add a backup target, and the file name `{host name}-{date}.zip`. |
| Zip route | extend | crates/api/src/routes.rs | `host_zip` near line 1618 refuses each type with no folder. It becomes the server backup for each type except `manual` without a session. |
| Desktop folder picker | reuse | crates/api/src/lib.rs | `FolderPicker` near line 75 and `routes::choose_folder` near line 8356. |
| Desktop save | reuse | crates/api/src/people.rs | `save_export` near line 1215 writes `*.studio-tmp` and renames it. Use the same steps for each file. |
| Show in Folder | reuse | crates/api/src/lib.rs | `folder_reveal` near line 96. Record the backup folder as a saved path, so that **Show in Folder** opens it. |
| Card menu | extend | crates/api/ui/hostcard.js | The item `zip` near line 35 becomes "Back Up All Files…" for each type of item 13. |
| Card menu handler | extend | crates/api/ui/app.js | The `zip` handler near line 3975 opens the backup sheet. |
| Ticket download | reuse | crates/api/ui/app.js | `saveTicket` near line 231. |
| Card model tests | extend | crates/api/ui-tests/hostcard.test.mjs | The menu items of each type. |

## Rules

- The backup reads the host and writes only to the backup folder or to the zip stream. It changes no file on the host and no feed.
- The backup never deletes a file in the backup folder (item 17).
- Only the core decides which files to copy. The UI shows the counts that the core gives.

## Work

1. Core: `host_backup::plan(connector, manifest) -> BackupPlan` with the count and size of the host, the files to copy, and the Warning of item 21. On the desktop, `manifest` is the `.studio-backup.json` of the folder. Without a manifest, each file is a copy.
2. Core: `host_backup::copy_to_folder(connector, plan, folder)` reads each file, writes `{name}.studio-tmp`, renames it, and writes the manifest of item 18 after each file. A file that does not read gives one error row, and the copy continues.
3. Core: the zip of item 19 streams each file of the plan through the zip writer.
4. Collection: the backup folder of each host (item 16). Use one migration.
5. API: `GET /connectors/{id}/backup` gives the plan. `POST /connectors/{id}/backup` copies on the desktop and gives the counts and the error rows. On the server, `POST /connectors/{id}/backup` gives a ticket for the zip. The desktop routes use the folder picker for **Change…**.
6. UI: the sheet "Back up {name}" of items 15 to 17 and 21, the button "Back Up {n} Files" on the desktop and "Download as .zip" on the server, and the notice of item 22 with **Show in Folder**.

## Acceptance Criteria

Mechanical:

1. Core tests with a folder host and the S3 test server: the first backup copies each file with its path; the second backup copies only a new or changed file; a file that the host deleted stays in the folder; `.studio-probe-` files and hidden folders are not copied; the manifest has each copied file with its SHA-256.
2. A core test: a list with `file_limit_reached` gives the Warning of item 21.
3. A core test: a file that does not read gives one error row, and the other files are copied.
4. A core test: the zip of an S3 host has each file, and its name is `{host name}-{date}.zip`.
5. Route tests for the plan, the desktop copy and the server ticket.
6. Node tests: the menu has "Back Up All Files…" for each type of item 13, and has no item "Download as .zip".
7. `tools/gate.sh` passes.

Visual (the main session, with screenshots at 1280 px and 390 px, dark and light):

1. The backup sheet before the first backup and before a second backup.
2. The notice after a desktop backup.
3. The release binary saves a backup to a folder, and **Show in Folder** opens it.
