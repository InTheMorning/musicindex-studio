# Studio v1 Task 352: A File Moves With Its Address

Source: [UI finding 199](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 7, 9, 10 and 29, in the core and the API. [ADR 0299](../adr/0299-feed-moves-and-retirement.md) items 80 to 94 for the old copy, [ADR 0043](../adr/0043-phase-9-connectors-and-the-interface-change.md) for the check of a new file, and [ADR 0343](../adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) for the fact about Music Index.

Priority: after task 351. The main session reviews and commits the task. Task 353 adds the line under the field and its buttons. Task 354 adds the Files sheet and its rename, move and delete (items 13 to 24 and 28).

Status: implemented. The required tests and the gate passed.

Main session choice, 2026-12-18: the plan gave items 19 to 21 to this task. They go to task 354 with the Files sheet, because each of them starts from that sheet. This task gives the move of one file address in one feed. Task 354 uses it for a file that a feed uses (item 20).

Main session choice, 2026-12-18: Music Index gives no feed XML. Thus Studio uses two facts for item 29. Music Index has the feed (`IndexReads::feed` or `MusicIndex::feed_url`), and the hosted version of the feed (the base XML of the draft) names the old address. When the two facts are true, the move gives the Warning of item 29.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Draft operations | reuse | crates/core/src/collection.rs | `DraftOperationKind` near line 1569. `Copy` puts a library file at a path. `Hold` keeps the old copy and records it at the write (ADR 0148 item 7). |
| Plan of the write | reuse | crates/core/src/pipeline.rs | `host_operations` near line 4845 turns each draft operation into a host operation. `put_uploads_and_copies` near line 8013 writes, and `confirm_new_addresses` near line 8126 checks the new file. |
| Old copies after the write | reuse | crates/core/src/pipeline.rs | `record_old_copies` near line 8295. The route `GET /feeds/{id}/moves` and `delete_old_copies` in crates/api/src/routes.rs near line 9600 give "Review the Deletion". |
| A move of the files of a release | reuse | crates/api/src/routes.rs | `apply_release_move` near line 9320 adds `Copy` and `Hold` operations. Use the same way for one file. |
| Address to host path | reuse | crates/core/src/host_layout.rs | `address_path` near line 111. |
| Public address of a host path | reuse | crates/core/src/connector.rs | `public_url` of each host. |
| Library file of an address | reuse | crates/core/src/missing_file.rs | `upload` near line 169 finds the library file and the host path of an address. |
| Status read of one address | reuse | crates/core/src/feed_reads.rs | `FileReads::status` of task 351. |
| Music Index has the feed | reuse | crates/core/src/musicindex.rs | `feed_url` near line 927 and `feed` near line 937. |
| Review rows | extend | crates/core/src/review.rs | `missing_file_rows` near line 2590 gives a row with a level and a text. Add the Warning of item 29 in the same form. |
| Undo of a draft operation | reuse | crates/api/src/feed_check.rs | The repair **Upload the File** of task 351 adds a `Copy` operation, and an undo removes it. Use the same undo path. |

## Rules

1. Read `AGENTS.md` and ADR 0352 items 7 to 12 and 29. Then read ADR 0299 items 76 to 94, ADR 0148 items 7 to 13, ADR 0043 and ADR 0065.
2. Use each base component of the table. Do not make a changed copy of a component. Do not add a draft operation kind.
3. The core decides each condition and each text. The UI only shows them (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
6. No test sends a request to a host outside the computer (ADR 0045). Use the test servers and the scripted reads of the core.
7. Nothing changes on a file host before the write (ADR 0352 item 9).

## Work

1. A core function gives the facts of an address change of one file field of a draft: the old address and the new address. It gives:
   - `movable`: true when the old address is a library file on a file host of the feed, and the new address is on the same file host (item 7). Use `address_path` and the public address of the host.
   - `status`: the result of one status read of the new address with `FileReads::status`: present, missing with its HTTP status (404 or 410), or unknown (item 10). An address that a `Copy` operation of the draft puts on the file host is not missing.
   - `index_has_old`: the fact of item 29, as the main session choice above gives.
2. An API route gives these facts for a feed: `POST /api/v1/feeds/{id}/file-address` with the body `{ "old": ..., "new": ... }`. The status read runs with no lock of the workspace, as the reads of the feed check do.
3. A core function and an API route put the move of item 9 into the draft: `POST /api/v1/feeds/{id}/file-moves` with the same body. The route refuses an address change that is not `movable`. The move is a `Copy` of the library file to the new host path and a `Hold` of the old host path on the same host. A second call for the same move adds nothing. The route gives the new diff, as the repair route of the feed check does.
4. **Keep It There** and **Undo** remove the move: `DELETE /api/v1/feeds/{id}/file-moves` with the same body removes the two operations. An undo of the draft also removes them, as it removes the operation of **Upload the File**.
5. After the write, the new file is at the new path and the write checks it (ADR 0043). The old copy is an old copy record, and the route `GET /feeds/{id}/moves` lists it (ADR 0299 items 80 to 94).
6. Review gives a Warning row for each move of the draft when `index_has_old` is true (item 29): "Music Index has this file at the old address. Apps can get an error until Music Index reads the changed feed." The write continues.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- No feed rule in the UI (ADR 0065).
- Do not change a file in `crates/api/ui/`. Task 353 owns the UI. The Review row of Work item 6 shows in the UI in task 353.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `bash tools/gate.sh`.

## Acceptance Criteria

Mechanical:

- A core test: an address change on the same local folder file host gives `movable` true. A new address on a different file host, and an old address that is not a library file, give `movable` false.
- A core test with scripted reads: a new address that gives 404 has the status missing with 404. An address that gives 200 is present. A read error gives unknown. An address that a `Copy` operation of the draft puts on the host is not missing.
- A core test: the move of Work item 3, then the change of the address in the draft and a write, puts the same bytes at the new path of a local folder file host. The old file stays, and `old_copies` has one record for it.
- A core test: an undo of the move, or the remove of Work item 4, gives a write with no copy and no old copy record.
- A core test: two calls of the move add one `Copy` and one `Hold`.
- A core test: Review gives the Warning of item 29 when Music Index has the feed and the base XML names the old address. Review gives no such row when Music Index does not have the feed.
- An API test: `POST /file-address` gives the three facts. `POST /file-moves` refuses a change that is not movable, and adds the move for a movable change. `DELETE /file-moves` removes it.
- The existing tests pass, or a test changes only where ADR 0352 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual: none in this task. Task 353 gives the visual checks of the line under the field.


## Implementation Check

The core supplies the address facts and the draft move operations. Network reads run without the workspace lock.
The existing write pipeline checks each new file. It records the file from before the move for a subsequent deletion.
Review supplies the Warning from ADR 0352 item 29. The UI files have no changes.

Changed files:

- `crates/core/src/file_address.rs`: address facts, status reads, move operations, removal, and operation undo.
- `crates/core/src/feed_reads.rs`: the shared `FileReads::status` method.
- `crates/core/src/lib.rs`: the public module.
- `crates/core/src/missing_file.rs`: access in the crate to the existing library file lookup.
- `crates/core/src/review.rs`: the Warning rows for file moves.
- `crates/core/tests/pipeline.rs`: six new core tests and a host type parameter for the shared audio fixture.
- `crates/api/src/file_address.rs`: the three API operations and unlocked reads.
- `crates/api/src/lib.rs`: the route registrations.
- `crates/api/src/routes.rs`: Review rows and operation undo.
- `crates/api/src/tests/feed_check.rs`: two new API tests.
- `docs/tasks/studio-v1-task-352-a-file-moves-with-its-address.md`: this record.

New tests:

- `file_address_facts_check_the_host_library_status_and_planned_copy`: host selection, library bytes, HTTP status, and a planned copy.
- `file_address_read_failure_gives_unknown`: an unanswered status read and an unanswered index read.
- `file_address_move_is_idempotent_and_write_keeps_the_old_copy`: two calls, unchanged bytes, and one record of the file before the move.
- `file_address_remove_and_operation_undo_write_without_a_move`: removal and undo through each operation, with no copy after the write.
- `file_address_review_warns_only_for_a_held_feed_and_an_address_in_the_base`: the index fact, the address fact, and the Warning text.
- `file_address_write_checks_the_new_copy_before_it_records_the_old_copy`: a refused public address check and a correct retry.
- `file_address_routes_give_facts_refuse_add_remove_and_undo`: API facts, refusal, two calls, Review, removal, and operation undo.
- `file_address_status_read_does_not_hold_the_workspace_lock`: a different workspace request completes while the status read waits.

The existing tests keep their behavior. The shared audio fixture accepts a host type.
All test hosts are local or scripted.

Results:

- `cargo test -p studio-core`: passed.
- `cargo test -p studio-api`: passed, with 698 unit tests and the build information test.
- `cargo test -p studio-core --test pipeline file_address`: passed, with all six new core tests.
- All eight new tests passed in the last gate.
- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `bash tools/gate.sh`: passed, with all Rust tests, 1384 Node tests, the ADR guard, and document links.
- `git diff --check`: passed.
- Shared prose checker: ran on the task file and the added prose.
  The task file reports existing prose findings. The added prose reports technical terms, such as Review and base XML.
  Confirmed defects in the added prose were corrected. Technical meanings and the required Warning text were kept.

The shared prose checker covers its configured rules. Its result does not prove full ASD-STE100 compliance.

## Review Corrections

The independent review of 2026-12-18 found these defects. The main session confirmed them in the code. Correct each one, and add a test for each one.

1. An undo of one move can remove a different move. A library file can be at two addresses A and B, with the moves A→X and B→Y. An undo of the `Hold` of A removes the two `Copy` operations and leaves the `Hold` of B. Correct the pairing with no new operation kind and no schema change. The old host path and the new host path come from the two addresses, through `address_path`. The removal of one move removes only the `Copy` at its new path and the `Hold` at its old path. An undo of one operation removes its partner only when no other operation of the same library file needs that partner.
2. `movable` needs the bytes in the library. ADR 0352 item 7 needs only a library file on a file host of the feed. A file that the library knows only as a record, for example on a server with `--hold-assets off`, must also move. Separate the condition of item 7 from the check for local bytes. Use the existing way of the write to get the bytes of a `Copy` from the file host (`copy_operation` near line 4723 of `pipeline.rs`, and ADR 0204 item 12). If the write cannot get those bytes with no new mechanism, stop and report.
3. **Keep It There** does nothing when the local bytes went away after the move. `remove` calls `destination`, which needs the bytes. The removal must not need the bytes or the condition of item 7. It uses the two addresses only, as item 1 gives.
4. `pipeline::planned_upload_addresses` can read a file host while the workspace is locked. `host_has_file` calls `inventory::host_sha` when the inventory has no SHA-256. The function serves `file_address::inputs` and `missing_file::set_repairs` (task 351), and each runs under the lock. Make `planned_upload_addresses` use only the stored facts of the collection. A host file with no stored SHA-256 counts as not on the host, so the address counts as planned. A test shows that the function sends no read to the connector.


Correction record, 2026-12-18:

- Address removal selects the `Copy` at the new path and the `Hold` at the path before the move.
- Operation undo keeps a partner when a different operation of the same library file can use it.
- Move eligibility uses the library record. Local bytes are not necessary.
- A write with `--hold-assets off` gets the bytes through the existing copy path from the file host.
- Address removal needs no bytes, library record, or eligibility check.
- Planned uploads use stored host facts. An address with no stored SHA-256 counts as planned, without a connector read.
- The schema and the operation kinds have no changes.

Files changed in this correction run:

- `crates/core/src/file_address.rs`: move eligibility, address removal, and operation undo.
- `crates/core/src/missing_file.rs`: shared library record lookup, with a check for local bytes.
- `crates/core/src/inventory.rs`: path plans from stored host facts.
- `crates/core/src/pipeline.rs`: planned uploads from stored host facts.
- `crates/core/tests/pipeline.rs`: four regression tests and two repair fixtures.
- `docs/tasks/studio-v1-task-352-a-file-moves-with-its-address.md`: this correction record.

New tests in this correction run:

- `file_address_remove_and_undo_preserve_other_moves_of_the_same_file`: address removal and operation undo with two moves of one library file.
- `file_address_record_without_local_bytes_moves_from_the_host`: eligibility and a write from the host with no local bytes.
- `file_address_removal_needs_no_bytes_or_library_record`: address removal after the bytes or the library record went away.
- `file_address_planned_upload_uses_stored_facts_without_a_host_read`: planned uploads and missing-file repairs with no stored hash or connector read.

Changed tests in this correction run:

- `missing_file_repair_uploads_the_same_bytes_at_the_feed_address`
- `a_missing_file_with_no_library_bytes_warns_and_does_not_stop_the_write`

These tests record the host hash before the file disappears.
They examine the repair with local bytes and the Warning without local bytes.
The new test checks the changed rule for an address with no stored hash.

Results of this correction run:

- `cargo check -p studio-core`: passed.
- `cargo test -p studio-core --test pipeline file_address`: passed, with all ten file-address tests.
- `cargo test -p studio-core --test pipeline missing_file`: passed, with all three repair tests.
- `RUST_TEST_THREADS=4 cargo test -p studio-core`: passed.
- `cargo test -p studio-api`: passed, with 698 unit tests and the `build_info` test.
- `RUST_TEST_THREADS=4 bash tools/gate.sh`: passed, with formatting, Clippy, all Rust tests, 1384 Node tests, and the two document checks.
- `git diff --check`: passed.
- Shared prose checker: passed for this correction record.
  The shared checker reports errors in existing text of the full task file.

This run made no commit and staged no files.
