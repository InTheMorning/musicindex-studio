# Studio v1 Task 359: The Core Finds A GUID That A Different Address Holds

Source: the operator request of 2026-12-21 for the detection and the repair of a GUID that a different address holds.

Decision: [ADR 0357](../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 1 to 5, 9, 12 and 13. Read it first. It owns each rule of this task. [ADR 0356](../adr/0356-the-inbox.md) owns the Inbox.

Priority: first of three. [Task 360](studio-v1-task-360-the-core-plans-and-guards-the-guid-repair.md) and [task 361](studio-v1-task-361-the-inbox-and-the-found-list-show-the-guid-repair.md) follow it. The main session reviews and commits the task.

Status: done. The run of ChatGPT Sol built each part, and the main session read the diff and ran the gate. The collection schema is 76 (the table `kept_guids`). Open: the found list makes its reads one feed after the other, and the time for a host with many feeds is not measured.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). This task changes no UI file. If a rule of ADR 0357 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-21 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261221T210418Z-10.txt`. Examine each location before you use it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Music Index client | extend | crates/core/src/musicindex.rs | `feeds_by_url` near line 983 drops each answer that is not a `feed_url` match. Add a read that gives the match kind and the GUID. Do not change the result of `feeds_by_url`. |
| Inbox core | extend | crates/core/src/inbox.rs | `refresh`, `Snapshot`, `view` and `decline` give the waiting links. Add the held GUIDs to the same snapshot, the same view and the same count. |
| Hosted feed read | reuse | crates/core/src/inbox.rs | `verify_candidate` reads the hosted file of a different feed with the guard of ADR 0057. Use the same read for the held address. |
| GUID from an address | reuse | crates/core/src/guid.rs | `podcast_guid_for_url` gives the UUID v5 for the fourth condition of item 3. |
| Declined state | extend | crates/core/src/collection.rs | `link_declined` and `set_link_declined` store a declined link. Store "You keep the GUID" for a held GUID in the same way. |
| Inbox routes | extend | crates/api/src/inbox.rs | The routes of the Inbox. Add the held GUID rows to the view answer, and a route for **Keep the GUID** and **Show Again**. |
| Found list | extend | crates/api/src/routes.rs | `connector_feeds` gives the found files of a file host search. Add the held GUID fields of item 5 to each found file that has a public address. |
| Inbox tests | extend | crates/core/tests/inbox.rs | The test server and the index rows of the Inbox tests. |

## Rules

- The proof of a held GUID is the feed at the held address, not the index (item 2).
- The core gives each value of item 5. The UI calculates nothing.
- A failed index read or a failed read of the held address gives no held GUID and no error for the user. The Inbox read of the waiting links continues.
- The detection writes no feed and changes no draft.

## Work

1. The client: a read of `GET /v1/feeds/by-url` that gives each match with its kind (`feed_url`, `copy` or `observed_url`) and its GUID. A read of the held address of a GUID from `GET /v1/feeds/{guid}`.
2. The core: a candidate is a `copy` match with the GUID of the hosted file of the collection feed (item 1).
3. The core: the read of the held address and the four conditions of item 3. Each condition has its own code path and its own test.
4. The core: the held GUIDs in the snapshot at the start step and at **Refresh** (item 4), with the values of item 5.
5. The core: the view gives the rows of "To repair", and the count of the Inbox is the sum of item 9.
6. The core: **Keep the GUID** and **Show Again** (item 12), and the two conditions of item 13.
7. The server: the view answer, the route of item 12 and the found list fields of item 4.

## Acceptance Criteria

Mechanical:

1. A Rust test of the client: a `copy` answer gives its match kind and its GUID. `feeds_by_url` gives only a `feed_url` match for the same answer.
2. A core test: a candidate is a held GUID when the held address gives the same `podcast:guid`.
3. Four core tests, one for each condition of item 3: no feed or a different GUID at the held address, a redirect or `itunes:new-feed-url` to the collection feed, a held address in the collection, and a GUID that is the UUID v5 of the address of the collection feed. Each gives no held GUID.
4. A core test: the view gives the values of item 5 for a held GUID, and the count is the waiting links of "To confirm" plus the rows of "To repair".
5. A core test: after **Keep the GUID** the row is in the fold with the cause "You keep the GUID" and is not in the count. **Show Again** puts it back.
6. A core test: a failed index read gives no held GUID, and the waiting links of the same read stay.
7. A server test: the found list gives the held address for a found file with a held GUID.
8. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual: none. This task changes no UI file.

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
