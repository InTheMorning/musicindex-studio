# Studio v1 Task 325: The File Hosts Page And The Folder Layout

Decision: [ADR 0339](../adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 30. They come from UI findings 183 and 184 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows the File hosts page. The mockup text "use the address of this server" for the temporary area is not correct. ADR 0339 item 28 gives the text.

Status: part a is built with items 2a to 2t. Part b is not started. Do part a (changes 1 and 2) first. It corrects the live fault of finding 184, and it can run before tasks 323 and 324. Do part b (changes 3 to 10) after task 324, because the card button **Check the Upload** uses the check of that task.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host card | extend | crates/api/ui/app.js | `HostCard` near line 3369 gets the primary button of ADR 0339 item 27, the ⋯ menu of item 29 and the layout select. |
| Hosts page | extend | crates/api/ui/app.js | `Hosts` near line 3553. |
| Menu control | reuse | crates/api/ui/menu.js | `MenuControl` is the ⋯ menu, with a separator before **Remove**. |
| Choice select | reuse | crates/api/ui/app.js | `ChoiceSelect` near line 1503 is the select "Folder layout" and the filter of **Show All Files…**. |
| Move all sheet | reuse | crates/api/ui/editor.js | `MoveAllSheet` near line 5790 is **Move All Releases…** of the menu. |
| Connector update | extend | crates/api/src/routes.rs | `update_connector` near line 1327 takes the layout and the final public address of the temporary area. |
| Host path | extend | crates/core/src/pipeline.rs | `release_path` near line 3067 gives the path of a file on a host. It gets the layout of the host and the stems of the artist and label pages (ADR 0339 items 22 to 24). |
| Real GUIDs | reuse | crates/core/src/pipeline.rs | `assign_real_guids` near line 1805 gives each feed its real GUID when its file host gets a public address (ADR 0122 item 8). |
| Host inventory | reuse | crates/core/src/inventory.rs | `scan` near line 178 gives the files of a host that Studio can read. |
| Feed list route | reuse | crates/api/src/routes.rs | `connector_feeds` near line 3225 is the pattern of the new route `GET /connectors/{id}/files`. |
| Host file list | new | crates/core/src/ | Searched `inventory.rs`, `library.rs`, `manual_upload.rs` and the routes in `routes.rs`. No function lists each file of a host with its feeds and its last check. Build it on `inventory::scan`, the library records and the upload records. |
| Upload check | reuse | crates/core/src/manual_upload.rs | The check of task 324 gives "On the site". |

## Rules

1. Read `AGENTS.md`, ADR 0339 items 22 to 30 and ADR 0287 items 20 to 32.
2. Read ADR 0122 items 5 to 15.
3. Read ADR 0299 for **Move All Releases…**. Then read the code of the base components.
4. Use each base component of the table. Do not make a changed copy of a component.
5. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
6. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

Part a:

1. `planned_path_on` in `inventory.rs` keeps the files of a release where they are (ADR 0339 item 24). A changed file goes into the folder of the file that it replaces. A new file of a release with files on the host goes into the folder that holds most of them. Only a release with no file on the host uses `release_path`.
2. Find the cause of the hash name of finding 184 in a folder that had no file. Report it before a change.

Part a, corrections after the review of 2026-12-13:

- Technical choice of the main session: a replacement keeps the address of the file that it replaces. The editor sends that address with the upload, and the library file row keeps it. A comparison of file names cannot find the folder when the new file has a different name.

- 2a. The upload of a replacement sends the current address of the field as `replaces`. `import_replacement_into_library` writes it into a new nullable column of the library file row. Add the migration for the column.
- 2b. A replacement goes into the folder of the host file at its `replaces` address on the target host. Remove the replacement match by file name and by hash name.
- 2c. A placeholder address (`pending:`) has no host. Use a placeholder match only when the target host is the host of the feed. On a different host, only a match with `public_url` of that host counts.
- 2d. Only an address of this library file identifies its host file. A different host file with the same bytes does not change the folder of this file.
- 2e. A remote file with no SHA-256 keeps the behavior before part a. Its plan reads no host file.
- 2f. Build the folder facts of a release one time for each target host: the host files, the addresses of the base XML and the count of files in each folder. Use a map from path and from address. Each file of the release then uses these facts. Do not loop over each host file for each library file. These callers plan many files, and each one uses the facts of the release one time: `remote.rs` near line 102, the move plans in `routes.rs` near lines 8136 and 8491, and Review in `pipeline.rs` near line 4631.
- 2g. A host read (`host_sha`) occurs only for the planned path of the file itself, as before part a.

Part a, second corrections after the review of 2026-12-13:

- Technical choice of the main session (ADR 0339, line "Technical choices"): Studio decides the path of a new file one time, at the import. The library file row keeps the path and its file host. A plan that Studio calculates again from the host state can change after a move, a delete or a second import. Review then misses an upload.

- 2h. Replace the column `library_files.replaces` with two nullable columns: the kept path and the ID of its file host. The column `uploads.replaces` stays. Schema version 68 is not released, so change migration 68. Do not add migration 69.
- 2i. The import decides the path with the rules of items 2b to 2d. It writes the path and the file host into the row. A second import that uses the same row keeps the path that the row has.
- 2j. `planned_path_on` for the kept file host gives the kept path. The check for a different file at that path stays (hash name, ADR 0287 item 32). A row with no kept path, or a different file host, uses the folder facts of 2f.
- 2k. A pending copy to a different host keeps its recorded path. "Use This Copy" (`routes.rs` near line 7644) uses the recorded path of the pending copy.
- 2l. `editor.js`: the `replace` flag stays `kind === 'audio'`, as before part a. The editor sends `replaces` for each field with a current address. The import route records the replaced address for both import functions.
- 2m. These loops use one planner for each release: the release picker (`routes.rs` near line 7113), the Files page (near line 7246), the held files (near line 9601) and the placeholder conversion (`pipeline.rs` near line 1984).

Part a, third corrections after the review of 2026-12-14:

- Technical choice of the main session: a library file can have a kept path on each file host, not only on one. A move or a copy to a second host then keeps its path after Studio removes the copy operation.

- 2n. Replace the columns `kept_path` and `kept_connector_id` with a table of kept paths: the library file, the file host and the path, with one row for each file and host. Change migration 68 again. The import writes the row for its file host. A copy or a move that ends writes the row for the target host before Studio removes the copy operation (`pipeline.rs` near line 6244). `planned_path_on` uses the row of the target host. A pending copy keeps its recorded path, as in item 2k.
- 2o. The write records of a feed do not name a file host (`record_feed_write`, `collection.rs` near line 2344). Thus use this rule: a placeholder match of a library file counts on the target host only when the target host is the files host of the feed, and the file has no kept path and no pending copy on a different host. Do not add a file host to the write records.

Part a, fourth corrections after the review of 2026-12-14:

- 2p. A copy that changes into a confirmation (`pipeline.rs` near line 7656) keeps its target path. A confirmation that ends writes the kept path of the target host, as a copy does.
- 2q. Apply the rule of item 2o to each library file and each target host. A kept path or a pending copy of a different library file does not block the placeholder of this file.
- 2r. A delete of a host copy (`pipeline.rs` near line 7749) deletes the kept path of that file on that host. A deleted kept path does not count in the folder facts.

Part a, fifth corrections after the review of 2026-12-14:

- 2s. A recovery that removes a pending copy with no upload (`pipeline.rs` near line 7661) writes the kept path of its target host first.
- 2t. A delete of a host copy also stops the `source_url` of that file from giving folder evidence on that host. The file keeps its `source_url`.

Part b:

3. The collection keeps one folder layout for each file host, and the pattern that Studio found (ADR 0339 items 22 and 23). The migration that adds the columns runs the detection of item 23 for each existing file host, and moves no file.
4. The detection of ADR 0339 item 23: when the person adds a file host, and after each read of a feed on it. A value that the person selected stays.
5. `release_path` gives the path of ADR 0339 items 22 and 25 for each layout, with "Found on this host". In "All files in one folder", a name that a different file has gets the hash name of ADR 0287 item 32.
6. The core finds if a file host has a public file (ADR 0339 item 26). A host with a public file refuses a change of the layout with a typed error.
7. A change of the layout with no public file moves each file of the host. The move copies each file and then deletes the old file. It stops at the first failure. A new run continues from the first file that is not at its new path. A `manual` file host that renames the files changes only its layout value.
8. `HostCard`: the select "Folder layout" with the path pattern of each value, the example paths below it, and the lock note of item 26.
9. `HostCard`: one primary button for its condition, and the ⋯ menu of ADR 0339 item 29. An item that does not apply is not in the menu.
9a. `HostCard`: the type name above the host name comes from the same table as the picker rows (`hostPickerGroups`). A `local` file host and a `manual` file host show "Upload it yourself", not "Folder on this computer" or "Upload by hand". Operator choice, 2026-12-13: the screenshots of task 323 showed the two names for one type.
10. The route `GET /connectors/{id}/files` and the sheet **Show All Files…** (ADR 0339 item 30). The groups are the folders. The columns are File, Size, "Used by" and "On the site". The filter has the three values of item 30.
11. The temporary area: **Edit** with the field "Final public address" and the text of ADR 0339 item 28. A saved address calls `assign_real_guids` for the feeds of the area. An empty address keeps the placeholders.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the `rust-dev` skill for each Rust change.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`, `cargo test` and `cargo clippy --all-targets -- -D warnings`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Core, part a: a release with its feed file and each file in `Songs/Albums/Release/` gets a changed file in that folder, not in a new subfolder. A new file of that release goes into the same folder. A release with no file on the host uses `release_path`.
- Core, part a corrections: a replacement with a different file name goes into the folder of its `replaces` address. A placeholder address of host A does not move a file on host B into a folder of host B. Two host files with the same bytes do not change the folder of a replacement. A remote file with no SHA-256 plans with no host read. A test counts the reads of host files for the plan of a release with 15 files on a host with 1000 files: each file gets at most one read.
- Core, second corrections, one test for each case of the review in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/` (second review, 2026-12-13):
  - Two imports of one file for two replacements keep the path of the first import.
  - A change of the files host of a feed after a move does not change the kept path of a file.
  - After "Copy to B" and the download, "Use This Copy" gives the recorded path of the copy.
  - After a write deletes the replaced file, a new plan gives the same path.
- Core, third corrections: a release with files moved to host B, and an unrelated `Old/Song.mp3` on B, plans a new file in the release folder, not in `Old/`. After a move to B ends and Studio removes the copy operation, a new plan on B gives the path of the copy.
- Core, fourth corrections: a copy to B that changes into a confirmation and then ends gives a kept path on B. A placeholder of file F counts on the files host when a different file has a kept path with the same text on host A. After the delete of a host copy, an unrelated file at that path does not set the folder of a new import.
- Core, fifth corrections: a recovery that removes a copy with no upload keeps the target path on B. After the delete of a host copy of a downloaded file, an unrelated file at its old source path does not set the folder of a new import.
- UI model: a cover replacement sends `replaces` and does not send `replace`.
- Core: the detection gives "Found on this host" with `Songs/Albums/{release}/` and "feed file inside the release folder" for a host with two such releases. It gives "Mixed" for two different patterns, and "Label, artist and release folders" for a host with no feed. A value that the person selected does not change after a read.
- Core: after the migration, an existing file host has the found value, and no path changes.
- Core: `release_path` gives the paths of two releases, one with a label and one with no label. It does this for each of the four fixed layouts and for a found layout.
- Core: two files with one name in "All files in one folder" get two different paths.
- Core: a host with a public file refuses a change of the layout. A host with no public file moves its files. A move that fails at file 3 of 5 continues at file 3 in a new run.
- API: `GET /connectors/{id}/files` gives the groups, the columns and the filter of ADR 0339 item 30.
- API: a final public address on the temporary area gives each of its feeds a UUIDv5 GUID. With no address, the feeds keep their placeholders.
- UI model: for each condition of ADR 0339 item 27, the card gives one primary button. The menu items come in the sequence of item 29, with **Remove** last.
- `bash tools/gate.sh` passes.

Visual, for the main session, with drive-ui:

- The File hosts page with the ⋯ menu open, the layout select locked and not locked, and the example paths.
- **Show All Files…** with each filter value. **Edit** of the temporary area.
- Both themes, 1280 px and 390 px.
