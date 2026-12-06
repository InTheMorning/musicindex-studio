# Studio v1 Task 275: Durations, Undo In The Bar, Paid Addresses And "What Changes"

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 49, 54, 56 and 59.
Decisions: [ADR 0290](../adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md). It changes [ADR 0273](../archive/adr/0273-feed-check-and-issues.md) (the row `no_duration`), [ADR 0282](../archive/adr/0282-catalog-and-overview.md) items 95 and 97, and [ADR 0207](../adr/0207-recipients-change-sets-and-wallets.md) item 40.

Status: done. Packet 275a is in c2236f0, packet 275b is in 44ff818, packet 275c is in 9844e71, and packet 275d is in the next commit.

Corrections of the main session: in 275a, "Can use" applies only in a wallet that also has a paid address. In 275b, the result text also shows after the last finding goes, a read with no result does not change the draft, and `durationReadText` gives the text. In 275c, three template lines in `app.js` had no closing backtick, and the UI did not load. The Node tests do not load `app.js`, so only the walk found it. The release fields record a draft step that calls `/catalog/undo`, because the notice was their only Undo. `pageChangeNotice` and `gatherChangeNotice` had no caller, and they are deleted with their tests. In 275d, the type word of a release is "Release" (ADR 0274), not the kind of the release, and an API assertion used `assert!` for the clippy lint.

Read ADR 0290 first. Each item number below is an item of ADR 0290.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Lines of a wallet | extend | crates/api/ui/recipients.js | `membersOf`, `rowLines` and `addressLines` give the sequence and the text of each line. Change the sequence there. |
| Text of one address | extend | crates/api/ui/people.js | `memberLine` and `memberText` give the words of one line. |
| Wallet page head | reuse | crates/api/ui/peoplepages.js | It renders `addressLines`. Change it only if a new line field needs it. |
| Feed check rows | extend | crates/api/ui/feedcheck.js | `checkRows` gives the rows of the sheet. Add the duration row model there. |
| Feed check sheet | extend | crates/api/ui/editor.js | `FeedCheckSheet` renders the rows. It gets `model` and no update function. |
| Duration from a file | reuse | crates/api/ui/editor.js | The player reads `element.duration` after `loadedmetadata` and gives whole seconds. Use the same browser read. |
| Plain address | reuse | crates/api/ui/media.js | `plainAddress` removes the OP3 prefix (ADR 0076 item 3). |
| Undo buttons | reuse | crates/api/ui/editor.js | `UndoButtons` and `DeleteUndoBar` give the buttons of ADR 0228. |
| Catalog history | reuse | crates/api/ui/app.js | `catalogHistory`, `undoCatalog` and `useUndoKeys` hold the Catalog step. |
| Catalog notice | extend | crates/api/ui/undonotice.js | `CatalogUndoNotice` and its two callers in `app.js` and `editor.js`. Remove the notice and the code that no entry point reaches after that. |
| Catalog Review rows | extend | crates/api/src/routes.rs | `catalog_review_json` makes `catalog_changes`. |
| Place of a feed | extend | crates/core/src/publisher/page_change.rs | `catalog_place`, `catalogs_with_kept` and `link_roles` find the pages of a release. Add the artist page search adjacent to them. |
| Catalog Review model | extend | crates/api/ui/movepages.js | `catalogReview` gives the rows of "What changes". |
| Catalog Review page | extend | crates/api/ui/app.js | The change set page renders `catalogReview` near line 3608. |
| Type words | reuse | crates/api/ui/shell.js | `feedKind` gives the type of a feed for the screen. |

## Packet 275a: Paid Addresses First (Items 11 To 14)

Files: `crates/api/ui/recipients.js`, `crates/api/ui/people.js`, `crates/api/ui/peoplepages.js` (only when needed), `crates/api/ui-tests/recipients.test.mjs`.

1. `membersOf`: sort the members of a wallet in two groups. First each member with `feeds > 0`, then each member with no feed. In each group, the Lightning addresses come first, as now. A wallet with no `addresses` keeps its one entry.
2. A Lightning address with no feed gives the line "Can use {address}" (item 12). Keep the other words of `memberLine`.
3. When a wallet has a member with no feed, each line of a member with `feeds > 0` ends with " · {n} feeds pay this" or " · 1 feed pays this" (item 13). A wallet where each member has feeds gets no count text.
4. Apply the same sequence to `rowLines` (the rows of the lists) and to `addressLines` (the head of the wallet page).
5. Tests in `recipients.test.mjs`, from "How This Decision Is Checked" of ADR 0290 (items 11 to 13). Each failure message names ADR 0290 with its item and the fix.

## Packet 275b: Read The Durations (Items 1 To 6)

Files: `crates/api/ui/feedcheck.js`, `crates/api/ui/editor.js` (only `FeedCheckSheet`, its caller, and a new hook or helper near it), `crates/api/ui-tests/feedcheck.test.mjs`.

1. `feedcheck.js`: add a model function `durationRow(answer, result)`. It gives null when the answer has no finding of the kind `no_duration`. Else it gives the title "{n} tracks have no duration" or "1 track has no duration", the button **Read the Durations**, and the list of the `entry` values of these findings. `result` is null, or `{ read, failed }` after a read. With a result, the row gives the text "Studio read {read} durations." and, when `failed > 0`, "{failed} files did not load." Use the singular for 1.
2. Add a model function `withDurations(model, seconds)` with no Preact. `seconds` maps an item `guid` to whole seconds. It gives a new model where each of these items has `duration_seconds` set, and changes nothing else. The editor sets `duration_seconds` in the same way after a new audio file.
3. `editor.js`: the caller of `FeedCheckSheet` passes the update function of the draft. `FeedCheckSheet` shows the row of `durationRow` above the finding rows.
4. **Read the Durations**: for each entry, find the item in `model.items` by its `guid`. Take the address of its enclosure through `plainAddress`. Load its metadata in the browser with an `Audio` element and `preload = 'metadata'`. Wait for `loadedmetadata` or `error`, with a time limit of 20 seconds for each file.
   - A finite duration gives `Math.floor(duration)`.
   - Read at most 3 files at the same time.
5. After the last file, call the update function one time with `withDurations` (item 3, one Undo step). Then show the result text of step 1. The feed check reads again after the draft saves, as after other edits.
6. The button is off while the read runs. Studio reads nothing when the sheet opens (item 6).
7. Tests in `feedcheck.test.mjs`: the texts of `durationRow` for 1 and 5 tracks and after a read with a failed file, and `withDurations` with two items. Each failure message names ADR 0290 with its item and the fix.

## Packet 275c: Undo In The Bar (Items 7 To 10)

Start only after packet 275b is committed, because both change `editor.js`.

Files: `crates/api/ui/app.js`, `crates/api/ui/undonotice.js`, `crates/api/ui/editor.js` (only `ReleaseCreditFields`), the tests of the Catalog notice in `crates/api/ui-tests/`.

1. Remove the two `CatalogUndoNotice` renders (`app.js` near line 4937, `editor.js` in `ReleaseCreditFields`). A Catalog change shows no notice (item 7).
2. Remove `CatalogUndoNotice` and each state, function and text that only the notice used, such as `catalogNotice` and `setNotice` of `ReleaseCreditFields`. Keep `catalogChanged` and its record of the step in `catalogHistory` and in the page draft.
3. The bar shows `UndoButtons` when `catalogHistory.current.canUndo` is true (item 8). This applies to Overview, each list page of the Catalog and the change set page of the Catalog. **Undo** calls `undoCatalog`. **Redo** is off, because a Catalog step has no Redo (ADR 0254 item 37 in ADR 0282). The bar must update after a change and after an Undo.
4. Put the rule that gives the buttons of the bar into a model function with no Preact, for example in `shell.js` or `undohistory.js`. Give it a Node test: no buttons with no step, the buttons with a step, and no change on the page of a feed (item 9).
5. Remove or change each test that asserts the notice. Each new failure message names ADR 0290 with its item and the fix.

## Packet 275d: A Shorter "What Changes" (Items 15 To 20)

Start only after packet 275c is committed, because both change `app.js`.

Files: `crates/core/src/publisher/page_change.rs`, `crates/api/src/routes.rs`, the API tests in `crates/api/src/tests.rs`, `crates/api/ui/movepages.js`, `crates/api/ui/app.js` (only the change set page), `crates/api/ui-tests/movepages.test.mjs`.

1. `page_change.rs`: add a public function that gives the artist page of a release: the first page whose link to the release has the role `Artist` (`link_roles`), with the kept links (`catalogs_with_kept`). It gives `None` for a page and for a release with no artist page.
2. `routes.rs`, `catalog_review_json`: a row goes into `catalog_changes` only when its place changes (`now != after`). A feed with no place (`has_catalog_place` is false) goes in when the change set writes it (item 15). Each feed of the change set stays in `feeds` (item 16).
3. Each row gets `medium`, `publisher_roles` (as the feed list gives them) and `artist_page_id` (the ID of step 1 with the places after the change, or null) (item 20).
4. `movepages.js`, `catalogReview`: give groups. A release row whose `artist_page_id` is a row of the list goes into the fold of that row (item 17). The fold title is "{n} releases of {title}" or "1 release of {title}". Other release rows stay rows of their own (item 18). Each row title ends with " · {type}", with the type from `feedKind` (item 19).
5. `app.js`: render each fold closed, below its artist row, with the disclosure style of the page. Use one summary line for each row (ADR 0028).
6. Tests: the API test of item 15 and item 20, and the Node test of items 17 to 19. Each failure message names ADR 0290 with its item and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the places, the types and the artist page. The UI makes groups and words only. The duration is a fact of the file, and the core writes the tag.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each function works from the keyboard.
- No toast: no message that goes away by itself (musicindex ADR 0026).
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0290 does not give, stop and report. Do not decide it.

## Mechanical Acceptance Criteria

- Packet 275a: `tools/node --test crates/api/ui-tests/` passes, with the new tests of `recipients.test.mjs`.
- Packet 275b: `tools/node --test crates/api/ui-tests/` passes, with the new tests of `feedcheck.test.mjs`.
- Packet 275c: `tools/node --test crates/api/ui-tests/` passes, with the test of the bar model.
- Packet 275d: `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/` pass, with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px and with the fit check at 390 px and 761 px. They are open until that check runs.

- Packet 275a: the row "Middle Season (mixing and mastering)" of the TJ data names the node first and shows "Can use middleseasonmusic@fountain.fm".
- Packet 275b: the feed check of the White Triangles feed shows one row with **Read the Durations**. After the read, the five rows are gone, and Review shows five durations.
- Packet 275c: after **Publish** with three artists, no notice shows, the page does not move, and the bar of Overview shows **Undo**. **Undo** puts back the change.
- Packet 275d: after **Publish** with three artists on the TJ data, "What changes" shows the artist rows with their folds.
