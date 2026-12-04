# Studio v1 Task 283: A Changed Field Has An Undo Button

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), finding 71.
Decision: [ADR 0301](../adr/0301-a-changed-field-has-an-undo-button.md) and musicindex ADR 0113 (`../musicindex/docs/adr/0113-the-mark-of-a-changed-field-is-an-undo-button.md`, R-UNDO-1 to R-UNDO-3). Each item number below is an item of ADR 0301.

Status: done. Each packet is done: a changed field has the Undo button, and an entry, a list and each tab of a feed, a track, a person and Settings show the count. The walks of 2026-12-04 checked the Undo button and the focus in Settings, on a person page (the name and the usual role) and on a credit role of the editor, and the counts of the feed tabs at 1280 px and 390 px, in Light and in Dark.

- Main session choice (2026-12-04): the Undo button of the usual role of a person goes into the field of the role menu, through the `mark` value of `RoleMenu`, as in the editor.
- Correction (2026-12-04): a role change of a credit changes the role and the group in the core, and the role menu has one Undo button that puts back both. The orchestrator read musicindex ADR 0113 R-UNDO-2 item 1 as a count of the fields with an Undo button. Thus `countedPlaces` in `changemark.js` counts the group of a credit as its role, and one change of the menu counts 1.

The packets change shared files. Run them in this sequence: 283a, 283b and 283c. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Changed places | reuse | crates/core/src/review.rs | `changed_places` gives the paths of the changed places of a draft against its source. |
| Draft put back | new | crates/core/src/review.rs | Searched `crates/core/src/review.rs`, `crates/core/src/pipeline.rs` and `crates/core/src/merge.rs`: no function puts back one place from the source. `merge` applies the fields of a hosted file to a draft and can give the field helpers. Write one function next to `changed_places`. |
| Draft route | extend | crates/api/src/routes.rs | The draft answer near line 4966 gives `changed_places`. Add a route that puts back one place and gives the same answer. |
| Draft save | reuse | crates/api/ui/draft.js | The draft owner saves each edit and records it in the undo history. |
| Change mark | extend | crates/api/ui/editor.js | `ChangedMark` and `ChangedHeading` render the pencil. Replace them with the Undo button and the count. |
| Changed place helpers | extend | crates/api/ui/editor.js | `isChangedField`, `isChangedEntry` and `isChangedList` read `changedPlaces`. Add a count. |
| Tab labels | extend | crates/api/ui/editor.js | The page tabs show a pencil for a tab with a changed place (ADR 0277 item 80). |
| Person page | extend | crates/api/ui/peoplepages.js | The pending controls and their marks. |
| Settings | extend | crates/api/ui/app.js | `SettingsPencil`, its tabs and its fields. |
| Mark style | extend | crates/api/ui/styles.css | `.changed-label` and the pending rules near line 408. |
| Icons | extend | crates/api/ui/app.js | The icon table near line 2249 holds `pencil`. Add the return arrow if no icon has it. |

## Packet 283a: The Put Back Of One Place (Items 2 To 5, Core And API)

Files: `crates/core/src/review.rs` (only a new function next to `changed_places` and its tests), `crates/core/tests/` (a new test or the file of the review tests), `crates/api/src/routes.rs` (only the draft routes), `crates/api/src/lib.rs` (only the new route), `crates/api/src/tests.rs`.

1. A core function takes the source feed, the draft feed and one place of `changed_places`, and gives the draft with the value of that place from the source. A place that the source does not have is removed from the draft. No other place changes (item 3).
2. A route, for example `POST /feeds/{id}/draft/put-back` with `{ revision, place }`, saves the result as one draft edit and gives the draft answer with `changed_places` (item 4).
3. Tests: a core test for a field of the channel, of an item and of a live item, a list field (item 5), and a place that the source does not have. Each test also examines that `changed_places` no longer has the place, and that no other place changed. An API test of the route with a stale revision. Each failure message names ADR 0301 with its item and the fix.

## Packet 283b: The Button And The Counts In The Editor (Items 1, 6 To 8 And 11)

Start after packet 283a is committed.

Files: `crates/api/ui/editor.js`, `crates/api/ui/draft.js` (only a function for the put back), `crates/api/ui/app.js` (only the icon table), `crates/api/ui/styles.css` (only the rules of the mark), `crates/api/ui/changemark.js` (a new model module with no Preact), `crates/api/src/ui.rs` (only the entry of `changemark.js` in the list of UI modules), `crates/api/ui-tests/changemark.test.mjs`, `crates/api/ui-tests/searchresults.test.mjs` is a pattern for the source test.

1. A model module gives the button of R-UNDO-1: the accessible name "Not saved. Undo", the description with the field label, and the count text and the accessible name of R-UNDO-2 for a tab, an entry and a list.
2. A changed field shows the button after the field. A click, Enter or Space calls the route of packet 283a through the draft owner, so that the bar **Undo** and **Redo** hold it. After the put back, the focus goes to the field (R-UNDO-1 item 6).
3. A changed entry, a changed list and a changed tab show the count, with no button (items 6 and 7).
4. A source test: no module renders the pencil icon with the name "Not saved".
5. Tests: the model of the button and of the counts. Each failure message names ADR 0301 or musicindex ADR 0113 with its item and the fix.

## Packet 283d: The Counts Of The Tabs Of A Feed Page (Item 7)

Done (2026-12-04, main session). `FEED_TAB_FIELDS` in `pages.js` maps each top-level field of the model to the tab that edits it, and `feedTabChangeCounts` gives the count of each tab. A field that is not in the map, or whose tab the page does not have, counts on the first tab. The tab "Files" edits no field of the model, so it has no count.

- Main session choice (2026-12-04): the map follows the pages of `editor.js`. `values` is on "Value Routes". `persons`, `fundings`, `license` and `podroll` are on "Credits". `live_items` is on "Live Shows". `remote_items` is on "Tracks" of a playlist. The language, the keywords, the owner, the lock, OP3 and the two editors are on "Settings".
- Correction (2026-12-04): packet 283c changed `PageTabs` to read a count. The tabs of a person page and of a track page then lost their mark. A person tab now gives `pendingTabCount`, and a track tab gives its count, so that the accessible name says the count.

## Packet 283c: The Person Page And Settings (Items 9 And 10)

Start after packet 283b is committed.

Files: `crates/api/ui/peoplepages.js` (only the pending marks), `crates/api/ui/people.js` (only the pending model functions), `crates/api/ui/app.js` (only `SettingsPencil`, the Settings tabs and fields), `crates/api/ui-tests/people.test.mjs`, `crates/api/ui-tests/settings.test.mjs` if it exists.

1. A control of the person page with a pending change shows the button. The button puts back the saved value of the person in the page and sends no request (item 9).
2. A field of Settings with a pending change shows the button, and a tab of Settings shows the count (items 7 and 10). Replace `SettingsPencil`.
3. Tests: the put back of one pending control of a person and of one setting. Each failure message names ADR 0301 with its item and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core puts back the value of a place. The UI counts the places that the core gives.
- No confirmation for the button (R-UNDO-1 item 3).
- The pencil that edits a value stays (item 11). The Catalog mark of ADR 0259 item 15 does not change (item 12).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0301 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 283a: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packets 283b and 283c: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark. They are open until that check runs.

- Packet 283b: a release page with two changed fields in one tab, the tab "(2)" and the two buttons, then one put back with the tab "(1)" and the focus in the field. A credit list with a new credit and the count in its heading.
- Packet 283c: the person page and Settings with a pending change and its button.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-283-a-changed-field-has-an-undo-button.md` (this file), the packet named in the note of the run
- `docs/adr/0301-a-changed-field-has-an-undo-button.md`
- `../musicindex/docs/adr/0113-the-mark-of-a-changed-field-is-an-undo-button.md`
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
