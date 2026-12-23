# ADR 0370: Changes From Outside And Merges

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0129](../archive/adr/0129-a-draft-takes-a-change-of-the-hosted-file.md), Merge a draft with the hosted file.
- Supersedes: [ADR 0186](../archive/adr/0186-the-merge-notice-gives-the-times-of-the-change.md), Show the times in the merge notice.
- Supersedes: [ADR 0211](../archive/adr/0211-studio-follows-a-move-that-a-different-studio-made.md), Follow a move from outside.
- Supersedes: [ADR 0288](../archive/adr/0288-studio-takes-each-change-from-outside-at-the-start.md), Take changes from outside at the start.
- Supersedes: [ADR 0315](../archive/adr/0315-only-a-conflict-from-outside-gives-a-notice.md), Show a start notice only for conflicts.
- Supersedes: [ADR 0343](../archive/adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md), Check public feeds and identify their writers.

## Context

Studio can see a different file at the public address of a feed. It can also find a pointer file that gives a new address. The public check gives the facts that Studio knows. The start step can use the new file or merge it into a draft. When changes conflict, Review gives the user the values to select.

## Decision

### Check The Public Feed

1. After the feed list loads, Studio checks releases, artist pages, label pages, publisher pages and other feeds with public addresses. Each time Overview opens, Studio reads each eligible public feed one time. The file host can record this read in its log. Each feed page checks its feed when it opens. No background worker does this check. Omit feeds with a completed delete.
2. The core compares a SHA-256 hash of the public bytes with the hash of the last file Studio read or wrote. Different bytes give the result `changed` unless the check finds a move or the bytes are known. A change of only an HTTP header does not count. If the file host changes the bytes of a file, the check can give an incorrect result.
3. The first check of a feed with no record sets the baseline and gives no change. Each subsequent Studio read or write records the baseline. After a write, the public address can briefly give the bytes from before the write. Those bytes do not count as a change.
4. For `changed`, the core compares the channel `lastBuildDate` of the two files. The API gives `direction`, `public_date` and `studio_date`. The dates are Unix seconds or null.
   - `newer` means that the public date is later.
   - `older` means that the public date is earlier.
   - `differs` applies if the dates are equal or at least one date is missing.
5. The collection keeps the baseline date in `outside_checks.seen_date`. It keeps the dates of the last `changed` result in `public_date` and `studio_date`. Migration 71 adds the three columns. An older row has no baseline date until a Studio read or write supplies it. A restored result gives the same direction as the initial result.
6. The check reads only public addresses and needs no vault. Studio skips feeds without a public address. It also reads the folder address when it differs from the public address. Each read has a time limit. A maximum of 4 feed checks can run at the same time. The server follows [ADR 0057](0057-the-private-network-guard-of-the-server.md) items 1 to 4.
7. Settings has the check box "Check for outside changes". It starts on. With the box off, a page sends no request for this check.
8. A page opens without waiting for the check. If the read fails, no new notice shows and the last result stays. Before the page has an answer, its notice uses the result from the shared store. In `GET /feeds/{id}/outside`, `read` is true only when this request read the public file successfully.
9. The check writes nothing to a host and changes no draft. For a public change, only the start step or a button in item 22 or 23 can change the draft. The core compares the files, dates and versions and selects the case. The UI shows the result under [ADR 0065](0065-the-core-applies-each-feed-rule.md) item 1.
10. When the feed page opens, the check sends one request to Music Index with the feed GUID. A different address gives the notice "Music Index reads this feed from a different address." with the two addresses. This gives no state mark. If Music Index gives no answer or has no entry, the notice does not show.
11. If Music Index gives the source address of the last move this collection wrote, use the move notice with its podping state. See [ADR 0184](0184-after-a-move-studio-shows-the-podping-of-the-move.md) items 3 to 9, [ADR 0189](0189-a-move-sends-one-podping-of-the-old-address.md) items 3 to 7, [ADR 0191](0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md) item 4 and [ADR 0299](0299-feed-moves-and-retirement.md) item 146.

### Detect And Follow A Move

12. The folder address is the address that the file host gives for the feed path. A pointer file at the folder address gives `moved`, also when the public address is the destination. Its `itunes:new-feed-url` names an address different from the folder address.

    The public file also gives `moved` when `itunes:new-feed-url` differs from the public address. The last read must give no `itunes:new-feed-url` or a different value. Use plain addresses. See [ADR 0076](0076-an-op3-switch-on-feed-settings.md) items 1 and 2.
13. The core gives the move result and the new address. The move takes precedence over `changed`. Studio shows one Warning with the triangle icon. It suppresses "Other sources give a different address." for the same address. The warning says "A different Studio moved this feed." This text also covers moves by other tools.

    It gives "New address", the address, the connected file host name if known, and "The old address has a pointer file."
14. The warning gives **Follow the Move**, **Move It Back…**, **Show the Difference** and **Keep This File Host** in that order. **Show the Difference** opens the comparison in Review when the feed has a file host. **Keep This File Host** hides the warning until the public file changes again.

    Studio shows **Move It Back…** only when both conditions apply. The feed has a file host. A connected file host gives the new address.
15. **Follow the Move** reads the feed at the new address and changes only this collection. It writes nothing to a file host. Studio refuses a failed read or a different `podcast:guid` and gives the reason. `POST /feeds/{id}/outside/follow` gives HTTP 409 with `move_read_failed` or `move_other_guid` for these refusals.
16. If a connected file host gives the new address, Studio sets the file host and path. Studio records the old host path as a pointer file when that path exists.
17. Studio records the new file as its last read. A draft with no edits moves to that file. A draft with edits keeps its edits and uses the merge in Review. After the follow, the public address is the new address and the `moved` result clears.
18. If no connected file host gives the new address, Studio follows as read-only under [ADR 0299](0299-feed-moves-and-retirement.md) items 15 to 27. It keeps the draft, versions and release folder. The plain notice says "This Studio is not connected to the file host of this address. Connect it to edit the feed here." **Connect a File Host…** opens **File hosts**.
19. When a connected file host gives the address of the read-only feed, the notice says "A connected file host gives the address of this feed. Use it to edit the feed here." **Use This File Host** sets the host and path. The media host follows [ADR 0299](0299-feed-moves-and-retirement.md) items 141 to 143 for both buttons. A temporary area follows [ADR 0360](0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) item 11.

    After a completed delete, Studio hides the **Use This File Host** notice. The API gives `false` for `host_for_address`. See [ADR 0261](0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 28.
20. **Move It Back…** first follows the move. It then opens "Move This Release…" with the old file host as the target. Use the feed at the new address as the source of the return. The draft from the pointer file names the new address in `itunes:new-feed-url`.

    The user adds the return to the draft and writes it through Review. The return must put a pointer file at the new address, which is the address Music Index reads. The warning and wait follow [ADR 0299](0299-feed-moves-and-retirement.md) items 71 to 75 and [ADR 0190](0190-review-gives-the-return-wait-of-music-index.md) items 1 to 8.

### Show A Public Change

21. For `changed`, the feed page shows a Warning with the triangle icon. The answer gives `draft_edited` under [ADR 0007](0007-draft-diff-write-and-announce.md) item 6. The UI selects the buttons only from `draft_edited`.
22. With no edits, **Take the New File** reads the public file again. **Show What Changed** opens the comparison in Review. The comparison lists only the public changes and changes no draft.
23. With edits, the warning adds "You have edits that are not written." It shows only if the feed waits for a choice or the change came after the start step. Studio preserves each edit unless the user confirms its removal.
   - **Merge My Edits…** opens the merge in Review.
   - **Take the New File, Discard My Edits…** asks the user to confirm. After a confirmation, Studio discards the draft and reads the public file again.
   - **Keep My Draft** hides the warning until the public file changes again. A later write still checks for a conflict.
24. The warning begins with the sentence for the direction.
   - `newer`: "The public feed is newer than the copy in Studio."
   - `older`: "The public feed is older than the copy in Studio."
   - `differs`: "The public feed is different from the copy in Studio."

   It gives "Public feed: DATE, TIME. Copy in Studio: DATE, TIME." A missing date shows as "no date".
25. The warning names the writer with "Written by TEXT on DATE, TIME". With no `generator`, it says "Written by an unknown app". With no build date, it omits the date and time.
26. The editor offers "Refresh" only for a feed with a hosted version and no check result. A feed page without the editor keeps **Read Again**. The "Refresh" menu item and its busy state follow [ADR 0317](0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md) items 3 and 6.

### Identify The Writer

27. The core reads the channel `generator` and `lastBuildDate` of the public file in each check. The answer gives `writer` with `text`, `studio_version`, `newer` and `written_at`. The time is Unix seconds or null. When the channel has no `generator`, `writer.text` is null.
28. To compare versions, the core requires the text to start with `Music Index Studio `. All text after that prefix must be a SemVer 2.0.0 version, for example `0.1.0-rc.33`. `newer` is true when the writer's version has higher SemVer precedence than the running version. Other text is only for display. It gives null for `studio_version` and `newer`. The public check compares writer versions only for feeds it has read.
29. If `newer` is true, the page shows a Warning independently of the change or move result. It says "A newer Studio wrote this feed (VERSION). This Studio is VERSION. A write from here can use older rules." The warning gives no update command. It clears after an update to a sufficient version or after this Studio writes the feed.
30. The core gives `newer_writer` in the diff from the base bytes of the draft. Review does not compare versions. Before a write, Review asks for one confirmation only when `newer_writer` is true. It asks "Write with an older Studio?" and gives **Cancel** and **Write Anyway**.

    For a change set, Review asks for one confirmation only if a feed has `newer_writer` true. The confirmation names each such feed. Studio permits edits and permits the write after confirmation.

### Take A Change At The Start

31. The start step follows the first check of each feed after the desktop app opens or the user signs in on the server. It runs for `changed`. Studio skips `moved` and keeps its warning. A feed with edits and no file host also skips this step and keeps its warning. The merge needs a file host.
32. An unchanged hosted file gives `same`. If the file changed and the feed has no draft or no edits, the core gives `taken`. It takes the hosted file as **Take the New File** does.

    With edits and no conflict, the core applies the merge without a plan on screen and gives `merged`. The new hosted file becomes the draft base and each edit stays. A conflict gives `choose`. The draft stays unchanged and waits for the user's choice.
33. The UI calls `POST /feeds/{id}/outside/take` for each eligible changed feed. A maximum of 4 calls can be active at the same time. The core selects and applies the case of item 32. If the host needs a locked vault, the route gives `vault_locked`. After the first unlock, Studio does the step for each feed that waited.
34. The start notice gives only information that helps the user do a task. Each button must do what its label says. Studio shows a start warning only when a conflict needs a choice. A taken or merged feed gives no Overview notice. Studio checks it again and reloads the feed list. Its tile and row have no outside mark for that change.
35. Overview gives one notice for the feeds that wait for a choice: "{KINDS} changed outside Studio and here. Select the values to keep." `kindsText` gives the counts, for example "1 release and 1 page". See [ADR 0274](0274-a-text-names-a-music-feed-a-release.md) item 1.

    **Show the List** opens "Changed Feeds", with one row for each feed that waits for a choice. The row opens the feed page and the merge in Review. Review shows the merge choices before the diff. **Write** stays disabled until the merge applies.
36. Overview has no **What Changed** button, "What changed outside Studio" sheet or read-only sheet for a completed change. The collection keeps no copy of the last feed file for the outside check. It keeps no history of changes from outside. Migration 64 in `MIGRATIONS` removes `outside_copies` and `outside_changes` from a schema 63 collection. The API has no route `/outside/start`, `/outside/changes` or `/outside/changes/{id}`.
37. The start step writes nothing to a file host. After the merge, the diff shows the remaining user edits against the new base. The write still follows [ADR 0007](0007-draft-diff-write-and-announce.md) items 1 to 3. After the start, checks leave the draft unchanged because an editor can be open.

### Resolve A Conflict In Review

38. A write that finds a hosted file conflict stops under [ADR 0007](0007-draft-diff-write-and-announce.md) item 3. Review opens the merge at once with the conflict times. If a linked page has the conflict, Review names that page and its row opens the same merge.
39. The conflict notice says "The hosted file changed after your draft started. Studio did not write." It gives "Draft started {time}" and "File changed {time}". It says "The change can come from a different collection, a different Studio version, a different tool or a different person." The notice has **Apply My Edits to the New File**.
40. The core supplies the two times. The UI does not calculate them. The collection keeps the time when the draft got its base file. An edit does not change it. If an older draft has no time, "Draft started" does not show.

    The file time comes from the hosted `lastBuildDate`, then from `Last-Modified`. If there is no file time, "File changed" does not show.
41. The core compares the draft base, the draft and the hosted file. Each edit stays and each outside change comes in, subject to the conflict choices. Equal changes on both sides give no conflict. The UI does not calculate the merge.
42. A field is one channel value or one track value. The core matches tracks by GUID. It treats each other list as one value. A draft edit to one credit and a hosted change to a different credit give one conflict. The user selects one "Credits" list. A track conflicts as a unit if one side removes it and the other changes it.

    If a track has no GUID or two tracks share a GUID, the track list is one value. A draft change to track sequence stays. Tracks that the hosted file adds go after that sequence.
43. Review shows the edits that stay, the incoming changes and the conflicts before a manual merge. Each conflict shows the two values. The select menu starts at "Select one" and offers "Your edit" and "Hosted file". **Apply to the Draft** waits for each selection. The core refuses the merge if a conflict has no selection. The draft does not change.
44. The plan identifies its hosted version. If the file changes again, the core refuses the merge and Review shows the conflict again.
45. The merge changes only the draft. The hosted file becomes its base and supplies its build date. Entries from the hosted file retain the bytes of the parts that the merge does not edit. A feed move and a host operation in the draft stay. Review shows a new diff before a write.

    See [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) items 3 to 11 for the date and [ADR 0265](0265-a-changed-feed-names-studio-as-its-generator.md) item 13 for the generator. The GUID guard follows [ADR 0368](0368-feed-types-and-feed-identity.md) items 9 to 15. **Discard the Draft** removes all edits. See [ADR 0375](0375-undo-and-changed-fields.md) items 7 and 8.

### Show And Update State Marks

46. The left panel and Overview give at most one state mark between the name and count. A current feed has no mark. The marks have different shapes, tooltips and accessible names. A row's accessible name includes its state. Use this order of precedence.
   - **Outside** uses a Warning cloud with "!" for `changed` or `moved`. The tooltip says "Public feed is newer", "Public feed is older", "Public feed differs" or "Moved to a new address". A tile uses the Warning triangle.
   - **Changes not written** uses a pencil in the `changed` color of musicindex ADR 0105, for draft state `new` or `changed`.
   - **Not checked** uses a dashed circle in `--muted`. Studio has not read the public file correctly since the session started. This includes a pending or failed read, a feed with no public address, or a check that is off. A completed delete gives no **Not checked** mark. The row action and "Checking" spinner follow [ADR 0261](0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) items 17 to 19.
47. Use the row scope from [ADR 0345](0345-catalog-and-overview.md) item 49 for open rows, closed rows and group rows. An open release shows its own feed mark above the track list. The row can start a check even if the release page stays open. A Catalog pencil opens a "Changes not written" menu. Each entry names and opens a page or release with changes not written.
48. If a set includes a moved feed, the tooltip says "Moved to a new address". For a set without a moved feed, one direction gives the tooltip for that direction. More than one direction gives "Public feed differs".

    Use "Public feed" for each feed kind in these labels. Use the Catalog kind in the notice title only. A feed with an unedited draft says "No edits in Studio".
49. The shell keeps one result store for the left panel and Overview. After each write it checks the written feed again, including each feed in a change set. Each core draft answer gives the same `draft_state` as the feed list. The UI updates the feed row from that value, so a save can change the pencil without a list read.
50. When the window gets focus again, Studio reloads the feed list so that it can show changes from another window. At most one reload starts in 30 seconds.

## Rejected Options

- Delay outside checks until Review opens. This delays a conflict until the user is ready to write.
- Give a warning without a merge each time Review opens. This adds a step before each write.
- Repeat the start step during a session. An open editor can hold the draft.
- Merge at write time without a new diff. The user must see the new diff.
- Discard all edits after a warning that lists them. One outside change can remove unrelated edits.
- Merge XML lines. A text merge can make invalid feed XML and cannot identify a field.
- Merge each entry in a list without entry identity. Position alone does not identify an entry.
- Attribute each different file to an outside write. An older local copy can also explain the difference.
- Use the host modification time to compare public files. A folder copy can change that time without a feed edit.
- Give only a generic difference on the row. The row can state which file is newer when both dates are known.
- Attribute a write conflict to another tool or person. Studio cannot identify the source from the conflict.
- Omit the times from the write conflict. The times help the user identify the change.
- Follow during a repeat read. A move needs a user action to change the file host.
- Remove the feed and add it again to follow a move. That loses the draft and versions.
- Disable **Follow the Move** until the new host is connected. A read-only follow can use the new address at once.
- Show a move in red. A move does not indicate a fault.
- Remove **Keep This File Host**. Removal needs a change to the API route and its tests.
- Show a notice or history for successful takes on Overview or on a feed page. There is no choice for the user.

## Open Points

- Decide "Check Everything", the media file check and the results report in a subsequent record. Make a mockup of the report first.
- On the server, follow a feed that the desktop app moved to a host that the server has not connected. Check the new address and read-only notice. Connect the file host and select **Use This File Host**. Check that the feed is editable and that **Media files** shows the expected host. Use **Move It Back…** between two real file hosts. Check the waiting move the next day.
- Change a real hosted file during an edited draft. Apply the edits in Review and write.
- On the server, change a release outside Studio with no edits in Studio. Open Studio. Check that Overview shows the new title without a notice or outside mark.
- In the desktop app, use a folder file host with an older copy of a live feed. Check that the row says "Public feed is newer".

## How This Decision Is Checked

- `crates/core/src/outside.rs` checks dates, stored results, writer versions, draft cases, pointer detection and follow outcomes. `crates/core/src/collection.rs` checks the date columns and the removal of the two tables.
- `crates/core/src/merge.rs` checks field conflicts, equal changes, and track matching, addition and removal. `crates/core/tests/pipeline.rs` checks the start outcomes, stale plans, refusal without choices, and a write after a merge. `crates/core/src/pipeline.rs` checks the order of the two file time sources.
- `crates/api/src/tests.rs` checks the start route, `vault_locked`, move refusal codes, changes and moves, writer fields, dates and index address differences.
- `crates/api/ui-tests/outsidecheck.test.mjs` checks notice text and actions, start and recheck rules, state marks, and the shared limit of 4 checks. `crates/api/ui-tests/review.test.mjs` checks merge rows and choice readiness. `crates/api/ui-tests/conflict.test.mjs` checks conflict text and missing times.
- At 1280 px and 390 px, check the Review plan and select menus. Use touch at 390 px. Check the conflict times, the startup conflict notice on Overview, and the disabled **Write** in Light and Dark.
- At 1280 px in Light and at 390 px in Dark, examine the move warning and the page after a follow. Examine the read-only notice at the same sizes. Check the fit, the tile triangle and the left-panel cloud for a change and a move.
- Check the position, tooltips and absence of marks on current rows. Check the date and writer lines, the notices for both draft cases and the newer Studio warning. Use 1280 px in Light and Dark, and 390 px.
- Check the outline mark and the Catalog pencil menu in Light and Dark at 1280 px and 390 px. At 1280 px, check that the outline head shows "Checking" after a click on "Not checked".
- The operator runs the human checks in Open Points. The server follow and the silent start check are in [Operator Human Checks](../runbooks/operator-human-checks.md#server).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0129 | 1: 39, 41. 2: 32, 43. 3: 45. 4: 42. 5: 43. 6: 44. 7: 45. 8: 45. Consequences: 42. Invariants: 41, 45. |
| ADR 0186 | 1: 39. 2: 40. 3: 40. 4: 39. |
| ADR 0211 | 1: 12. 2: 6, 12. 3: 12. 4: 9, 13. 5: 13. 6: 13. 7: 14, 20. 8: 14. 9: 15. 10: 15. 11: 16, 19. 12: 17. 13: 17. 14: 18. 15: 18. 16: 19. 17: 20. 18: 14, 20. 19: 20. 20: 13, 21, 46. 21: 46. 22: 21, 22, 23, 24, 26. 23: 10, 11. Consequences: 6, 13, 14, 18, 20. |
| ADR 0288 | 1: 31. 2: 32. 3: 32, 45. 4: 32, 35. 5: 31. 6: 32, 33. 7: 37. 8: 33. 9: 34, 35. 10: 35. 11: 23. 12: 35. 13: 21, 22, 23, 37. 14: 38, 39, 40. Invariants: 32, 33, 37. |
| ADR 0315 | 1: 34. 2: 35. 3: 35. 4: 36. 5: 36. 6: 33, 36. 7: 31, 32. Context: 34. |
| ADR 0343 | 1: 1. 2: 2, 21, 46. 3: 4, 5. 4: 12, 13. 5: 13, 14. 6: 10, 11. 7: 1, 6. 8: 8. 9: 9, 22, 23, 31, 37. 10: 9. 11: 7. 12: 6. 13: 3, 5. 14: 46. 15: 22. 16: 23. 17: 24. 18: 25. 19: 21. 20: 27. 21: 28. 22: 28. 23: 29, 30. 24: 46, 48. 25: 48. 26: 48. 27: 47. 28: 46. 29: 49. 30: 8. 31: 49. 32: 50. 33: 35. 34: 22, 23, 26, 30. 35: Open Points. Consequences: 1, 2, 4, 10, 29. Invariants: 9, 23. Non-goals: 28, 29. |
