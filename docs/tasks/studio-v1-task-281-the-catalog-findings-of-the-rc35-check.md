# Studio v1 Task 281: The Catalog Findings Of The rc.35 Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 65, 75, 76, 91, 97, 98 and 99.
Decision: [ADR 0296](../adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md). Each item number below is an item of ADR 0296, unless the text names a different record. [ADR 0295](../archive/adr/0295-catalog-and-overview.md) is the consolidated Catalog and Overview decision that ADR 0296 changes.

Status: done. Each packet is done. The visual checks of the track rows ran on 2026-12-04 in Light and in Dark, at 1280 px and at 390 px.

- Main session choice (2026-12-04): a track with no `podcast:episode` shows the place of its row as its number, as the Catalog panel does.

- Main session choice (2026-12-04): ADR 0296 item 2 changes the values of the menu of ADR 0295 item 73, not its conditions. A row of a page that Studio cannot write, or of a group with one row, has no drag handle and no move. Its menu still has **Remove from This Page**, and **Change Roles…** when item 3 permits it.

- Main session choice (2026-12-03): finding 99 is a code defect with no new record. ADR 0295 item 99 (ADR 0290 item 8) gives **Undo** and **Redo** for a Catalog step. The comment "A Catalog step has no `redo` (ADR 0254 item 37)" has no owner: ADR 0254 item 37 gives only **Undo**. Packet 281g adds **Redo**. The core keeps the state after the step at the undo, because the undo deletes the step and can discard the change set.
- Packet 281a: the first version of the API test examined only `credited`. The main session added `feeds`, the count that the row of a person shows.

- Main session choice (2026-12-03): finding 98 is a defect correction with no record. `people::uses` matches the same names as the check of the feeds (packet 281a).

The packets change shared files. Run them in this sequence: 281a, 281b, 281c, 281d, 281e, 281f and 281g. Start each packet only after the packet before it is committed. Packets 281a and 281b both change `crates/api/src/tests.rs`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Uses of a person | extend | crates/core/src/people.rs | `uses` matches credit names and keys. Use the names of `person_normal_names`, as `person_credits` does. |
| Feeds above and below | extend | crates/core/src/publisher.rs | The functions near line 1156 and line 1195 give `parent_ids` and `child_ids`. Add the release lists of item 20 next to them. |
| Feed list JSON | extend | crates/api/src/routes.rs | The feed list sends `parent_ids` and `child_ids` near line 1628. Add the lists of item 20. |
| Catalog counts | extend | crates/api/ui/shell.js | `levelCounts` and `groupDestinations` give `countText` and `countLabel`. Replace the numbers with the words of items 10 to 16. |
| Release kind | reuse | crates/api/ui/shell.js | `feedKind` gives the stated kind of a release. |
| Release count words | new | crates/api/ui/shell.js | Searched `crates/api/ui`, `~/build/musicindex-lib` and `../musicindex`. Only `releaseCountText` in `../musicindex/search.html` gives R-WORD-9, and Studio cannot import it (ADR 0016). Write one Studio model function with the same rule and `feedKind`. |
| Catalog row | extend | crates/api/ui/app.js | `DestinationRow` renders a tree row. Add the count line. |
| Catalog row style | extend | crates/api/ui/styles.css | The row style near line 741. |
| Tree top rows | extend | crates/api/ui/shell.js | `groupDestinations` selects the top rows with no `parent_ids` near line 913. Add the artist row of item 17. |
| Release rows of a page | extend | crates/api/ui/shell.js | `releaseRows`, `releaseMoves`, `moveTarget` and `moveRelease` give the group Releases. Add the menu values, the outside entries and the add rows. |
| Release group | extend | crates/api/ui/editor.js | `PageGroup` renders the group, the drag and the menu. |
| Publisher page | extend | crates/api/ui/editor.js | `PublisherPage` has the section `releases` ("Linked releases") with remove, roles, add and the space notice. Move each part into the group. |
| Link roles sheet | reuse | crates/api/ui/editor.js | The sheet that `setLinkRolesRow` opens. |
| Page sections | extend | crates/api/ui/pages.js | The section list of a publisher page. Remove `releases`. |
| Bar status | extend | crates/api/ui/shell.js | `toolbarStatus` gives the text of the bar. |
| Overview page | extend | crates/api/ui/app.js | `OverviewPage` shows the status and **Review** only with an open change set. |
| Overview notices | extend | crates/api/ui/shell.js | The notice `not-written` near line 1292 opens one feed. |
| List page | extend | crates/api/ui/app.js | `GroupPage` renders a list page of the Catalog. |
| List model | extend | crates/api/ui/shell.js | `releasesList` near line 1324 gives the rows of a list page. Add the group `not-written`. |
| Album tracks | extend | crates/api/ui/editor.js | `AlbumPage` near line 3803 uses `PositionSelect` for each track. |
| Order moves | reuse | crates/api/ui/order.js | `moveTo` changes the sequence of a list. |
| Drag rows | extend | crates/api/ui/editor.js | `PageGroup` has the drag code. Move the drag state into one component or hook that `PageGroup` and the track list both use. Do not copy it. |
| Track art | reuse | crates/api/ui/editor.js | The art of an item near line 4343 and `ImageThumb`. |
| Release cover | reuse | crates/api/ui/shell.js | `feedCover` near line 984. |

## Packet 281a: The Count Of The Feeds Of A Person (Finding 98)

Files: `crates/core/src/people.rs` (only `uses` and its tests), `crates/api/src/tests.rs` (only the tests of the feed count of a person).

1. `uses` matches a credit when its name is one of `person_normal_names(person)`, or when its key is a key of the person. The match by name uses the same `normal_name` as `person_credits`.
2. Tests: a core test with a person that has no credit name and no key, and two feeds with a credit with the name of the person. `uses` gives the two feeds in `credited`. An API test: `GET /people` gives `feeds: 2` for that person. Each failure message names finding 98 of the UI findings and says "use person_normal_names in people::uses".

## Packet 281b: The Releases Of An Artist In Each Place (Item 20, Core And API)

Files: `crates/core/src/publisher.rs` (only the functions of the feeds above and below, and a new function for item 20), `crates/core/tests/publisher.rs`, `crates/api/src/routes.rs` (only the feed list JSON), `crates/api/src/tests.rs`.

1. The core gives, for each artist page (first level role `artist`), `top_release_ids`: the IDs of its releases that link to no feed directly above the artist page. The sequence is the sequence of `release_ids`.
2. The core gives, for each feed directly above an artist page, `release_ids_by_parent`: a map from the ID of the feed above to the IDs of the releases that the two feeds share, in the sequence of `release_ids`.
3. Each other feed gives an empty list and an empty map.
4. The feed list JSON gives the two fields.
5. Tests: a core test with an artist that has one release on a label and two releases with no feed above, and an artist with each release on the label. An API test of the two fields in the feed list. Each failure message names ADR 0296 item 20 and the fix.

## Packet 281c: The Catalog Rows (Items 10 To 19 And 21)

Start after packet 281b is committed.

Files: `crates/api/ui/shell.js` (only `levelCounts`, `groupDestinations`, the counts of "No artist yet", "No curator yet" and "Other feeds", and a new release count function), `crates/api/ui/app.js` (only `DestinationRow`), `crates/api/ui/styles.css` (only the rules of the tree row), `crates/api/ui-tests/shell.test.mjs`.

1. A new model function gives the release count of R-WORD-9 from a list of feeds: the kind of `feedKind`, the kinds in the sequence albums, EPs, singles, playlists, two kinds at most, then "· {n} more" (item 11).
2. `levelCounts` and `groupDestinations` give `countText` as words: the pages by type in the rank of ADR 0295 item 17, then the releases (items 12 and 13). A count of zero does not show. A row with nothing gives "no pages", "no playlists" or "no releases" (item 14). `countLabel` is the title, then the count line (item 16).
3. `DestinationRow` shows `countText` as a second line below the title (item 10). The rows "No artist yet", "No curator yet" and "Other feeds" keep the count on the line of the title, in words (item 15).
4. An artist page with an entry in `top_release_ids` and a feed above it is also a top row in the heading "Artists" (item 17). Its count uses `top_release_ids`. The row below a feed uses the entry of `release_ids_by_parent` for that feed (item 18). The two rows open the same page and show the selection (item 19). The key of each row stays different, so that the open state of each row stays its own.
5. A label or a curator keeps the rule of ADR 0295 item 44 (item 21).
6. Tests: the count words with each kind, "· n more", the page words, the two counts, the three empty texts and no zero. The tree with the artist of item 17 in two places with the two counts, and an artist with each release on the label in one place. Each failure message names ADR 0296 with its item and the fix.

## Packet 281d: One Release List On A Page (Items 1 To 9)

Start after packet 281c is committed.

Files: `crates/api/ui/shell.js` (only `releaseRows`, `releaseMoves`, `moveTarget`, `moveRelease` and the constant of the moves), `crates/api/ui/editor.js` (only `PageGroup` and `PublisherPage`), `crates/api/ui/pages.js` (only the sections of a publisher page), `crates/api/ui-tests/shell.test.mjs`, `crates/api/ui-tests/pages.test.mjs` if it exists, else the test file that examines `pages.js`.

1. `pages.js` gives no section `releases` for a publisher page (item 1). Remove the render of "Linked releases" from `PublisherPage`. Keep each function that a part of item 2 to 8 uses.
2. The menu of a channel row gives **Move to the Top**, **Move Up**, **Move Down**, **Move to the Bottom**, a divider, **Change Roles…** and **Remove from This Page** (item 2). Add the move `bottom` to `moveTarget`. **Change Roles…** shows only for a release in the collection on a page that Studio can write (item 3). **Remove from This Page** calls the remove of the section (item 4).
3. A release that only names the page gets the menu value **Add to the List** (item 5). It calls the add of the section with that release.
4. `releaseRows` gives a row for each release entry of the channel that is not in the collection, in its place (item 6). The row has a blank cover, the title of the entry or its address, the line "Not in your collection", the moves and **Remove from This Page**. It opens no page. A move changes the sequence of each release entry, also such an entry (item 6a).
5. The group ends with the add rows (item 7). **＋ Link a Release** shows the menu "Release" and the button **Add the Release** in place, with the same candidates. With no candidate, the row does not show.
6. The space notice and its button go to the top of the group. The error of a link action goes below the group (item 8).
7. Tests: the menu values of a first, a middle and a last row, the row of item 5, the row of item 6 with its moves and no **Change Roles…**, a move with an outside entry, the add rows, and no section `releases`. Each failure message names ADR 0296 with its item and the fix.

## Packet 281e: The Bar Of Overview And The List "Not Written" (Items 22 To 26)

Start after packet 281d is committed.

Files: `crates/api/ui/shell.js` (only `toolbarStatus`, the notices of Overview and `releasesList`), `crates/api/ui/app.js` (only `OverviewPage`, `GroupPage` and the route of the list page), `crates/api/ui-tests/shell.test.mjs`.

1. One model function gives the drafts that are not written: the pages in the sequence of the tree, then the releases in the sequence of ADR 0295 item 35 (item 24). The notice and the bar use it, so that the counts agree (item 22).
2. With no open change set and N greater than 0, the bar of Overview shows "{N} not written" and **Review** (item 22). With an open change set, the bar keeps ADR 0295 item 96 (item 25).
3. **Review** of the bar and the notice open the list page "Not written ({N})" (item 23). The page uses `GroupPage` with a new group `not-written`. A page row gives the type after the title, and a release row is the release row of ADR 0295 item 76 (item 24). The bar of ADR 0290 item 8 applies to the list page (item 26).
4. Tests: the bar with no draft, with drafts and with an open change set, the count of the notice, the destination of the notice and of **Review**, and the sequence of the list. Each failure message names ADR 0296 with its item and the fix.

## Packet 281f: The Track Rows (Items 27 To 31)

Start after packet 281d is committed. Packets 281e and 281f change different files, but run them one at a time.

Files: `crates/api/ui/editor.js` (only `AlbumPage`, `PageGroup` and a new shared drag component or hook), `crates/api/ui/order.js` if the moves need a new function, `crates/api/ui/styles.css` (only the rules of the track row), `crates/api/ui-tests/order.test.mjs` or the test of the new model function.

1. Move the drag state of `PageGroup` into one component or hook. `PageGroup` and the track list both use it (item 28). Do not copy the drag code.
2. A track row has the handle, the track number as text, a small art, the title, the duration, the button that opens the track and the menu **⋯** (item 27). It has no `PositionSelect`.
3. The menu gives the four moves of item 29. A move uses `moveTo` through the draft save (item 31).
4. The art is the art of the track. A track with no art shows the release cover with the opacity of a disabled control (item 30).
5. Tests: the moves of a first, a middle and a last row, and the art of a track with and without its own art. Each failure message names ADR 0296 with its item and the fix.

## Packet 281g: Redo Of A Catalog Step (Finding 99, ADR 0295 Item 99)

Start after packet 281f is committed.

Files: `crates/core/src/change_set.rs` (only `undo_catalog_step`, a new `redo_catalog_step` and the functions that make or discard a Catalog step), `crates/core/src/collection.rs` (only a new migration and the functions of the new tables), `crates/core/tests/change_set.rs`, `crates/api/src/routes.rs` (only `undo_catalog` and a new `redo_catalog`), `crates/api/src/lib.rs` (only the new route), `crates/api/src/tests.rs`, `crates/api/ui/undohistory.js` (only `OperationStep`, `catalogUndoButtons` and their comments), `crates/api/ui/app.js` (only `undoCatalog`, a new `redoCatalog`, `catalogChanged`, the `useUndoKeys` call of the Catalog, and the `UndoButtons` of `ChangeSetPage`, `GroupPage` and `OverviewPage`), `crates/api/ui-tests/undohistory.test.mjs`.

1. Before `undo_catalog_step` puts back a step, the core keeps the state after that step: the draft of each feed of the step (or no draft), and the kept links of the step as they are. It keeps them in new tables, in a new migration. A step that the undo removes stays available for **Redo** until one of the events of step 4.
2. `redo_catalog_step` puts back the kept state of the last undone step and makes the Catalog step again, with its "before" state, so that **Undo** can remove it again. When the undo discarded the change set, the redo makes the Catalog change set again. The redo refuses a feed that is written after the undo, as the undo does (ADR 0227 item 8).
3. `POST /catalog/redo` calls it, and the answer has the form of the answer of `POST /catalog/undo`.
4. A new Catalog change, a write of the Catalog change set, and a Discard of it delete the kept redo state (ADR 0227: a new edit clears Redo).
5. The UI: `catalogUndoButtons` gives `canRedo` from the history. The operation step of `catalogChanged` gets a `redo` that calls the route. Overview, a list page and the Review of the Catalog show **Redo**. The redo key of `useUndoKeys` calls `redoCatalog`. Remove the comment that names ADR 0254 item 37 for "no redo".
6. Tests: a core test of undo then redo of one step and of the first step (the change set comes back), a test that a new Catalog change clears the redo, and a test that a write refuses the redo. An API test of `POST /catalog/redo`. A Node test of `catalogUndoButtons` with **Redo**. Each failure message names ADR 0295 item 99 and finding 99, and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the release lists of item 20 and the track numbers. The UI makes the words, the rows and the moves only.
- A button label and a menu value use title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- In a menu, the destructive value is last, after a divider (musicindex ADR 0064).
- Each drag has the same moves in a menu, for the keyboard (ADR 0010).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true. A comment that cites an archived ADR 0282 item names ADR 0295 with the same item.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0296 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packets 281a and 281b: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packets 281c to 281f: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- Packet 281g: the commands of packets 281a and 281c pass with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark, and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 281c: the Catalog with the count lines, an artist below a label and below "Artists", and "No artist yet".
- Packet 281d: an artist page with the group Releases, a release that does not list the page, a release that is not in the collection, and the menu **⋯** open.
- Packet 281e: Overview with the bar "{N} not written", and the list page "Not written".
- Packet 281g: the bar of Overview with **Undo** and **Redo** after an undo of a Catalog step, in Light and in Dark.
- Packet 281f: the tracks of an album with the handles, the art, a track with no art, and a drag with the insertion line at 1280 px. The menu **⋯** at 390 px.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-281-the-catalog-findings-of-the-rc35-check.md` (this file), the packet named in the note of the run
- `docs/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md`
- `docs/adr/0295-catalog-and-overview.md`, only the items that the packet names
- `AGENTS.md`, section "Working Rules"
- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for code comments

Goal:
- The steps of the packet named in the note of the run.

Constraints:
- The section "Constraints" of this file.

Do not touch:
- Any file that the packet does not name. `docs/`, `tools/fit-check.mjs`, `crates/api/ui/assets/tokens.json`.

Acceptance criteria:
- The section "Mechanical Acceptance Criteria" for the packet.

Test commands:
- `cargo test -p studio-core`, `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings`, `tools/node --test crates/api/ui-tests/*.test.mjs`, `tools/gate.sh`

At the end, report:
1. files changed
2. tests run
3. behavior changed
4. deviations from task
5. unresolved concerns
