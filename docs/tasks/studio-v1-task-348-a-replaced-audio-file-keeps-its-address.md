# Studio v1 Task 348: A Replaced Audio File Keeps Its Address

Source: a request of the operator on 2026-12-17: a way to put a new MP3 file over the old file of a track.

Decisions: [ADR 0351](../adr/0351-a-replaced-audio-file-keeps-its-address-and-the-track-menu-offers-the-replacement.md), with [ADR 0040](../adr/0040-replace-the-audio-of-a-track.md) for each rule that ADR 0351 does not change.

Priority: next. The main session reviews and commits the task.

Status: done. The mechanical checks and the visual checks of the main session passed on 2026-12-17. The check of a real write to a file host is open for the operator.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track move menu model | extend | crates/api/ui/order.js | `trackMoves` near line 29 gives the moves of a track row. Add the replacement item before the moves. |
| Track rows of a release | extend | crates/api/ui/editor.js | `AlbumTrackRows` near line 4076 gives the menu **More** through `MenuControl`. |
| File pick of a field | reuse | crates/api/ui/editor.js | `useFilePick` near line 970 and `ChooseFile` near line 1202. The track page uses the field `track-audio` near line 4556. |
| Upload options of a replacement | reuse | crates/api/ui/picker.js | `uploadOptions` near line 225 sends `replace` and `replaces`. |
| Upload route | extend | crates/api/src/uploads.rs | The `replace` and `replaces` fields near line 116. |
| Import into the release folder | extend | crates/core/src/pipeline.rs | `import_file` near line 5141. The hash name near line 5368. |
| Host path of a library file | extend | crates/core/src/inventory.rs | `file_path` near line 849 uses the folder of the replaced address. The planned address near line 898. |
| Asset upload of the write | extend | crates/core/src/pipeline.rs | The asset write with `Expected::Absent` near line 7908. The upload plan near line 4832. |
| Deletion of an old copy | reuse | crates/core/src/pipeline.rs | The deletion plan near line 4933 and the deletion after the feed near line 6590. The API records old copies near crates/api/src/routes.rs line 9703. |
| Conditional write of a connector | reuse | crates/core/src/connector.rs | `Connector::write_from` with `Expected::Version`. Local and SFTP write a temporary file and rename it. |
| Review row model | extend | crates/api/ui/review.js | The rows of the Review sheet and their warning level. |
| Review sheet | extend | crates/api/ui/editor.js | The Review sheet shows the rows of the model. |

## Rules

1. Read `AGENTS.md`, ADR 0351, ADR 0040, ADR 0033, ADR 0043, ADR 0287 items 31 and 32, and ADR 0293.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core applies each rule (ADR 0065). The UI only shows the result. The UI does not decide if a file keeps its address. The core gives that result.
4. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Work

1. The menu **More** of each track row has "Replace the Audio File…" first, then a separator, then the moves (ADR 0351 item 1). A live item gets no such item (item 3).
2. The menu item opens the file sheet of the field `track-audio` of that track. Use `useFilePick` for that track. The track page does not change (item 2).
3. The core decides if a replacement keeps the address, from the conditions of ADR 0351 item 4. Blossom and a `manual` file host give a new address.
4. When the address stays, the enclosure keeps the old address. The length, the media type and the duration come from the new file. The draft keeps a mark of the replacement on that path (items 5 and 6).
5. The write uploads the new file to the old path before the feed, with `Expected::Version` from the stamp of the inventory. A conflict stops the write before the feed (item 7).
6. The confirmation reads the file at that path and compares the SHA-256. The feed write starts only after it (item 8).
7. After the feed write, the new file takes the name of the old file in the release folder, and the old file leaves the release folder (item 9).
8. When a condition of item 4 is false, keep the ADR 0040 behavior (item 10).
9. A lossless file: apply items 3 to 8 to the MP3 file and to the FLAC file separately (item 12).
10. Review shows the row of ADR 0351 item 13 with the level Warning.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- No feed rule in the UI (ADR 0065).
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- A test folder and a test server go below `target/`. Delete them at the end of the test.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A Node test: the track row menu model gives "Replace the Audio File…" first for a track, and no such item for a live item.
- A core test: a replacement of an MP3 file on a local folder host keeps the enclosure address. The write puts the new bytes at that path before the feed. The release folder then has the new bytes at the old name, and no old file.
- A core test: a file on the host that changed after the scan stops the write before the feed. The file on the host keeps its bytes.
- A core test: a new file with a different extension gives a new address and a deletion of the old copy.
- A core test: a replacement on a Blossom host gives a new address.
- A core test: a replacement of an address that a different track also uses gives a new address. The file at the old address keeps its bytes. This covers two tracks with one address that get two different replacements.
- A core test: a discard after the selection keeps the old file in the release folder.
- A core test: a FLAC file on a track with an MP3 enclosure and a FLAC alternative enclosure keeps both addresses.
- The existing tests of ADR 0040 pass, or a test changes only where ADR 0351 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The open menu **More** of a track row.
- The Review row of a replacement that keeps its address.

## Implementation Record

Implemented on 2026-12-17. The operator requested no commit, no staging and no ADR edits.
The second-run instruction permits a new address when a condition has no answer.
It supersedes rule 4 of this task for those conditions.

The core records each same-address replacement in the draft, with its initial inventory stamp.
The release folder keeps the two files until the write succeeds.
A replacement with unchanged feed facts marks the draft as changed.

The write checks the stamp, reads the current write version and makes a conditional upload.
The write compares the SHA-256 values before it writes the feed.
After the feed write and confirmation, the new file takes the initial library name.
A retry can use bytes that the same replacement uploaded.

The shared-address check examines other tracks, other feeds, their drafts and their `base_xml` files.
The MP3 enclosure and its Standard MP3 alternative on the same track refer to one file.
Each MP3 and FLAC file gets its own selection and write check.
A shared address gets a new address in ADR 0351 item 4.

The track menu uses `MenuControl`, `useFilePick` and `FilePicker`.
Review shows the core paths with the warning of ADR 0351 item 13.
The manual upload sheet names the initial audio file and gives the replacement instruction of item 11.

### Additional Cases With A New Address

Each condition below uses ADR 0040, as the operator instructed.

1. The draft has a pending feed move. The source and destination paths can be different.
2. The draft is missing, the initial enclosure has no unique owning track, or that track has no GUID.
3. The track has more than one FLAC source. Studio cannot select one initial FLAC path.
4. More than one library file names the initial host path, or an unrelated file occupies the proposed library name.
5. Studio cannot read a collection feed from its draft, its recorded copy or its file host.
6. A different pending replacement uses the selected library file. A new hash name gives the second selection a new address.

### Changed Files

- `crates/core/src/audio_replace.rs`: selection, shared-address checks, confirmation and library names.
- `crates/core/src/collection.rs`: migration 72 and the saved draft marks.
- `crates/core/src/inventory.rs`: the planned path of a marked replacement.
- `crates/core/src/lib.rs`: the private replacement module.
- `crates/core/src/people.rs`: feed deletion keeps the replacement marks in its undo record.
- `crates/core/src/manual_upload.rs`: the initial audio address in an upload row.
- `crates/core/src/pipeline.rs`: import, Review paths, conditional uploads and the library update.
- `crates/core/tests/pipeline.rs`: the core tests listed below.
- `crates/api/src/routes.rs`: the replacement paths in the diff response.
- `crates/api/src/tests.rs`: the lossless replacement upload test.
- `crates/api/ui/editor.js`: the track menu, the file sheet and the Review warning.
- `crates/api/ui/order.js`: the track menu model.
- `crates/api/ui/review.js`: the replacement warning rows.
- `crates/api/ui/manualupload.js`: the manual replacement instruction.
- `crates/api/ui-tests/order.test.mjs`: the track menu test.
- `crates/api/ui-tests/review.test.mjs`: the replacement warning test.
- `crates/api/ui-tests/manualupload.test.mjs`: the manual replacement instruction test.
- This task file: the changes, conditions and checks.

### Changed Tests

The existing collection test `a_new_database_gets_the_schema_and_opens_again_with_no_change` expects schema 72.
These migration tests remove the new table to make an earlier schema:

- `the_index_read_migration_keeps_an_existing_write`
- `migration_53_keeps_existing_drafts_change_sets_and_kept_links`
- `migration_70_detects_existing_layouts_without_a_file_move`

No existing ADR 0040 test changed.

Added core tests in `crates/core/tests/pipeline.rs`:

- `same_address_audio_replacement_writes_and_renames_the_library_file`
- `same_address_audio_replacement_stops_after_an_outside_file_change`
- `same_address_audio_replacement_discard_keeps_the_old_master`
- `same_address_audio_with_unchanged_feed_facts_keeps_the_draft_changed`
- `shared_audio_replacements_get_two_new_addresses_and_keep_the_old_file`
- `a_different_audio_extension_uses_a_new_address_and_deletes_the_old_copy`
- `an_audio_address_in_another_feed_or_its_draft_gets_a_new_address`
- `an_audio_address_shared_after_selection_stops_before_the_write`
- `an_unreadable_collection_feed_gives_the_audio_a_new_address`
- `an_unrecorded_library_file_is_kept_when_audio_gets_a_new_address`
- `identical_pending_audio_for_different_tracks_gets_separate_library_files`
- `a_manual_audio_replacement_names_the_old_file_in_its_upload_row`
- `same_address_audio_confirmation_checks_the_hash_before_the_feed_write`
- `lossless_audio_replacement_keeps_both_addresses`
- `blossom_audio_replacement_uses_a_new_address`

Added API test in `crates/api/src/tests.rs`:

- `a_lossless_replacement_upload_keeps_both_hosted_addresses`

Added Node tests:

- `order.test.mjs`: "the track menu starts with audio replacement and a separator (ADR 0351)".
- `review.test.mjs`: "same-address replacements have the Review warning (ADR 0351)".
- `manualupload.test.mjs`: "a manual replacement names the old audio file (ADR 0351)".

### Checks

- `bash tools/gate.sh`: passed. This includes formatting, Clippy, all Rust workspace tests, all Node tests and the document link checks.
- The Rust workspace checks include `studio-core` and `studio-api`. The API suite passed 692 tests, and the pipeline suite passed 236 tests.
- `tools/node --test crates/api/ui-tests/*.test.mjs`: 1,374 tests passed.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy. The copies were deleted.
- `git diff --check`: passed.
- The shared STE checker examined the changed prose. The source names Review and main session stay unchanged.
- Temporary test data used `target/task348-tmp`. The temporary check files and test data were deleted.

The main session must do the visual checks listed above.
