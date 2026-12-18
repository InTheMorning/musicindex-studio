# Studio v1 Task 351: Studio Finds A Missing File

Source: [UI findings 197 and 198](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 1 to 4 and 6, and the core part of item 5. [ADR 0326](../adr/0326-feed-check.md) for the findings and their levels, and [ADR 0316](../adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md) for the reads at page open.

Priority: after task 350. The main session reviews and commits the task. Task 353 adds the line under the field.

Status: built. The primary session keeps the visual checks.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Network reads of the feed check | extend | crates/core/src/feed_reads.rs | `gather` near line 355 and `jobs_of` near line 438 select the reads. `FileReads` near line 38 gives string errors. |
| HTTP status of a read | reuse | crates/core/src/web.rs | `WebError::status` near line 82, and the probe with HEAD and a range read near line 392. |
| File addresses of a feed | reuse | crates/core/src/pipeline.rs | `feed_addresses` gives each enclosure, source, image and transcript (task 349). |
| Findings and levels | extend | crates/core/src/feed_check.rs | `FindingKind`, `FindingLevel`, `Facts` and `check` near line 20. `check_item` near line 1021. |
| Route of the reads | extend | crates/api/src/feed_check.rs | `run_reads` near line 169 runs the reads and keeps their facts. |
| Feed check sheet model | extend | crates/api/ui/feedcheck.js | `LEVELS`, `REPAIRS` and `ACTIONS` near line 25, and `checkRows` near line 377. |
| Review | extend | crates/core/src/review.rs | `Review` and `review` near line 170. |
| Review rows | extend | crates/api/ui/review.js | The warning rows near line 14. |
| Upload of a library file | extend | crates/core/src/pipeline.rs | `host_operations` near line 4806 plans an upload when the inventory has no host copy. `put_uploads_and_copies` near line 7940 sends it. |
| Draft operations | extend | crates/core/src/collection.rs | `DraftOperationKind` near line 1569. |

## Rules

1. Read `AGENTS.md` and ADR 0352 items 1 to 6. Then read ADR 0326 items 7, 8, 15 to 17 and 47 to 51, ADR 0316 and ADR 0065.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core decides each finding, its level and each Review row. The UI only shows them (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
6. No test sends a request to a host outside the computer (ADR 0045). Use the test servers of the core.

## Work

1. The reads at page open also read each file address of the feed (item 2). An answer 404 or 410 makes a fact "missing" for that address. Keep the HTTP status of the read. Each other error, and a read with no answer, gives no fact (item 4).
2. A missing file gives the finding `missing_file` with the level Warning (item 3). The text is "{track}: {kind} is not on the file host". The kind is "audio file", "image" or "lyrics file". A cover image gives "The cover image is not on the file host".
3. The finding has a repair. When the library has the bytes of the file, the repair is **Upload the File**. It puts an upload of that library file at its path into the draft. The write then puts the file on the file host. When the library has no bytes, the repair is **Choose a File…**, and the UI opens the file sheet of the field. A missing alternative enclosure source with no bytes in the library has no repair button (ADR 0352 item 5, main session choice). Reuse a draft operation if one fits. If no draft operation fits, stop and report.
4. Review gives one row for each missing file (item 6). When the write puts the file on the file host, the row is a Notice: "Studio uploads {file} with this write." Otherwise the row is a Warning: "{file} is not on the file host." The write continues in each case.
5. The feed check sheet shows the finding with its repair button.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- No feed rule in the UI (ADR 0065).
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- In `crates/api/ui/editor.js`, change only the Review sheet (`ReviewSheet`, for the rows of Work item 4) and the way that a repair of the feed check opens the file sheet of a field (`useFilePick`, for Work item 3). Do not add the line under a field. Task 353 owns that line.

## Acceptance Criteria

Mechanical:

- A core test: a feed with an enclosure, an image and a transcript that give 404 gives three `missing_file` findings with the level Warning.
- A core test: an answer 410 gives the finding. An answer 500 and a read with no answer give no finding.
- A core test: a feed with a `missing_file` finding writes. The finding does not stop the write.
- A core test: **Upload the File** for a library file with bytes puts the file on a local folder file host at the address of the feed, with the same SHA-256.
- A core test: Review gives the Notice row when the write uploads the file, and the Warning row when the library has no bytes.
- An API test: the reads route gives the `missing_file` finding for a test server that answers 404.
- A Node test: the feed check model gives the row of `missing_file` with the level Warning and its repair button.
- A Node test: the Review model gives the two rows of item 6.
- The existing tests pass, or a test changes only where ADR 0352 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`, in both themes at 1280 px and 390 px:

- The feed check sheet with a `missing_file` row.
- Review with the Notice row and with the Warning row.


Main session choice, 2026-12-17: the first run stopped because the constraint did not let the task change `editor.js`. The constraint now permits the two changes that Work items 3 and 4 need.


Main session choice, 2026-12-17: the second run stopped on the repair of an alternative enclosure source. ADR 0352 item 5 now gives the answer.


## Implementation Check

### Implementation Choices

- File read facts use the existing cache of the base file. A page open or **Check Again** reads the addresses again.
- The core keeps each missing address and its HTTP status. The API also gives `http_status` on each missing file finding.
- The shared address list includes each `podcast:image` address.
- Each file address gets one status read. Other reads that fail stay in the list of addresses not read.
- A missing address has no duplicate row in the list of addresses not read.
- Review uses the full file address for `{file}`. It gives one row for each missing address that the draft uses.
- Two cover tags with the same address give one finding. Different fields with different file kinds keep their own findings.
- The repair reuses `DraftOperationKind::Copy`. It changes only the draft. The operation holds the destination path until the write.
- A second upload repair keeps the same draft operation. It does not add a second copy.
- A local library record needs a file on disk before it gets **Upload the File**.
- A locked file host does not stop the check. A `manual` file host keeps its existing file sheet flow.
- The file sheet can use the model path from the core for more artwork and live-item fields.
- The UI contains no new feed rule. It shows core findings and Review rows, and opens the existing file sheet.

### New Tests

| File | Test |
| --- | --- |
| `crates/core/src/feed_reads.rs` | `missing_audio_image_and_transcript_give_three_warnings` |
| `crates/core/src/feed_reads.rs` | `only_404_and_410_make_a_missing_file_fact` |
| `crates/core/src/missing_file.rs` | `missing_sources_have_no_file_picker_and_all_images_are_checked` |
| `crates/core/tests/pipeline.rs` | `missing_file_repair_uploads_the_same_bytes_at_the_feed_address` |
| `crates/core/tests/pipeline.rs` | `a_missing_file_with_no_library_bytes_warns_and_does_not_stop_the_write` |
| `crates/api/src/tests/feed_check.rs` | `missing_file_reads_route_keeps_the_status_and_review_warning` |
| `crates/api/src/tests/feed_check.rs` | `missing_file_upload_repair_adds_a_draft_copy_and_review_notice` |
| `crates/api/ui-tests/feedcheck.test.mjs` | missing files show Warning and the repair from the core (ADR 0352) |
| `crates/api/ui-tests/review.test.mjs` | missing file Review rows keep the core text and level (ADR 0352) |

### Changed Tests

| File | Test | Change |
| --- | --- | --- |
| `crates/core/src/feed_reads.rs` | `a_server_that_gives_no_range_answer_gives_no_fact_and_a_failed_read_is_unreadable` | The expected reads include the file status read. |
| `crates/core/src/feed_reads.rs` | `file_status_is_read_without_a_size_and_a_failed_size_read_is_unreadable` | Replaces `a_size_is_read_only_for_an_enclosure_with_a_size_and_a_failed_read_is_unreadable`. The file gets a status read without an enclosure size. |
| `crates/core/src/feed_reads.rs` | `podcast_episodes_get_only_the_file_status_read` | Replaces `the_episodes_of_a_podcast_get_no_read`. A podcast episode gets a status read, with no file size read or HTTPS compare. |

### Review Corrections Check

All four reported defects were confirmed and corrected.

- The upload repair changes only the draft operation. Undo removes the upload plan and keeps the inventory unchanged.
- A local `Copy` operation at an address that the base feed and draft use plans an upload. The write checks the file bytes when the destination exists.
- One file read gives the HTTP status and the size. The existing HTTPS check keeps its range reads.
- Small open point: podcast episode fields have no file picker. Their findings have no **Choose a File…** button.
- The same rule applies to each podcast episode file field. A live item keeps its existing file picker.
- Review goes to the feed page with the finding in the navigation request.
- The file request waits until its field picker opens. It has no retry limit.

New tests of this run:

| File | Test |
| --- | --- |
| `crates/core/tests/pipeline.rs` | `undo_of_missing_file_repair_keeps_inventory_and_writes_without_upload` |
| `crates/core/src/feed_reads.rs` | `one_file_read_gives_status_and_size_for_each_address` |
| `crates/api/ui-tests/feedcheck.test.mjs` | a missing file request waits for its field picker (ADR 0352) |
| `crates/api/ui-tests/feedcheck.test.mjs` | a mounted field picker receives a missing file request once (ADR 0352) |
| `crates/api/ui-tests/review.test.mjs` | Review keeps the file request in feed navigation (ADR 0352) |

Changed test of this run:

| File | Test | Change |
| --- | --- | --- |
| `crates/core/src/missing_file.rs` | `missing_sources_have_no_file_picker_and_all_images_are_checked` | Also checks that a podcast episode enclosure has no picker or repair. |

### Results

- `cargo test -p studio-core`: pass.
- `cargo test -p studio-api`: pass.
- `tools/node --test crates/api/ui-tests/*.test.mjs`: pass, with 1,384 tests.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- `bash tools/gate.sh`: pass.

The shared STE checker examined the added prose and comments. Required technical names remain unchanged.
The primary session keeps the visual checks.

## Review Corrections

The independent review of 2026-12-17 found these defects. First, confirm each one in the code. Correct each confirmed defect, and report each defect that you cannot confirm.

1. **Upload the File** changes the inventory at once. `missing_file::repair` removes the host file record and keeps the destination path before the write. An undo or a discard removes only the draft operation, and the next write still uploads the file. The repair must change only the draft. The `Copy` operation itself makes `host_operations` plan the upload. When the operation goes away, the upload plan goes away. A core test shows that an undo of the repair gives a write with no upload.
2. An enclosure with a size gets two reads at each page open: the `Status` job and the `Size` job each call `media_facts` for the same address. Each address gets one read. That read gives the status and the size. A core test with `ScriptedFileReads` shows one read for each address.
3. A missing episode enclosure of a podcast with no library bytes gets **Choose a File…**. The handler near `app.js` line 3121 opens the track page, but a podcast has no `TrackPage`, so no picker opens. The button must open the picker of the field that the core gives. If a field has no picker, the core gives no **Choose a File…** for it, as ADR 0352 item 5 gives for an alternative source.
4. **Choose a File…** in Review sends `studio-missing-file`, and only `EditableFeed` gets that event. When Review opens from the narrow outline or from the Inbox, no picker opens. The button must go to the page of the feed and keep the request until the editor gets it.

Sol corrected the four defects in a second run. The main session read the correction diff.

## Main Session Check

The main session walked the UI on 2026-12-18 in headless Chromium. A temporary ignored API test served the feed with scripted file reads, because the desktop file reads refuse a loopback address (ADR 0057). The walk did not go into the commit. The walk examined the feed check sheet and Review in the dark and light themes at 1280 px and 390 px, **Upload the File**, and **Choose a File…** from Review. Each `$fit()` and each fit check at 390 px and 761 px gave no finding, and the console had no error.

The walk found two defects. The main session corrected them:

1. The library file had bytes and a kept path, and the inventory had no record of it on the file host. In that state, the next write uploads the file already, and Review gave the Notice. But the feed check gave a Warning with **Upload the File**. Now `missing_file::set_repairs` reads the addresses that the next write uploads, through `pipeline::planned_upload_addresses`. Such a file gets the level Notice, the reason "Studio uploads it with the next write." and no repair. A feed with no draft has no planned upload. The API test `missing_file_upload_repair_adds_a_draft_copy_and_review_notice` examines the two states.
2. At 390 px, the Warning line of a missing file in Review broke into columns, and its button touched the line. The line is now one span after the alert icon, and the class `missing-file` gives a gap of 8 px.

- Known limit: a Warning row of Review gives **Choose a File…** also when the library has the bytes, as ADR 0352 item 6 gives. **Upload the File** is in the feed check.
