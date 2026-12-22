# Studio v1 Task 325: The File Hosts Page And The Folder Layout

Decision: [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 30. They come from UI findings 183 and 184 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows the File hosts page. The mockup text "use the address of this server" for the temporary area is not correct. ADR 0339 item 28 gives the text.

Status: built. Part a (changes 1 and 2, items 2a to 2t) and part b (changes 3 to 11, item 9a, corrections 12 to 30). The orchestrator ran the gate and the walks d1 to d4 and the File hosts walk at 1280 px and 390 px in both themes. Human checks open: a layout change with a move on a real host, and Show in Folder in the Tauri app.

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
7. A change of the layout with no public file moves each file of the host. The move copies each file and then deletes the old file. It stops at the first failure. A new run continues from the first file that is not at its new path. A `manual` file host that renames the files changes only its layout value. Technical choice, 2026-12-14 (ADR 0339 item 26): the layout change makes a change set like `move_all_releases` in routes.rs, with this host as the source and the target. It goes through Review and the normal write order of ADR 0287 item 31: copies, feed XML, `stat` of each new file (ADR 0043 item 7), then deletions. Reuse the move change set; do not write a second move path. The move covers each file that a feed of the library uses. A file that no feed uses stays where it is.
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

## Part b Corrections After The Review Of 2026-12-14

The review is in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261214T060654Z-8.txt`. For items 13, 14 and 19, write a test that fails before the correction.

12. A new feed goes to the path of the layout. ADR 0339 item 25 places the feed file of a release next to its release folder, for example `sara-jade/sink-or-swim.xml` next to `sara-jade/sink-or-swim/`. Feed creation and the layout move use the same path function as the media (`host_layout::paths`). The walk of 2026-12-14 found the fault: a new host wrote `sink-or-swim.xml` at the base folder and its media in `sara-jade/sink-or-swim/`, and the detection then gave "Mixed". Test each fixed layout, with a label and with no label, through a real write.
13. A new run after a failure confirms each new copy before a deletion, also the copies of the earlier run (ADR 0287 item 31, ADR 0043 item 7). Test: copy 1 is absent before the new run, and Studio deletes no old file.
14. A layout change of host A moves only the files on A. A feed file on a different host does not move.
15. The selected layout changes with the change set. A discard of the change set restores the earlier layout. A feed that the change set could not move can move in a new run of the same layout.
16. A `manual` file host that keeps the names can change its layout with no `stat` call. It uses the library, package and upload records.
17. The plan reserves each new feed path and each new media path of the full change set before it makes a draft. Two releases with one new path get the hash name of ADR 0287 item 32, or the change stops before Review with no change of state.
18. The file list of a `manual` file host gives the folders of the paths, the feed file, and the result of the last check (`host_checks`).
19. A test for item 18: a check that passes and then a check that fails gives "Different on the site".

Technical choice of the main session, 2026-12-14: point 7 of the review is rejected. A folder with a public address and a known file locks the layout, because a web server gives each file of that folder at its address. The lock moves fewer files.

### Correction Report Of 2026-12-14

Items 12 to 19 are built. The existing Part b changes stay.

- New feeds and layout moves use `host_layout::paths` for the feed file and the media files.
- A retry confirms each earlier copy before it deletes a source file.
- A layout change moves only files on its file host. Feed XML on a different file host stays there.
- Discard restores the earlier layout selection. The same layout can start a new plan for a skipped feed.
- Manual file hosts use the library, package and upload records. Their layout changes use no connector `stat` call.
- The complete plan reserves feed paths and media paths before it makes drafts.
- Manual file lists keep the folders and feed files. The latest check result takes precedence over an earlier upload match.

### Choices

- Studio refuses the complete layout plan when two files need one destination. It makes no drafts and moves no files.
- A layout change of a manual file host adds no deletion. The person controls each file on that site.
- A public folder with a known file keeps the layout lock. This follows the technical selection above and moves fewer files.

### Correction Checks

- The tests for items 13, 14 and 19 gave errors before their corrections.
- The tests write files for each fixed layout and a found layout, with and without a label.
- Tests cover discard, a skipped feed, feed path collisions, media path collisions and the two manual modes.
- The command `bash tools/gate.sh` completed with exit status 0.
- The UI JavaScript syntax checks completed with exit status 0.

## Part b Corrections After The Second Review Of 2026-12-14

The review is in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261214T065012Z-8.txt`. For each item, write a test that fails before the correction.

20. A new run after a failed `stat` of the moved feed file confirms the feed file again before each deletion (ADR 0287 item 31). Test: the `stat` fails on both runs, and Studio deletes no old file.
21. A new feed whose layout path is occupied is refused before Studio adds the feed, its draft or its links. Test: after the refusal, the collection is the same as before.
22. A layout change of a feed that has no write yet changes its path only. The first write then goes to the new path, with no old file and no deletion.
23. A layout move on a `manual` file host that keeps the names gives the new feed path to the package, the save, the check and the end of the upload.
24. Each layout change, also a new run of the selected layout, checks the public file lock before it makes a plan. Test: a feed that the first run skipped, and a host that becomes public before the new run.
25. A check of a feed file on a `manual` file host records its result, also a failure, so that the file list gives the last result. Test: an upload that matches and then a check that fails gives "Different on the site".
26. ADR 0339 item 23, technical choice of 2026-12-14: the detection records a folder with the stem of the artist page or the label page of that release as `{artist}` or `{label}`. Test: two releases of two artists in `artist/release/` give one "Found on this host" pattern `{artist}/{release}/`, and a new release of a third artist goes into its own artist folder. The walk of 2026-12-14 found the fault: the pattern was `sara-jade/{release}/`.


### Choices

- An unwritten feed keeps its new path in the move change set until its first write. This preserves Discard and adds no deletion.
- Studio confirms the current feed file before a host deletion. A confirmation error keeps each source file.
- A manual layout move adds no deletion. The upload check confirms the feed bytes before the upload ends.
- If one folder stem identifies the artist page and the label page, detection uses `{artist}` before `{label}`. Detection moves no file.

### Correction Report After The Second Review

Items 20 to 26 are built. The earlier Part b changes stay.

- The first write and the second write confirm the feed file before deletion. The test makes each confirmation fail and checks the source files.
- Feed creation and its page links share a rollback boundary. A path collision preserves the complete collection.
- The first write of an unwritten feed uses its pending path. It needs no source feed file and adds no deletion.
- The manual package, save, check and upload use the pending feed path.
- Each layout change checks the public file lock. A retry with the selected layout also checks this lock.
- Direct manual feed checks record each result by path and address. The file list shows the last result.
- Detection records artist and label folder stems as pattern fields. A new release uses its own artist folder.
- Each regression test gave an error before its correction. The focused API checks and the detection check passed after correction.

### Correction Checks After The Second Review

- The command `bash tools/gate.sh` completed with exit status 0.
- All 1,321 Node tests passed. The Rust tests, Clippy and the document link checks passed.
- The shared STE checker found no error in the new task prose.

## Part b Correction After The Walk Of 2026-12-14

27. The example paths below the select use the first release of the host (ADR 0339 item 25). An artist page, a label page or a publisher page is not a release. The walk of 2026-12-14 found the fault: a host with the artist page `sara-jade.xml` and the release `sink-or-swim` showed `sara-jade/sara-jade.xml` and `sara-jade/sara-jade/Song.mp3`. The correct example is `sara-jade/sink-or-swim.xml` and `sara-jade/sink-or-swim/Song.mp3`. With no release on the host, the example uses the invented release. Test: a host with an artist page and one release gives the paths of the release.

## Part b Corrections After The Third Review Of 2026-12-14

The review is in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261214T074305Z-8.txt`. For each item, write a test that fails before the correction.

28. A found pattern expands as path parts, and an empty part is left out. A new release with no label in `{label}/{artist}/{release}/` gives `artist/release.xml`, with no empty part and no `/` at the start. The path uses the links that the release has when Studio makes it. Test through the API creation route, with and without a label and an artist.
29. A `manual` file host gets a public address after a layout change of an unwritten feed. The self link, the address check and the write use the new path of the layout change. Test the full `check_upload` flow, with the public address added through the API.

### Choices

- Found patterns omit empty path parts. Studio adds no folder and moves no existing file.
- An unwritten feed uses its pending path after a public address change. A written feed uses its current path.
- The pending move stays until the verified write ends. This preserves Discard and adds no deletion.

### Correction Report After The Third Review

Items 28 and 29 are built. The earlier Part b changes stay.

- Found patterns expand each path part through `host_layout::paths`. Empty parts and the last slash do not add empty folders.
- API creation tests cover releases with no page links, an artist page, and artist and label pages.
- The creation tests cover feed files in and adjacent to the release folder. Releases with an artist also complete a write.
- An unwritten feed uses its pending path for the folder address, the manual self link and the verified write.
- The manual test adds the public address through the API. The full `check_upload` flow then records the new path.
- Each regression test gave an error before the corrections. All 26 API layout tests passed after the corrections.

### Correction Checks After The Third Review

- The command `bash tools/gate.sh` completed with exit status 0.
- The Rust tests, Clippy, all 1,321 Node tests and the document checks passed.
- The shared STE checker found no error in the new task prose.

## Part b Correction After The Fourth Review Of 2026-12-14

The review is in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261214T081658Z-8.txt`.

30. When a discard removes a pending feed move, Studio calculates the feed address again from the restored path and the current public address of the host. Test, through `check_upload` and with the self link: an unwritten `manual` feed at `artist/release.xml`, a change to "All files in one folder", a public address added through the API, then a discard. The address, the self link and the package then all use `artist/release.xml`. Write the test before the correction.
