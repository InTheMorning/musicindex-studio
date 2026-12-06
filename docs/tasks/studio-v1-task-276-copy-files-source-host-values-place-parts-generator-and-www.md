# Studio v1 Task 276: Copy Files, Source Host Values, Place Parts, Old Generator And The www Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 45, 46, 55, 57 and 58.
Decisions: [ADR 0291](../adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). It changes [ADR 0233](../archive/adr/0233-each-add-form-finds-on-music-index-and-copies-the-found-feed.md) items 9 and 11, [ADR 0282](../archive/adr/0282-catalog-and-overview.md) item 97, [ADR 0265](../adr/0265-a-changed-feed-names-studio-as-its-generator.md) item 12 and [ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) item 12.

Status: done. Packet 276a is in 1393ef1, packet 276b is in 874281d, packet 276c is in 15b122e, packet 276d is in 7dea8bc, and packet 276e is in the next commit.

Corrections of the main session: in 276b, three code comments that the packet deleted are back, and a label page gets no label part, because its place names only its publishers. In 276c, step 5 of the packet asked for no folder read when more than `www.` is different. That was an error of the task: the move check of ADR 0283 uses that read, so the read stays. The comparison moved from `routes.rs` into `outside::folder_result` in the core. The core gives each feed `folder_agrees`, and the notice "Other sources give a different address." leaves out the folder line when it is true. The card still compared IDs with `includes` after the answer changed to objects, so the row did not show. `addressDifferenceRows` in `outsidecheck.js` now gives the row, with a Node test. The server line of the card can break, because it is an address. In 276d, the recipient group needs two or more tracks, because one track cannot show a different `customValue` in each track. The recipient line names the recipient by its `name`, not by its full address. The form uses the singular for one value, one track and one recipient (`sourceHostTitle`, `copyLine`). The OP3 line shows only when the copy preview finds an OP3 prefix with the GUID of the source (`op3`). In 276e, the checkbox and its line use the words of item 1, with the size in MB (`bringFilesLabel`). Each library record of a copy has the plain address of its file. With the OP3 address, the move plan found no audio file, and each download counted a play for the source feed. A failed move after the downloads writes a line in the server log.

Read ADR 0291 first. Each item number below is an item of ADR 0291. The packets change the same files (`routes.rs`, `app.js`). Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Fields of a diff | extend | crates/core/src/review.rs | The field view gives the old and the new `generator`. Add the old text of a different tool there. |
| Generator text | reuse | crates/core/src/feed.rs | `GENERATOR` gives the text of Studio. |
| Review of a feed | extend | crates/api/ui/review.js | It names the field "Generator". Add the model of the notice there. |
| Place of a feed | extend | crates/core/src/publisher/page_change.rs | `catalog_place` makes the place words. Give the parts (label names and publisher names) from the same search. |
| Catalog Review rows | extend | crates/api/src/routes.rs | `catalog_review_json` makes `catalog_changes`. |
| Catalog Review model | extend | crates/api/ui/movepages.js | `catalogReview` gives the rows of "What changes". |
| Folder disagreements | extend | crates/core/src/address.rs | `folder_disagreements` gives the feeds whose address does not agree with the folder. |
| Outside check reads | reuse | crates/core/src/outside.rs | `read_hosted` and `folder_address` read a feed at its public and folder address. |
| File host card | extend | crates/api/ui/app.js | The row **Different addresses** near line 3237. |
| Copy of a found feed | extend | crates/core/src/pipeline.rs | `new_feed_with` makes the new feed from the found feed. |
| OP3 prefix | reuse | crates/core/src/media.rs | The core parses the OP3 prefix with `pg=` (ADR 0076). |
| Copy preview | extend | crates/api/src/routes.rs | `/feeds/copy-preview` gives the counts of the copy form. |
| Copy form | extend | crates/api/ui/app.js | `MakeFeedForm` sends `copy_from` to `POST /feeds/new`. |
| Downloads | reuse | crates/core/src/download.rs | The queue, `fetch` and `finish` put the bytes of a file into the library. |
| Release move plan | reuse | crates/api/src/routes.rs | `release_move_plan` and `apply_release_move` add the file operations and change the addresses of a release. |

## Packet 276a: The Old Generator (Items 16 To 18)

Files: `crates/core/src/review.rs`, `crates/api/src/routes.rs` (only the answer of the diff), `crates/api/ui/review.js`, the Review of a feed in `crates/api/ui/editor.js` and in the change set page of `crates/api/ui/app.js`, tests in `crates/core` and `crates/api/ui-tests/review.test.mjs`.

1. The core gives `replaced_generator` with the diff of a feed: the old text when the base has a `generator` that does not name Studio and the diff changes it. Else it gives null. Use the test of ADR 0269 that decides if a tag names Studio.
2. `review.js`: a model function gives the notice text of item 16 from `replaced_generator`, or null.
3. The Review of a feed and each feed of a change set show the notice above the changes, in the information style of the page. No warning style.
4. Tests: a base with "Handcrafted by Tjunta from Demu Open Source Template v0.1.1" gives the text, and a base with "Music Index Studio 0.1.0-rc.34" gives null. A Node test of the notice text. Each failure message names ADR 0291 with its item and the fix.

## Packet 276b: The Parts Of A Place (Items 12 To 15)

Files: `crates/core/src/publisher/page_change.rs`, `crates/core/src/publisher.rs` (only an export), `crates/api/src/routes.rs` (only `catalog_review_json`), `crates/api/src/tests.rs`, `crates/api/ui/movepages.js`, `crates/api/ui/app.js` (only the change set page), `crates/api/ui-tests/movepages.test.mjs`.

1. `page_change.rs`: add a public function that gives the place parts of a page or a release: the label names and the publisher names, from the same search as `catalog_place`. `catalog_place` stays for the other screens (item 15).
2. `catalog_review_json`: each row gets `place_changes`, a list of the parts that change. Each part has `part` (`label` or `publisher`), `now` and `after` (lists of names). Keep `now` and `after` of the row for the other callers.
3. `movepages.js`: each row gives one line for each part: "Label: {now} → {after}" or "Publisher: {now} → {after}". An empty label list gives "none". An empty publisher list gives "self-published". Two or more names use "and". A page that is only a publisher keeps no line (item 14).
4. `app.js`: render these lines in place of the lines "Now:" and "After:".
5. Tests: the API test gives `place_changes` for an artist after **Publish** and for a release after a label change. The Node test gives the lines. Each failure message names ADR 0291 with its item and the fix.

## Packet 276c: The www Check (Items 19 To 22)

Files: `crates/core/src/address.rs`, `crates/core/src/outside.rs`, the collection code that records the result, `crates/api/src/routes.rs` (only the card answer and the outside check route), `crates/api/ui/app.js` (only the row **Different addresses**), tests in `crates/core` and `crates/api`.

1. When a feed address and its folder address are different only in a start `www.` of the host name, the outside check reads the feed at the two addresses. Use `read_hosted` and the `Web` of the check. Use a local test server, never a host outside the computer.
2. The same bytes: the core records that the addresses agree. `folder_disagreements` then leaves out the feed, and the feed has no mark of a difference.
3. Different bytes or a failed read: the card answer gives for each feed the feed address, the folder address and a cause: `different_files`, `read_failed` or `different_address`.
4. `app.js`: each feed of the row gives "Feed: {address}", "Folder: {address}" and the text of item 21 for its cause. Each address keeps `data-fit-allow-break`.
5. Tests: same bytes give no disagreement, different bytes give `different_files`, and a difference of more than `www.` gives `different_address`. The folder read of ADR 0283 stays as it is, because a move check uses it. Each failure message names ADR 0291 with its item and the fix.

## Packet 276d: The Values Of The Source Host (Items 7 To 11)

Files: `crates/core/src/pipeline.rs` (`new_feed_with` and a new helper near it), `crates/api/src/routes.rs` (copy preview and `POST /feeds/new`), `crates/api/ui/app.js` (only `MakeFeedForm`), a new model function in a UI model module with its Node test, tests in `crates/core`.

1. Core: a function finds the values of item 7 in the found feed. It gives each website and each recipient with an ID, its text and its count of tracks.
2. The copy preview gives these values and the host name of item 9.
3. `new_feed_with` puts the new feed GUID in each OP3 prefix `pg=` (item 8). It leaves out each value whose ID is in the request field `leave_out` (item 10). The splits of the other recipients do not change.
4. `MakeFeedForm`: the line of item 8, and the group "{n} values point to {host}" with one checkbox "Leave out …" for each value, selected at the start. A recipient line names its track count, for example "Leave out the node 03ae… in 9 tracks". The form sends `leave_out`.
5. Tests: a feed in the Wavlake pattern (one node with `customKey` 16180339 and a different `customValue` in each item, an OP3 prefix with the source GUID, a website on the source host). The copy has the new GUID in OP3 and leaves out the selected values. A recipient with one `customValue` in each item is not in the group. Each failure message names ADR 0291 with its item and the fix.

## Packet 276e: A Copy Brings Its Files (Items 1 To 6)

Start only after packet 276d is committed, because both change `MakeFeedForm` and `new_feed_with`.

Files: `crates/core/src/pipeline.rs`, `crates/core/src/download.rs` (only when needed), `crates/api/src/routes.rs`, `crates/api/src/downloads.rs`, `crates/api/ui/app.js` (only `MakeFeedForm`), the Files page in `crates/api/ui/editor.js` (only for item 4), tests in `crates/api/src/tests.rs`.

1. The copy preview gives the count of audio files and images, the total of the `length` values when each enclosure has one, and the name of the file host of the new release.
2. `MakeFeedForm`: the checkbox of item 1, selected at the start. It shows only when the count is more than 0 and the release has a file host. The form sends `bring_files`.
3. With `bring_files`, the make records a library file for each enclosure and image of the new feed, as the add of a published feed does (ADR 0287 item 26), and queues the downloads.
4. When the last download of the release ends, Studio makes the plan of `release_move_plan` with the file host of the release as the target and applies it with `apply_release_move`. The draft then has the file operations and the new addresses (item 3). The first write puts the files on the file host.
5. A file whose download fails keeps the address of the source (item 4). Studio deletes nothing on the source host (item 5).
6. Tests: an API test with a local web server for the source files and a local test file host. After the downloads, the draft has the addresses of the file host, and the write puts the files there. Each failure message names ADR 0291 with its item and the fix.

If `release_move_plan` cannot plan a move to the file host that the feed already uses, stop and report. Do not decide a different method.

## Constraints

- No feed rule in the UI (ADR 0065). The core finds the values, makes the parts of a place, decides if a generator names Studio and compares the reads. The UI makes the words only.
- No test sends a request to a host outside the computer (ADR 0045).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each function works from the keyboard.
- No toast: no message that goes away by itself (musicindex ADR 0026).
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0291 does not give, stop and report. Do not decide it.

## Mechanical Acceptance Criteria

- Each packet: `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/` pass, with the new tests of the packet.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px and with the fit check at 390 px and 761 px. They are open until that check runs.

- Packet 276a: the Review of the White Triangles feed shows the notice with "Handcrafted by Tjunta from Demu Open Source Template v0.1.1".
- Packet 276b: after **Publish** with three artists on the TJ data, each artist row says "Publisher: self-published → Doerfel-Verse".
- Packet 276c: the card of the doerfelverse.com folder in the TJ data shows no row for "Come Back To Me" when the two addresses give the same file.
- Packet 276d: the copy form of a Sara Jade release lists the website and the Wavlake node, with each checkbox selected.
- Packet 276e: after a copy with the checkbox, Review shows the addresses of the file host for each track and the cover.
