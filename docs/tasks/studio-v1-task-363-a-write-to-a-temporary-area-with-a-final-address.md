# Studio v1 Task 363: A Write To A Temporary Area With A Final Address

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), parts 201a and 201b. A tester wrote a page to a temporary area with a final public address, and each write failed.

Decision: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 61, 62, 65 and 76. Read it first. It owns each rule of this task. [ADR 0122](../adr/0122-a-new-user-starts-with-a-default-file-host.md) items 5 to 10 own the temporary area. In the text below, an item number with no ADR is an item of the archived ADR 0360. The item map of ADR 0366 gives the new item.

Priority: first of four. [Task 364](studio-v1-task-364-review-the-upload-sheet-and-the-card-of-a-temporary-area.md), [task 365](studio-v1-task-365-keep-this-file-host.md) and [task 366](studio-v1-task-366-studio-links-the-feeds-below-a-public-address.md) follow it. The main session reviews and commits the task.

Status: built. An independent review examined the change, and the main session corrected the defects that it confirmed. The section "After The Review" gives each correction and each open point.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text and comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. No feed rule in the UI (ADR 0065). If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it.

Technical choice of the main session: the write of item 2 makes the version of the feed when each file is in the area. A write to a folder file host does the same. Item 5 holds back only the announcement until **Check** finds the feed file. The operator can change this choice.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Folder destination | extend | crates/core/src/manual_upload.rs | `folder_destination` near line 1617 gives the public folder of a `local` file host only. A `temporary` file host with a `base_url` must give the same value. |
| Write pipeline | reuse | crates/core/src/pipeline.rs | `write_draft_signed_inner` near line 6735 skips `confirm_new_addresses` and holds back the announcement when `folder_destination` gives a value (near lines 6772 and 6895). |
| Held announcement | reuse | crates/core/src/manual_upload.rs | `announce_checked_folder` near line 1714 queues the announcement after **Check** finds the feed file with the same bytes. |
| Temporary area | reuse | crates/core/src/connector.rs | `from_row` near line 891 opens the area as a `LocalFolder` with the `base_url` of its config. |
| Address check | extend | crates/core/src/web.rs | `Web::check` near line 373 changes the error of `media_facts` to text. The HTTP status of `WebErrorKind::Status` must stay available to the pipeline. |
| Pipeline error | extend | crates/core/src/pipeline.rs | `confirm_new_addresses` near line 8231 gives `PipelineErrorKind::NotReachable` for each failed check. Add the difference between an answer with a status and no answer. |
| API error map | extend | crates/api/src/error.rs | `pipeline_status` near line 284 gives the code `not_reachable`. Add a code for an answer with a status that is not a success. |
| UI error model | extend | crates/api/ui/errors.js | The entry `not_reachable` near line 14 gives the step of item 17. Add the entry of item 16. |
| Pipeline tests | extend | crates/core/tests/pipeline.rs | `a_write_to_a_public_folder_keeps_one_announcement_for_the_address_check` near line 4111 is the pattern for the new tests. |
| Temporary area tests | extend | crates/api/src/tests.rs | `a_new_album_on_the_temporary_area_has_a_placeholder_and_writes_its_file` near line 20614. |
| Error model tests | extend | crates/api/ui-tests/errors.test.mjs | The test "each separated error gives its cause and its next step". |

## Rules

- Studio writes no file to the final address of a temporary area, and the write makes no request to it (ADR 0360 item 2 and the first invariant).
- Studio announces no feed that **Check** did not find at its public address (the second invariant).
- A temporary area with no final public address does not change (item 6).
- A folder file host and a `manual` file host do not change.
- The error text of item 16 names the address and the status. The step is the text of item 16 as written.

## Work

1. The core: a `temporary` file host with a final public address gives a folder destination. Each file goes into the area at the path that its final address gives (item 1).
2. The core: the write to that area makes no request to the final address and is complete when each file is in the area (item 2). The announcement waits for **Check** (item 5).
3. The core: the address check keeps the HTTP status. A failed check with a status and a failed check with no answer give different error kinds.
4. The API: the two error kinds give two codes. The answer has the address and the status.
5. The UI model: the step of item 16 for an answer with a status, and the step of item 17 only for no answer.

## Acceptance Criteria

Mechanical:

1. A core test: a write to a temporary area with a final public address succeeds. The test server of the final address gets no request, and each file is at the path that its address gives.
2. A core test: the same write queues no announcement. After a check that finds the feed file with the same bytes, the announcement is in the queue.
3. A core test: a write to a temporary area with no final public address gives the same result as before this task.
4. A core test: the public address of an S3 or SFTP file host answers 404. A write to it gives the new error kind with the address and the status 404. The same write with no answer gives `NotReachable`.
5. A Rust test in `crates/api/src/error.rs`: each of the two kinds gives its code.
6. A Node test: the error model gives the step of item 16 for the new code, and the step of item 17 for `not_reachable` and `network`.
7. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual: none. The error notice uses the layout that exists, and task 364 has the visual checks of the area.

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.

## After The Review

An independent review examined the change on 2026-12-22. The main session confirmed these defects in the code and corrected them:

- A move from a different file host to the area keeps stage 2 of [ADR 0382](../adr/0382-feed-moves-retirement-and-copies.md) items 41 to 45. The first version delayed the read for each write to the area. The file host from before then got a pointer to an address with no file. The test `a_move_from_a_file_host_to_an_area_with_a_final_address_keeps_stage_2` guards it.
- `Web::check_public_address` gives `PublicAddressStatus` only for an answer with a status. Each other failure gives `NotReachable` with the text from before this task. The first version gave `BadAddress`, which is the code of a feed field and which stopped the remaining checks.
- `Web::media_facts` examines the status of its ranged request. Status 416 passes, because it is the answer for an empty file. Before, a host that answered `HEAD` with a success and no length passed with each status of the ranged request.
- The guard of **Send the Podping Again** reads the held announcement. A feed with a held announcement waits for **Check**, also when the area lost its final address or the feed lost its file host. This guard now applies to a folder file host too.
- Criterion 1 counts each request to the test server. Criterion 3 compares the GUID with the placeholder from before the write.

Open points. The main session did not examine them in the code. Each one is an inference of the review:

- A move from a file host with an API to an area with a final address makes one read of that address and is refused until the file is public. ADR 0360 item 2 does not give this case. Its section "Open Points" has the question.
- A granted write requests the server time with `HEAD` at the feed address.
- A draft with an `itunes:new-feed-url` below the final address, and a changed live stream below it, cause a request at the write.
- A feed on a different file host that puts only its media files into the area requests the address of each file.
- The Files sheet requests the final address after an add or a move in the area. The UI reads the public feed after a write. [Task 364](studio-v1-task-364-review-the-upload-sheet-and-the-card-of-a-temporary-area.md) examines the two.
- The skip of `check_public_base` compares the address text. An address with a different letter case in its host name gets the request from before this task.
- `check_public_base` gives `network` for an HTTP status (item 16).
- After a write that fails after the feed file, the record of the last **Check** can be for different bytes.
- A second write after a failed confirmation can give a package without the media files of the first write.
- A new feed can get the ID of a removed feed, and with it the check records of that feed.
