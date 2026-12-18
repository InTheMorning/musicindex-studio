# Studio v1 Task 352: A File Moves With Its Address

Source: [UI finding 199](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 7, 9, 10 and 29, in the core and the API. [ADR 0299](../adr/0299-feed-moves-and-retirement.md) items 80 to 94 for the old copy, [ADR 0043](../adr/0043-phase-9-connectors-and-the-interface-change.md) for the check of a new file, and [ADR 0343](../adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) for the fact about Music Index.

Priority: after task 351. The main session reviews and commits the task. Task 353 adds the line under the field and its buttons. Task 354 adds the Files sheet and its rename, move and delete (items 13 to 24 and 28).

Status: written.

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
