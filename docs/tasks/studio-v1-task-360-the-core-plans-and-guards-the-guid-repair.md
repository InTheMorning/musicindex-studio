# Studio v1 Task 360: The Core Plans And Guards The GUID Repair

Source: the operator request of 2026-12-21 for the detection and the repair of a GUID that a different address holds.

Decision: [ADR 0357](../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 14 to 21. Read it first. It owns each rule of this task. [ADR 0249](../adr/0249-studio-strongly-discourages-a-feed-guid-change.md) owns the guard of a GUID change.

Priority: after [task 359](studio-v1-task-359-the-core-finds-a-guid-that-a-different-address-holds.md). [Task 361](studio-v1-task-361-the-inbox-and-the-found-list-show-the-guid-repair.md) follows it. The main session reviews and commits the task.

Status: open.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). This task changes no UI file. If a rule of ADR 0357 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-21 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261221T210418Z-10.txt`. Examine each location before you use it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| GUID of a new feed | extend | crates/core/src/pipeline.rs | The code near line 1815 selects the UUID v5 of the address, or a UUID v4 on a `manual` file host that changes file names. Make it one function that the new feed and the repair call. Do not copy it. |
| Draft link correction | extend | crates/core/src/pipeline.rs | `assign_real_guids` near line 2002 and `relink` near line 2330 change channel and publisher remote items. Extend them to each place of a `podcast:remoteItem`, with the `feedUrl` rules of item 17. |
| GUID change guard | extend | crates/core/src/pipeline.rs | `guid_change_at` near line 2592 and the write stop near line 6342. Add the mark of the repair of item 19. |
| Change set | reuse | crates/core/src/change_set.rs | One change set for the GUIDs and the links, with its discard (item 18). |
| Two sides of a link | reuse | crates/core/src/publisher/page_change.rs | The page changes that Review writes for the two sides of a link (ADR 0251). |
| Accept plan of the Inbox | reuse | crates/core/src/inbox.rs | `accept` and `Acceptance` near line 785 show how an Inbox action gives a plan with its counts before Review. Use the same form. |
| Inbox routes | extend | crates/api/src/inbox.rs | Add the route for the plan of the sheet and the route that applies it. |
| Remote item helper in musicindex-lib | new | crates/core/src/pipeline.rs | Searched ~/build/musicindex-lib on 2026-12-21: it has no remote item rewrite helper and no UUID v5 helper. The code stays in Studio. |

## Rules

- An item GUID does not change. The `feedUrl` and the `itemGuid` of a link do not change (item 17).
- The sheet counts and the applied changes come from one plan (item 15).
- The core accepts a write with no typed title only when the draft has the mark of the repair and the GUID of the draft is the GUID of that mark. Each other GUID change keeps ADR 0249 items 3 and 4. A grant write keeps ADR 0249 item 5.
- The plan writes no feed. Review writes.

## Work

1. One function for the GUID of a feed at a public address (item 16).
2. The plan of item 17 for one held GUID and for a list of held GUIDs. It gives the feeds that get a new GUID, the links that change for each feed of the collection, and the count of links with a different address.
3. The apply step of item 18: the new GUIDs and the changed links go into the drafts as one change set. Discard puts each value back.
4. The mark of the repair in the draft, and the guard of item 19.
5. **Keep the Old GUID** of item 20: the GUID of that feed and each link that the plan changed for it go back.
6. After the write, the known GUID is the new GUID, and the write sends the podping (item 21).
7. The server routes for the plan and for the apply step. The view of the guard gives a flag that the panel needs no typed title.

## Acceptance Criteria

Mechanical:

1. A core test: the new GUID is the UUID v5 of the public address. A `manual` file host that changes file names gives a UUID v4.
2. A core test of the plan for a collection with a release, an artist page, a publisher page and a playlist. Each link with the address of the collection feed or with no `feedUrl` changes. A link with the held address stays. A link with a different address stays and is in the count. Each `itemGuid` and each `feedUrl` stays.
3. A core test: the plan for two held GUIDs gives one change set, and discard puts each GUID and each link back.
4. A core test: a write with the mark of the repair and its GUID passes with no typed title. A write with the mark and a different GUID stops. A grant write stops.
5. A core test: **Keep the Old GUID** for one feed of a change set with two feeds puts back that feed and its links only.
6. A core test: after the write, the known GUID is the new GUID.
7. A server test: the plan route gives the counts of item 14, and the apply route gives drafts with the same changes.
8. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual: none. This task changes no UI file.

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
