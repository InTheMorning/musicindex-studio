# Studio v1 Task 277: A Missing Recipient, Track File Names And The Sheet Line

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), finding 61, and the walk of task 276.
Decisions: [ADR 0292](../archive/adr/0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md). It changes [ADR 0291](../adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 2 and 15.

Status: done.

- Packet 277a: the main session moved the recipient count into the core (`pipeline::other_recipient_count`). The copy preview function was longer than the clippy limit. The walk of the copy form of "Sink or Swim (EP)" showed the hint line, and the sheet check was clean.
- Packet 277b: the walk of the same copy put `01-all-apology-ep-track.mp3` to `05-hell-of-a-season-acoustic-rendition.mp3` and `cover.jpg` in the release folder. The title of the first track is "All Apology (EP Track)". Thus the criterion name `01-all-apology.mp3` was too short.
- Packet 277c: the main session moved the comparison of the place parts into the core (`CatalogPlaceParts::changes_to`). Before, the Review of the Catalog and the sheet preview had two copies of it. The sheet **Change publisher…** of Elijah Lied with "Self-published" says "After: Publisher: Doerfel-Verse → self-published" at 1280 px and 390 px. The sheet check is clean. The line "Now" of the sheet keeps the place words (ADR 0291 item 15).

Read ADR 0292 first. Each item number below is an item of ADR 0292. The packets change the same files. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Copy preview | extend | crates/api/src/routes.rs | `feed_copy_preview` gives `source_values`. Add the count of the other recipients. |
| Source host values | reuse | crates/core/src/pipeline.rs | `source_host_values` gives the group of ADR 0291 item 7. |
| Copy form words | extend | crates/api/ui/addfeeds.js | `sourceHostTitle`, `copyLine` and `bringFilesLabel` give the words of the copy form. |
| Copy form | extend | crates/api/ui/app.js | `MakeFeedForm` renders the group of the source host values. |
| Brought files | extend | crates/api/src/routes.rs | `copy_assets` gives the library path of each brought file. |
| Place parts | reuse | crates/core/src/publisher/page_change.rs | `catalog_place_parts` gives the label names and the publisher names. |
| Sheet preview | extend | crates/core/src/publisher/page_change.rs | `PageChangePreview` gives the place of the sheet result. |
| Sheet result | extend | crates/api/ui/movepages.js | `pageSheetResult` gives the line "After:". `catalogReview` already makes the part lines. |

## Packet 277a: A Copy With No Recipient Left (Items 1 To 3)

Files: `crates/api/src/routes.rs` (only `feed_copy_preview`), `crates/api/ui/addfeeds.js`, `crates/api/ui/app.js` (only `MakeFeedForm`), `crates/api/ui-tests/copyvalues.test.mjs`, the API test of the copy preview in `crates/api/src/tests.rs`.

1. The copy preview gives `other_recipients`: the number of recipients in the channel and in each track that are not in the group of ADR 0291 item 7.
2. A model function in `addfeeds.js` gives the hint line of item 1, or null. The line shows when `other_recipients` is 0 and each recipient of the group is in `leave_out`.
3. `MakeFeedForm` shows the line below the group, as a hint.
4. Tests: the Node test of the model with all selected, with one recipient kept, and with other recipients. The API test of `other_recipients`. Each failure message names ADR 0292 with its item and the fix.

## Packet 277b: The Names Of Brought Files (Items 4 To 7)

Files: `crates/api/src/routes.rs` (only `copy_assets` and a new name function near it), the API test of task 276e in `crates/api/src/tests.rs`.

1. `copy_assets` gives each audio file the name `{nn}-{title}.{ext}` of item 4, the channel image `cover.{ext}`, and each other image `image-{n}.{ext}` (items 5 and 6).
2. Two same names get `-2`, `-3` and so on (item 7).
3. Tests: a unit test of the name function with two tracks of the same title, a title with other characters, a source address with no extension, and a cover. Each failure message names ADR 0292 with its item and the fix.

## Packet 277c: The Line "After:" Of A Catalog Sheet (Items 8 To 10)

Files: `crates/core/src/publisher/page_change.rs` (only the preview), `crates/api/src/routes.rs` (only the preview answer), `crates/api/src/tests.rs`, `crates/api/ui/movepages.js` (only `pageSheetResult`), `crates/api/ui/editor.js` (only the render of the result lines of the sheet), `crates/api/ui-tests/movepages.test.mjs`.

1. The preview of a page change gives `place_changes` in the form of `catalog_changes` (ADR 0291 item 13): the parts that change, with the names before and after.
2. `pageSheetResult` gives one line "After: {part}: {now} → {after}" for each part, with the words of `catalogReview`. Use one shared word function in `movepages.js` for the two places.
3. The lines "Changes {n} releases." and the line of the kept releases do not change (item 10).
4. Tests: the API test of `place_changes` in the preview, and the Node test of the lines. Each failure message names ADR 0292 with its item and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the counts and the parts. The UI makes the words only.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Do not commit. Do not change a file outside the files of the packet. Keep each existing code comment. Leave the change in the working tree and report it.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0292 does not give, stop and report.

## Mechanical Acceptance Criteria

- Each packet: `cargo test -p studio-core`, `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings` and `tools/node --test crates/api/ui-tests/*.test.mjs` pass, with the new tests of the packet.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 277a: the copy form of "Sink or Swim (EP)" shows the hint line with both checkboxes selected, and no line after the recipient checkbox is cleared.
- Packet 277b: the Files page of the copy shows `01-all-apology.mp3` and `cover.jpg`.
- Packet 277c: the sheet of **＋ Publish an artist** on the TJ data says "After: Publisher: self-published → Doerfel-Verse".
