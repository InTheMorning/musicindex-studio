# Studio v1 Task 351: Studio Finds A Missing File

Source: [UI findings 197 and 198](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 1 to 4 and 6, and the core part of item 5. [ADR 0326](../adr/0326-feed-check.md) for the findings and their levels, and [ADR 0316](../adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md) for the reads at page open.

Priority: after task 350. The main session reviews and commits the task. Task 353 adds the line under the field.

Status: open.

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
