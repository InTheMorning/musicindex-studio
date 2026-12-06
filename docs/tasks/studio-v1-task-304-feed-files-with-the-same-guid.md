# Studio v1 Task 304: Feed Files With The Same GUID

Decision: [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 5 to 12. UI finding 133 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: open. Start after task 302, because the two tasks change `FolderFeeds` and `connector_feeds`.

## Work

### The Found List (ADR 0322 items 5 to 7)

1. `crates/api/src/routes.rs`, `connector_feeds` (line 3212): after `in_collection`, the API puts the candidates that are not in the collection into groups. Two or more such candidates with the same `podcast:guid` are one group. The comparison uses the GUID in lowercase with no spaces at the two ends. A candidate with no GUID is in no group. Each candidate JSON gets `same_guid_group`: a number that is the same for each candidate of one group, or `null`. Number the groups from 0 in the sequence of their first path.
2. `crates/api/ui/addfeeds.js`: add the pure model functions for the selection:
   - `startSelection(feeds)`: the paths to select at the start. That is each path with no group, and for each group the candidate with the first path in the sorted sequence.
   - `toggleSelection(feeds, chosen, path)`: the new list of paths. When the user selects a path of a group, the other paths of its group go out of the list. When the user clears a path, only that path goes out.
3. `crates/api/ui/app.js`, `FolderFeeds` (line 3047): use `startSelection` and `toggleSelection`. A row of a group has the mark "Same GUID" and the line "An app uses only one of these files." The mark has the style of the other small marks of a row. Find the class of a mark in `styles.css`. Do not add a color.
4. Item 7 needs no change: `FolderFeeds` already removes each candidate with `in_collection`.

### The Collection Groups (ADR 0322 item 8)

5. `crates/core/src/collection.rs`: add a function that gives the groups of collection feeds with the same `podcast_guid`, with the comparison of item 1. A GUID that starts with `pending-` is not a real GUID, so it is in no group (see the migration near line 734). The result is a list of groups. Each group is a list of feed IDs with two or more IDs.
6. `crates/api/src/routes.rs`, `list_feeds` (line 1479): each feed JSON gets `same_guid_group`, a number or `null`, from the function of item 5.

### The Overview Notice And The Sheet (ADR 0322 items 9 to 12)

7. `crates/api/ui/shell.js`, `overviewModel` (line 1249, notices near line 1368): add the notice with the ID `same-guid` after the notice `not-written`. The text is "{n} feed files have the same GUID as another feed file." A count of 1 cannot occur, because a group has two or more feeds. The count is the number of feeds with a `same_guid_group` that is not `null`. The notice shows only when the count is more than 0. The notice opens the sheet "Files with the same GUID". Read how the other notices give their `view`, and add a view or an action that opens the sheet.
8. Add a model function `sameGuidGroups(list)` in `shell.js`. It gives the groups, each with its feeds: title, address and the name of the file host. Groups go in the sequence of the first title A to Z.
9. Add the sheet component "Files with the same GUID" in `crates/api/ui/app.js`. Put it near `OverviewPage` (line 4449). Use the sheet component that the other sheets of Overview use. At the top: "An app uses only one file of a GUID. Keep the file that apps use, and remove the other files from Studio. Studio does not delete a file from your host." Then one block for each group, and one row for each feed with its title, its address in the class `mono` and its file host. Each row has the button **Remove from Collection**.
10. **Remove from Collection** calls `removeFeedFromCollection` (`crates/api/ui/editor.js` line 2016) with no change to that function. It keeps its confirmation (`CONFIRMS.removeFeed`) and its undo record (ADR 0227 items 14 and 17, ADR 0320 item 1). After the removal, the sheet reads the list again. A group with one feed goes from the sheet. When no group stays, the sheet closes.

### Tests And Records

11. Each failure message names ADR 0322 and its item, and gives the fix.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host feeds route | extend | crates/api/src/routes.rs | `connector_feeds` gives `same_guid_group`. |
| Found feeds list | extend | crates/api/ui/app.js | `FolderFeeds` uses the selection model and shows the mark. |
| Selection model | new | crates/api/ui/addfeeds.js | Searched `addfeeds.js`, `app.js` `FolderFeeds` and `shell.js`. The selection is now inline in `FolderFeeds` with no group rule, so a pure model goes next to `folderMatchReport`. |
| Collection feed rows | extend | crates/core/src/collection.rs | The groups come from `podcast_guid` of the feed rows. |
| Feed list route | extend | crates/api/src/routes.rs | `list_feeds` gives `same_guid_group`. |
| Overview model | extend | crates/api/ui/shell.js | `overviewModel` gets the notice. `sameGuidGroups` goes next to it. |
| Remove from Collection | reuse | crates/api/ui/editor.js | `removeFeedFromCollection` keeps its confirmation and undo. |
| Sheet | reuse | crates/api/ui/app.js | The sheet component of the other Overview sheets. |

## Acceptance Criteria

Mechanical:

1. API test: `GET /connectors/{id}/feeds` on a local folder with two files of one GUID, one in other capital letters, gives the same `same_guid_group` for the two. A file with a different GUID and a file with no GUID give `null`.
2. Node tests in `addfeeds.test.mjs`: `startSelection` selects the first sorted path of a group and each path with no group. `toggleSelection` of a second path of a group clears the first path of the group and keeps the paths of other groups.
3. Core test: two collection feeds with one GUID are one group, a GUID with other capital letters is the same, and two feeds with `pending-` GUIDs are in no group.
4. API test: `GET /feeds` gives `same_guid_group` for the two feeds of a group and `null` for other feeds.
5. Node tests in `shell.test.mjs`: the notice text and count, no notice for a count of 0, and the sequence of the notices. `sameGuidGroups` gives the groups and their rows.
6. A source test: the sheet calls `removeFeedFromCollection`.
7. `cargo test -p studio-core -p studio-api`, the Node tests and `tools/gate.sh` pass.

Visual, by the main session with a screenshot walk:

1. After **Connect** of a folder with two files of one GUID: the two rows have the mark and the line, and only one is selected. At 1280 px and at 390 px.
2. Overview with a group in the collection: the notice row, and the sheet "Files with the same GUID" at 1280 px and at 390 px, in Light and in Dark. After **Remove from Collection** and its confirmation, the group goes from the sheet, and the bar shows **Undo**.

## Report

Report the changed files, the new test names and the test counts. Do not commit. The main session reads the diff, runs the checks and commits.
