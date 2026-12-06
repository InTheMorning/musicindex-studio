# Studio v1 Task 279: Defects Of The rc.35 Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 70, 74, 78, 82, 86, 87, 89 and 92, and the flaky SFTP test of the rc.35 gate.

Status: done. The main session did the visual check of each packet on 2026-12-03 with a copy of the TJ walk data. The operator check of finding 87 passed on 2026-12-03 with the release binary of `88e72fb`.

- Packet 279a: the main session changed `relay_events`, because the first version dropped the events of a request that ended at the deadline. The guard of finding 70 is a core test of `name_sources` with a relay that sends one event and no EOSE. The first API test used a relay with no port, and it passed before the fix. The SFTP suite passed five runs in sequence.
- Packet 279b: the group heading uses `isPending` of its list, so the page makes no comparison of its own.
- Packet 279c: the guard finds each UI module that sends a Music Index search, and it needs `SearchResults` in each one. `FindForm` sends no such request, so the guard has no exception. `SearchResults` has the option `renderFeed` for the rows of "Add tracks", which open the tracks of a feed.
- Visual check: the person "Mary Test" with one website shows "1 change not saved" after **Remove**, and the heading "Websites" has the teal change mark of `ChangedMark`. "Recommend music" shows the artist of each hit. The covers showed their initials, because the sandbox of the check let no image host through. The track menu stays on "Support links of this track" with one open entry. The deleted feed shows its head words, the checklist line, and Review with only the delete notice and **Put the File Back**. The write notice is 104 px in the states "no reply" and "confirmed", with the content in the middle and the check icon. The fit check found two older faults: the addresses of the recommended feeds and the feed address of the page head break inside a word.
- Packet 279d: the first version removed the **Review** button from each page with no edit. No decision gives that rule, and step 2 of this packet asked for it in error. ADR 0282 item 96 keeps one **Review** button in the top bar, so the main session put it back. The cause of the finding: Review had no state for a done delete, and it showed the file host panel of a read-only feed. The main session also limited the delete mode of Review to a diff with no change. **Put the File Back** starts a restore draft, and Review then gives its usual write. The visual check showed that the panel "This release has no artist page" also showed in the delete mode, so the delete mode also hides the panels that stop a write.
- Packet 279e: the main session wrote it. A rule `.notice strong` made the line a block, so the rule of the confirmed line names the class.

Each finding is a defect. The fix brings the code back to a current decision, so this task has no new ADR. Each fix gets a guard test, except finding 82. Finding 82 gets a step in the visual check.

Operator choices (2026-12-03, from the triage of the findings):

- Finding 70: a relay request that stops at the deadline before EOSE is a failed source. The other options of the finding (a faster relay, a longer limit) stay open.
- Finding 87: the track menu says "Same as the release" and "Support links of this track".

Choices of the main session (recorded as open for the operator, the recommended option):

- Finding 78: the picture of a new person gets the source line of its credit. The sheet "Check: {name}" does not get picture choices in this task. That is a design change and stays open.
- Finding 86: the head of a feed with a done delete says "Deleted from its file host" in place of "Read-only". The release checklist keeps its six rows (ADR 0275), but no row has a check mark, and one line says "The feed file is deleted. Put the file back to check this release."
- Finding 92: after the discard of a Catalog change set, Studio stays on the open page when the feed of the page still exists, else it opens Overview.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Relay request with a deadline | extend | crates/core/src/connector/relay.rs | `fetch_until` gives the events. Add the reason of the end: EOSE, deadline or closed. |
| Name search sources | extend | crates/core/src/profiles.rs | `name_sources` names a failed source. A deadline before EOSE also fails. |
| Make a person | extend | crates/core/src/people.rs | `make_person` stores a website with its source. Do the same for the picture. |
| Test SSH server | extend | crates/core/src/testing/sshd.rs | `spawn` waits for the port. Wait for an SSH banner, and keep the log for a failure. |
| Pending keys of a person | extend | crates/api/ui/people.js | `pendingKeys` counts `href` and `website` for one remove. |
| Value group of a person | extend | crates/api/ui/peoplepages.js | `PersonFields.valueGroup` marks only the rows that stay. |
| Track support links | extend | crates/api/ui/credits.js | `withTrackFundings` copies the release links. Start one open entry when there is none. |
| Search result rows | reuse | crates/api/ui/pickers.js | `SearchResults` shows the cover and the artist of each hit. |
| Playlist picker | extend | crates/api/ui/editor.js | `PlaylistPickerSheet` uses its own `feedRow`. Use `SearchResults`. |
| Read-only test | extend | crates/api/ui/shell.js | `isReadOnly` and `reviewHost` give the state of a page. Add the state of a done delete. |
| Release checklist | extend | crates/api/ui/feedcheck.js | `releaseChecklist` gives the six rows. |
| Discard target | extend | crates/api/ui/people.js | `afterDiscard` has no case for a Catalog change set. |
| Write notice | extend | crates/api/ui/app.js | `OutsideNotices` keeps the space of the notice (task 269). |
| Write notice states | reuse | crates/api/ui/outsidecheck.js | `writeNotice` gives the state. |

## Packet 279a: The Core Fixes (Findings 70 And 78, The SFTP Test)

Files: `crates/core/src/connector/relay.rs`, `crates/core/src/profiles.rs`, `crates/core/src/people.rs` (only `make_person` and its tests), `crates/core/src/testing/sshd.rs`, `crates/core/src/connector/sftp.rs` (only the test helper `suite_check`), `crates/api/src/tests.rs` (only a new test near `a_source_that_does_not_answer_gives_the_other_results_and_is_named`).

1. `fetch_until` gives the events and the reason of the end: EOSE, deadline, or closed connection. A caller that uses only the events keeps its behavior (`newest_metadata` keeps the events it got).
2. `name_sources` adds "relay" to the failed list when the request ended before EOSE. It keeps each event that it got.
3. `make_person` stores the picture of a credit with the source of that credit, as it does for the website.
4. `TestSshd` is ready only when the port sends the SSH banner line `SSH-2.0-`. When a suite connection fails, the test failure message gives the sshd log and the exit status of the child.
5. Tests:
   - A relay test with the test relay: no EOSE before the deadline gives the reason "deadline", with the events that came. A relay that sends EOSE gives "EOSE".
   - An API test: a name search with a test relay that sends no EOSE gives "relay" in the failed list.
   - A core test: `make_person` with a credit picture stores the source of the credit.
   - Each failure message names the finding and the fix, for example "UI finding 70: a relay request that ends at the deadline before EOSE is a failed source. Give the reason Deadline from fetch_until."

## Packet 279b: One Remove Is One Change (Finding 74)

Files: `crates/api/ui/people.js` (only `pendingKeys`, `removePersonValue` and their helpers), `crates/api/ui/peoplepages.js` (only `PersonFields.valueGroup`), `crates/api/ui-tests/people.test.mjs`.

1. The count of the top bar counts one change for one action of the person. The remove of the default website changes the default as a part of the remove, and the count is 1. The save payload keeps the two changed values.
2. The heading of a group gets the change mark when its saved entries and its current entries differ, also when the group has no entry left ([ADR 0280](../adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) item 13). Use the mark of the existing changed rows.
3. Tests: the remove of the only website (count 1, the group is marked), the remove of the default with one more website (count 1), and **Make Default** with no remove (count 1). Each failure message names ADR 0280 item 13 or finding 74 and the fix.

## Packet 279c: Track Support Links And Recommend Music (Findings 87 And 89)

Files: `crates/api/ui/credits.js`, `crates/api/ui/editor.js` (only `useTrackFundings`, the support links menu near line 4347 and `PlaylistPickerSheet`), `crates/api/ui/pickers.js` (only `SearchResults`, if it needs an option), `crates/api/ui-tests/credits.test.mjs`, a new `crates/api/ui-tests/searchresults.test.mjs`.

1. When the person selects the track support links and the release has none, the track gets one open empty support link, as `useTrackCredits` gives an open empty credit. Put the start list in a model function of `credits.js`.
2. The menu options say "Same as the release" and "Support links of this track".
3. `PlaylistPickerSheet` shows the hits of Music Index with `SearchResults`, for "Recommend music" and for the add of tracks. Each row shows the cover and the artist. The stored pick keeps its present fields only.
4. Tests:
   - A Node test: the start list of the track support links with a release that has no support links gives one open entry, and `usesAlbumFundings` gives false for it.
   - A source test in `searchresults.test.mjs`: each UI module that renders the hits of a Music Index search uses `SearchResults` ([ADR 0123](../adr/0123-one-type-of-value-has-one-picker.md)). `FindForm` in `peoplepages.js` uses `LookupRow`, and it is the one named exception until the ADR of findings 93 to 96. The failure message names ADR 0123 and says "Render the hits with SearchResults from pickers.js."

## Packet 279d: The State Of A Page After A Delete And After A Discard (Findings 86 And 92)

Start this packet after packets 279b and 279c are committed, because it changes `editor.js` and `people.js`.

Files: `crates/api/ui/shell.js`, `crates/api/ui/editor.js` (only `ReviewSheet` and `DraftToolbar`), `crates/api/ui/app.js` (only the page head, `EditableFeed`, `ChangeSetPage.discard` and `App.load`), `crates/api/ui/feedcheck.js` (only `releaseChecklist`), `crates/api/ui/people.js` (only `afterDiscard`), the Node tests of these modules, and a new `crates/api/ui-tests/pagestate.test.mjs`.

1. A model function `pageState(feed, draft)` in `shell.js` gives one state of the page: `never_written`, `written`, `read_only`, `retiring` or `deleted`. The feed row gives `host_deleted` for a done delete. The page head, Review, the release checklist and the Review button read this state.
2. A `deleted` page:
   - The head says "Deleted from its file host" in place of "Read-only".
   - Review does not show the line "The draft is the same as the hosted file.", and it does not show the file host panel. It says "The feed file is deleted from its file host." and offers **Put the File Back** with the action of the notice (`restoreDeletedFile`) ([ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) items 123, 124 and 127).
   - The release checklist keeps its six rows with no check mark, and the line "The feed file is deleted. Put the file back to check this release."
   - The Review button follows the rule of each other page: it is on only when the draft has an edit. Find first why it was on after the delete, and report the cause.
3. After the discard of a Catalog change set, `afterDiscard` gives the open page when its feed still exists, else Overview. It never gives People for a set with no person.
4. `App.load` takes only the answer of its last request. An earlier answer that comes later does not replace the list. Put the request order rule in a model module with a Node test.
5. Tests in `pagestate.test.mjs`: a table with one row for each state and each value that the page reads (head words, Review mode, checklist mode, Review button). Include the page after the discard of a new page and after the discard of a Catalog change set. Each failure message names the finding and the ADR item, and the fix.

## Packet 279e: The Write Notice Keeps One Height (Finding 82)

Start this packet after packet 279d is committed, because it changes `app.js`.

Files: `crates/api/ui/app.js` (only `OutsideNotices`), `crates/api/ui/styles.css` (only the rules of the write notice).

1. The line "Music Index has your write of {time}." gets the check icon and the success color of the step "Sent".
2. The box keeps one height for the states waiting, no reply and confirmed. The confirmed content is centered in the box, so the box has no empty band below **Dismiss**.
3. This packet has no CI test. The main session checks it with `tools/drive-ui.mjs`.

## Constraints

- No feed rule in the UI (ADR 0065). The UI reads `host_deleted` and the states from the API. It calculates no feed rule.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that this task and its ADRs do not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 279a: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests. The SFTP suite passes five runs in sequence: `for i in 1 2 3 4 5; do cargo test -p studio-core connector::sftp || break; done`.
- Packets 279b to 279d: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px. They are open until that check runs.

- Packet 279b: the tab **Profile** of a person with one website, after **Remove**: the group "Websites" has the mark, and the top bar says "1 change not saved".
- Packet 279c: "Recommend music" with a search shows covers and artists. The track menu "Support links" stays on "Support links of this track" and shows an open entry.
- Packet 279d: a deleted feed shows the head words, Review with **Put the File Back**, and the checklist line.
- Packet 279e: the write notice has the same height before and after the confirmation, with the check icon.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-279-defects-of-the-rc35-check.md` (this file), the packet named in the note of the run
- The findings named by the packet in `docs/reviews/2026-11-23-ui-findings.md`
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
