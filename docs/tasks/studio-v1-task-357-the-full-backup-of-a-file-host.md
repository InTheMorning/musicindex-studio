# Studio v1 Task 357: The Full Backup Of A File Host

Source: the operator request of 2026-12-19 for the file host tests of the next candidate.

Decisions: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 40 and 56 to 60. [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 13 for the save notice and item 21 for the stored .zip stream. [ADR 0365](../adr/0365-file-host-connectors.md) for the list limits. In the text below, an item number with no ADR is an item of the archived ADR 0354. The item map of ADR 0366 gives the new item.

Priority: after task 356. The main session reviews and commits the task.

Status: built (`461e2e4`). The checks on a real file host are open.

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

## Result, 2026-12-19

Built by ChatGPT Sol in two runs. The first run stopped on two design points, and ADR 0354 items 14 and 21 give their answers. The main session corrected the compile and clippy findings. An independent review by ChatGPT Astra found 15 points. The main session confirmed 10, and a Claude subagent corrected them. The main session corrected two sheet defects that the walk found.

Technical choices:

- A host path with a component that contains ":" gives an error row. Windows can read such a component as a drive.
- A file of a local, temporary or manual folder that resolves outside the host folder gives an error row. A library file can be a link to a file outside the library, so the library has no such check.
- The connector of a Blossom host gets its blob records from the collection. Show All Files also reads them.
- An nsite list gives size 0 for a file that no Blossom server has. A read of that file gives one error row.
- When the list skips folders, the sheet shows a Warning with their count before the copy.
- Studio saves a new backup folder only after the plan of that folder reads.
- A copy removes a `.studio-tmp` file that remains from a stopped copy.
- A backup that copies 0 files records its date.
- A shell with no folder dialog (`studio-desktop`) takes a typed folder path. The button is **Use This Folder** until the folder is saved.
- A refused folder is a field error below the folder (ADR 0018).
- The earlier `/connectors/{id}/zip` route gives the backup ZIP for each host type, in each shell.

Not corrected, with the reason:

- Review point 2: a link must change between the check and the open.
- Review point 5: two paths that differ only in case on a folder that ignores case. The second copy replaces the first.
- Review point 9: ZIP64 for a backup of more than 4 GiB. The zip writer gives an error.
- Review point 12: the 256 KiB buffer is sufficient.
- Review point 15: "1 file" is the singular form, and the sheet uses it.

Checks: `tools/gate.sh` passed (core 1101 tests, API 715 tests, Node 1405 tests). Walk screenshots in `studio-desktop` at 1280 px and 390 px in dark and light: the sheet before the first backup, a refused folder, the plan of a typed folder, the card notice "Studio copied 16 files.", and the sheet before a second backup with "Last backup {date}: 16 files" and **Back Up 0 Files**. Fit at 390 px and 761 px gave no finding, and the UI checks gave no new finding.

Open: visual criterion 3. The release binary must save a backup to a folder from the system dialog, and **Show in Folder** must open the folder.
