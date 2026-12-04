# Studio v1 Task 282: The Find Sheet Findings Of The rc.35 Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 93 to 95, 100 and 101.
Decision: [ADR 0298](../adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md). Each item number below is an item of ADR 0298, unless the text names a different record. [ADR 0297](../adr/0297-find-on-music-index-in-an-add-form.md) gives the add forms that ADR 0298 changes.

Status: done. Each packet is done. The walk of 2026-12-04 checked the groups, the step with the card, the step with **Type the Name** and the field "Name" with a fetch patch, in Light and in Dark, at 1280 px and at 390 px.

- Operator choice (2026-12-03): finding 96 is split. This task builds no new button name. A subsequent record gives the names after the restatement of ADR 0228, ADR 0256 and ADR 0278.

The packets change shared files. Run them in this sequence: 282a, 282b and 282c. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Search route | extend | crates/api/src/people.rs | `search_index` gives `rows` and `feeds`. `mark_feed_hits` marks only `feeds` with `yours` and `in_studio_id`. Mark `rows` too, and add `writable`. |
| Feed marks | extend | crates/api/src/people.rs | `FeedMarks` and the function that makes it near line 900 hold the connectors and the feeds of the collection. |
| Search rows model | extend | crates/api/ui/addfeeds.js | `addSearchRows` filters the rows by the kind of the form. Add the groups of items 1 to 6. |
| Result mark | reuse | crates/api/ui/addfeeds.js | `addResultMark` gives "Yours" and "In Studio". |
| Found page values | extend | crates/api/ui/addfeeds.js | `foundPageValues`, `foundIndexPage` and `foundPages` give the values and the pages of a found release. Add the step of items 7 to 12. |
| Add find sheet | extend | crates/api/ui/app.js | `AddFindSheet` near line 1548 renders the search, the results and the step after a release. |
| Result row | reuse | crates/api/ui/pickers.js | `SearchResults` renders each result row with its cover and its artist. |
| Kind words | reuse | crates/api/ui/shell.js | `feedKind` and the release kind words of the feed list. |
| Role words | reuse | crates/api/ui/shell.js | `roleWord` gives the screen word of each role. |
| Required mark | extend | crates/api/ui/app.js | The field "Name" of the page form. Add the mark of musicindex ADR 0111 R-REQUIRED-6. |
| Word guard | extend | crates/api/ui-tests/words.test.mjs | The guard of the word "hosting". Add the texts of the add forms. |

## Packet 282a: The Marks Of The Page Rows (Items 2 To 4, API)

Files: `crates/api/src/people.rs` (only `search_index`, `mark_feed_hits`, `FeedMarks` and their helpers), `crates/api/src/tests.rs`.

1. Each row of `rows` that is a feed of the collection gets `in_studio_id`, as a feed of `feeds` does. Each row of `rows` gets `yours` when its feed address is on a connected file host.
2. Each mark `in_studio_id` that is not null comes with `writable`: true when the feed of the collection has a file host, false when it is read-only.
3. Tests: an API test with a writable page, a read-only page and a page that is not in the collection, in `rows` and in `feeds`. Each failure message names ADR 0298 with its item and the fix. The test sends no request to a host outside the computer.

## Packet 282b: The Models Of The Groups And Of The Step (Items 1 To 13, UI Models)

Start after packet 282a is committed.

Files: `crates/api/ui/addfeeds.js`, `crates/api/ui-tests/addfeeds.test.mjs`, `crates/api/ui-tests/words.test.mjs`.

1. A model function gives the three groups of items 1 to 6 for a page form from `rows`, `feeds` and the feed list. Group 2 holds the writable pages of the collection with the role of the form or with no role, whose title has the typed text. A row with `in_studio_id` and `writable` false shows in no group (item 4). Group 3 holds the other rows of `rows` with the role words. Group 5 holds `feeds` with the kind word and the artist: the kind word of R-WORD-1 when the row has a track count, else "Release" (item 5). No text says "Feed".
2. A model function gives the step of items 7 to 12 from the found values and the pages of the release: the line, the card of item 8 or the line of item 9, the button of item 10 only with a start value for the name, and the line and the button of item 11.
3. Each text of the page forms uses "publisher" for the role `hosting` (item 13). Extend `words.test.mjs` so that it examines the texts of `addfeeds.js` and the add form texts of `app.js`.
4. Tests: the groups with each case of items 2 to 5, the step with each case of items 8 to 11, and the word guard. Each failure message names ADR 0298 with its item and the fix.

## Packet 282c: The Sheet (Items 1 To 15, UI)

Start after packet 282b is committed.

Files: `crates/api/ui/app.js` (only `AddFindSheet`, the page form fields "Name" and the Add sheet of a page), `crates/api/ui/styles.css` (only the rules of the new card and the required mark), `tools/sheets.json` when a new sheet step needs an entry.

- `addPageSearchGroups` and `foundReleaseStep` are committed in `crates/api/ui/addfeeds.js` (commit 9dc4403). `app.js` imports them, and this packet does not change `addfeeds.js`.
- `AddFindSheet` gets the collection feeds as a new prop `feeds`. Its two callers in `app.js` give it.

1. `AddFindSheet` in a page form shows the groups of packet 282b with `SearchResults` rows (item 16). The rows "Add from …" do not show in the step after a release (item 7).
2. The step shows the line, the card and the buttons of packet 282b. **Type the Name** opens the form with the link and the focus in the field "Name", and the line of ADR 0297 item 20 next to the field with the required mark (item 12).
3. The group "On Music Index" of the Add sheet of a page shows groups 3 and 5, and a selection follows the step (items 14 and 15).
4. The main session checks the visual criteria with screenshots. The Music Index search needs the network, so the walk uses a fetch patch with fixed answers.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the marks, the role, the kind and the track count. The UI makes the groups and the words only.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- No test sends a request to a host outside the computer (ADR 0045).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0298 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 282a: `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packets 282b and 282c: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark, and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 282c: the Label form with the three groups, the step after a release with a card, the step of item 11, and the form after **Type the Name** with the line next to the field "Name".

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-282-the-find-sheet-findings-of-the-rc35-check.md` (this file), the packet named in the note of the run
- `docs/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md`
- `docs/adr/0297-find-on-music-index-in-an-add-form.md`, only the items that the packet names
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
- `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings`, `tools/node --test crates/api/ui-tests/*.test.mjs`, `tools/gate.sh`

At the end, report:
1. files changed
2. tests run
3. behavior changed
4. deviations from task
5. unresolved concerns
