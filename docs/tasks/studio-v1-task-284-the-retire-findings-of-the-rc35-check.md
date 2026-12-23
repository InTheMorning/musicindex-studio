# Studio v1 Task 284: The Retire Findings Of The rc.35 Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 79, 80 and 83 to 85.
Decision: [ADR 0382](../adr/0382-feed-moves-retirement-and-copies.md). Each item number below is an item of the archived [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md), unless the text names a different record. The archived [ADR 0299](../archive/adr/0299-feed-moves-and-retirement.md) gives the retire and the delete that ADR 0300 changes. The item map of ADR 0382 gives the current item for each of them.

Status: done. Each packet is done. The walk of 2026-12-04 checked the section "Retire and remove", the first sheet and the file list of the final sheet with a fetch patch, in Light and in Dark, at 1280 px and at 390 px. No screenshot shows the steps of the Retire block before and after the write, because they need a real retire on a host. That visual check stays open for the operator.

- Main session choice (2026-12-04): step 1 says "Written." when `ask` is `written` and the core gives no write time. Step 2 keeps the answer of the last check after the text of item 14.
- Main session choice (2026-12-04): packet 284b gives the editor an empty renderer of the section `retire`, and the step buttons use the new labels. Packet 284c fills the section.

- Operator choice (2026-12-03): the texts of findings 79, 80, 83, 84 and 85 are in the findings file. ADR 0300 gives each of them.
- Main session choice (2026-12-03): the core stores the time of the write that set "Hide from apps", because the collection keeps only the last write of a feed (`record_feed_write`). "With a podping" means that the announcement of that write has a podping in the state sent. A podping that waits in the queue gives "Written at {time}." until it is sent.
- Main session choice (2026-12-03): a `manual` file host uses the same file list. Its list of addresses to delete by hand (ADR 0299 item 112) holds only the selected files.

The packets change shared files. Run them in this sequence: 284a, 284b and 284c. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Retire state | extend | crates/core/src/feed_retire.rs | `retire_facts` and `RetireState` give `ask`, `removal`, `removal_done` and `delete`. Add the hide state of the hosted file, the hide write time and the podping. |
| Retire route | extend | crates/api/src/feed_retire.rs | `retire_state` gives the answer of the core. `delete_draft` and `SentDelete` take `with_files`. |
| Write records | extend | crates/core/src/collection.rs | `record_feed_write`, `feed_write` and the migrations near `user_version`. Add the hide write time. |
| Write pipeline | extend | crates/core/src/pipeline.rs | `write_draft_signed_inner` records the write and the announcements. Record the hide write time when a write turns "Hide from apps" on. |
| Announcements | reuse | crates/core/src/announce.rs | `Announcement` has `podping`, `state` and `created_at`. |
| Delete draft | extend | crates/core/src/feed_delete.rs | `start_delete_draft`, `add_file_deletes`, `summary`, `StayReason` and `StayingFile`. Add the list of the files that the delete can remove and a selection. |
| Host operations | reuse | crates/core/src/pipeline.rs | `host_operations` gives the allowed and the blocked deletions, and `HostOperation` has the size and the path. |
| Manual delete | extend | crates/core/src/manual_upload.rs | `delete_addresses` and `check_deleted` take a boolean. Take the selection. |
| Retire models | extend | crates/api/ui/feeddelete.js | `DELETE_CHOICES`, `deleteChoices`, `retireHeadLine`, `retireSteps`, `retireCheckedLine` and `retireBlockShown`. |
| Page sections | extend | crates/api/ui/pages.js | `PAGES` gives the section `feed` with `rows: ['facts']` on three pages. Add the section of item 6. |
| Feed facts and delete | extend | crates/api/ui/editor.js | `FeedFacts`, `FeedDelete`, `showSections` and the feed pages `AlbumPage`, `PlaylistPage` and `PublisherPage`. |
| Timer pattern | reuse | crates/api/ui/editor.js | `FeedFacts` reloads the announcements with `setInterval` while `isWaiting` is true. |
| Remove label | reuse | crates/api/ui/writeresult.js | `removeLabel` gives **Remove from Collection** or **Discard the Release…**. |

## Packet 284a: The Retire State And The File Selection (Items 2, 12, 15, 21 And 22, Core And API)

Files: `crates/core/src/feed_retire.rs`, `crates/core/src/feed_delete.rs`, `crates/core/src/collection.rs` (only the write records and one migration), `crates/core/src/pipeline.rs` (only the record of the hide write in `write_draft_signed_inner`), `crates/core/src/manual_upload.rs` (only `delete_addresses` and `check_deleted`), `crates/core/tests/feed_retire.rs`, `crates/core/tests/feed_delete.rs`, `crates/core/tests/placeholder_guid.rs` (only the tests of the manual delete), `crates/api/src/feed_retire.rs`, `crates/api/src/tests/feed_retire.rs`, `crates/api/src/tests.rs` (only the test of the manual delete).

1. The answer of the retire state gets `hosted_hides` (the hosted file or the last written copy has "Hide from apps" on), `hide_written_at` (seconds, or null) and `hide_podping` (true when the announcement of that write has a podping in the state sent). The core records `hide_written_at` at the write that turns "Hide from apps" on, in one new column or table with one migration. A write that turns it off clears it. Each other write keeps it.
2. The delete draft answer gives `candidates`: each file that the files option can remove, with an `id` (the connector ID and the path), the type (audio, image or other), the size when the host gave it, and the path. The `stays` list keeps its reasons.
3. `POST /feeds/{id}/delete/draft` takes `files`: a list of the `id` values of `candidates`. `with_files: true` with no `files` selects each candidate, so that an older client keeps its behavior. The core refuses an `id` that is not in `candidates`, with `400`, and adds no file of `stays` (item 21).
4. The `manual` branch takes the same selection for its list of addresses and for `check_deleted`.
5. Tests: the three new fields before and after a hide write, after a subsequent write, after Stop Retiring, and with a podping that waits and one that is sent. The selection of two of three candidates deletes only those two. An `id` of a shared file gives `400`. The manual list holds only the selection. Each failure message names ADR 0300 with its item and the fix. No test sends a request to a host outside the computer.

## Packet 284b: The Models (Items 1 To 4, 6, 10 To 16, 18 And 19, UI Models)

Start after packet 284a is committed.

Files: `crates/api/ui/feeddelete.js`, `crates/api/ui/pages.js` (only the section of item 6), `crates/api/ui-tests/feeddelete.test.mjs`, `crates/api/ui-tests/pages.test.mjs` if it exists, else the test file that examines `PAGES`.

1. `DELETE_CHOICES` and `deleteChoices`: the texts of items 1 to 3. The second row does not show when `hosted_hides` is true.
2. The final sheet title "Delete the Feed", the text of step 3 "Delete the feed" and its button **Delete the Feed** (item 4).
3. `retireHeadLine` and `retireSteps`: the texts and marks of items 10 to 13. Step 1 with `draft_only` gives the actions **Stop Retiring** and **Review**, with **Review** last. The time of item 12 uses the formatter of `retireCheckedLine`.
4. A model function gives the check window of items 14 to 16 from `hide_written_at`, the time now and `removal_done`: the text of step 2 and the time of the next check, or null. Checks are 30 seconds apart, for 10 minutes after `hide_written_at`.
5. A model function gives the file list of items 18 and 19: the rows, the state of the row check box (`on`, `off` or `mixed`), Select All, Deselect All and the `files` value for the route.
6. `PAGES` gives the section `retire` after the section `feed` in the tier `setup` on the release, publisher and playlist pages (item 6). The section `feed` keeps `rows: ['facts']`.
7. Tests: each item of this packet, with the texts of ADR 0300. Correct each existing test that asserts a superseded text, and change its message to name ADR 0300. Each failure message names ADR 0300 with its item and the fix.

## Packet 284c: The Pages And The Sheets (Items 5 To 11, 14 To 20, UI)

Start after packet 284b is committed.

Files: `crates/api/ui/editor.js` (only `FeedFacts`, `FeedDelete`, the section renderers of `AlbumPage`, `PlaylistPage` and `PublisherPage`, and a new component of the section "Retire and remove"), `crates/api/ui/styles.css` (only the rules of the file list), `crates/api/ui-tests/feeddelete.test.mjs` (only the scan tests that read `editor.js`).

1. `FeedFacts` holds only the facts (item 5). A new section "Retire and remove" holds the domain line, the Retire block or **Delete from File Host…**, and the remove button, in this sequence (items 6 to 9). The three feed pages render it from the section `retire` of `PAGES`.
2. Step 1 shows **Review** before the write. It opens Review as the button of the top bar does (item 11).
3. While the page is open, a timer reads the retire state at the times of the window model, with no error notice for a failed automatic read. **Check Again** keeps its error notice (items 15 and 17). The timer stops when the window ends, when `removal_done` is true and when the page closes.
4. The final sheet shows the fold "Show the files ({n})" with the rows of the model, Select All, Deselect All, and the files that stay with their reason. A change of the selection asks the core for the delete draft again (items 18 to 22).
5. The scan tests of `feeddelete.test.mjs` that name `editor.js` follow the new places. The domain line is in the section "Retire and remove" (item 8).
6. The main session checks the visual criteria with screenshots.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the hide state, the write time, the podping, the candidates and the reasons. The UI makes the texts, the window and the selection.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- A destructive button is the first button of its row ([ADR 0374](../adr/0374-interface-components.md)).
- No test sends a request to a host outside the computer (ADR 0045).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true. Change each code comment that cites ADR 0283 or ADR 0284 in a file of the packet to cite ADR 0299 with the item of its item map.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0300 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 284a: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packets 284b and 284c: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark, and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 284c: the first sheet with three rows and with two rows. The Retire block before the write, within the 10 minutes and after them. A release page with "Feed facts" open and the section "Retire and remove" below it. The final sheet with the fold of the files open and a mixed selection.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md` (this file), the packet named in the note of the run
- `docs/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md`
- `docs/adr/0299-feed-moves-and-retirement.md`, items 95 to 140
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
