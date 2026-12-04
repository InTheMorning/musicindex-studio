# Studio v1 Task 280: The People Findings Of The rc.35 Check

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 66 to 69, 72 and 73.
Decision: [ADR 0294](../adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md). Each item number below is an item of ADR 0294.

Status: done. Packets 280a to 280d are done, and the visual check passed on 2026-12-03.

- Visual check: the main session walked the page of "Elijah Lied" in a copy of the TJ walk data, in Dark at 1280 px and in Light at 1280 px and 390 px. The sheet check of "Link {name} to a page" and "Correct the Feeds" gave no finding at 390 px and 761 px. At 390 px the tabs are a select menu, so the walk did not open the tab **Credits** there. The menu "Usual role" is a select of the system, and the walk at 1280 px read its groups: "In your feeds: Host" first.
- The walk found that the row "Check your feeds" opened no page. The cause was the field `tab` of the row in packet 280b. The main session corrected it in `profileRows` and in the row of the tab **Profile**, and the Node test of `profileRows` asks for `tab: 'check'`.
- The walk also found finding 98 of the UI findings: the row gives "7 feeds need a correction" with the count "0 feeds". This is not a defect of task 280, and it stays open.

- Packet 280a: the first version matched only the role, so an "Editor" credit of the group Writing also gave the pair of Video Post-Production. The main session changed `credit_roles` to use `person_credits` and the group of the credit. A credit with no group gives each group of its role.
- Packet 280b: the first version copied the filter of `linkChoices` and dropped a page with no role (ADR 0132 item 6). The main session made `personPageLinkModel` use `linkChoices`. It also put the search field first in the search mode (ADR 0163 item 13), and it removed `findPersonPageModel`, because no group of its own pages stayed.
- Packet 280c: the first version of `possible_corrections` had its own copy of the credit rules. The main session changed it to call `correct_credit`, the function of the write, on a copy of each credit, with the role of `usual_role_and_group`. The rows of the changes now count only the selected feeds (item 15), and the unused `placeRows` is removed.

The packets change shared files. Run them in this sequence, and start each packet only after the packet before it is committed: 280a, 280b, 280c, 280d. Packets 280a and 280b change different files, so they can run at the same time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Profile rows | extend | crates/api/ui/people.js | `profileRows` gives the rows of the tab Profile. Keep only `checkRow`. |
| Link sheet model | extend | crates/api/ui/people.js | `findPersonPageModel` and `linkChoices` give the pages. Add the group of item 4. |
| Link sheet | extend | crates/api/ui/peoplepages.js | `FindSheet` and `FindForm` render the sheet and the fold. |
| Confirmation | extend | crates/api/ui/confirms.js | `CONFIRMS` holds each confirmation. Add the confirmation of item 9. |
| Confirmation host | reuse | crates/api/ui/app.js | `askConfirm` opens a confirmation above an open sheet. |
| Nostr sheet | extend | crates/api/ui/editor.js | `NostrSheet` starts with an empty query. Add a start query and a search at the start. |
| Credit roles | extend | crates/core/src/people.rs | `uses` and `credit_name_uses` give roles for each place. Add the roles of the person in the sequence of the role list. |
| Person JSON | extend | crates/api/src/people.rs | `person_json` gives the person. Add `credit_roles`. |
| Role menu | extend | crates/api/ui/roles.js | `roleOptions` gives the groups. Add a first group. |
| Role menu control | extend | crates/api/ui/app.js | `RoleMenu` renders `roleOptions`. |
| Correction operation | extend | crates/core/src/change_set.rs | `PersonOperation::Correct` has one `details` choice. Split it into `picture` and `website`. |
| Possible changes | extend | crates/core/src/change_set.rs | `apply` and `correct_credit` apply each kind. A new function gives each possible kind and its places with no write. |
| Correction routes | extend | crates/api/src/people.rs | `preview_changes`, `make_changes` and `correct_drafts` send the correction. Add a route for the possible changes. |
| Correction sheet model | extend | crates/api/ui/people.js | `correctOptions`, `correctStart`, `correctBody` and `correctRows` make the sheet. |
| Correction sheet | extend | crates/api/ui/peoplepages.js | `CorrectSheet` and `CorrectForm` render the sheet. |

## Packet 280a: The Roles Of A Person (Items 10 To 12, Core And API)

Files: `crates/core/src/people.rs` (only a new function for `credit_roles` and its tests), `crates/api/src/people.rs` (only `person_json`), `crates/api/src/tests.rs`.

1. The core gives `credit_roles` of a person: each pair `{ group, role }` of the role list that a credit of the person has in the feeds of the collection. Each pair is there one time, with no difference of case. The pairs are in the sequence of `roles::groups()`. A role that is not in the list is not in the result (item 11).
2. `person_json` gives `credit_roles`.
3. Tests: a core test with two feeds, a role in two credits, "Editor" in two groups and a role that is not in the list. An API test of `credit_roles` in `GET /people/{id}`. Each failure message names ADR 0294 with its item and the fix.

## Packet 280b: The Tab Profile, The Link Sheet And The Key Search (Items 1 To 9a, 13 And 14)

Files: `crates/api/ui/people.js` (only `profileRows`, `findPersonPageModel`, `linkChoices` and new model functions near them), `crates/api/ui/peoplepages.js` (only `PersonPage` for the add row, the sheet mount and the `NostrSheet` call, and `FindSheet` and `FindForm`), `crates/api/ui/confirms.js`, `crates/api/ui/editor.js` (only `NostrSheet`), `crates/api/ui-tests/people.test.mjs`, `crates/api/ui-tests/confirms.test.mjs`, `tools/sheets.json` when a new sheet name needs an entry.

1. `profileRows` gives only the row "Check your feeds" (items 1 and 2).
2. The add row reads **Link to Their Artist or Label Page**. It opens the sheet "Link {name} to a page". **Find on Music Index** at the head keeps its sheet and title (item 3). Give the sheet one mode value for each entry point.
3. A model function gives the group "Pages with this name" (item 4) and the other pages for the fold "Other pages in your collection (N)" (item 6). The fold starts closed. With no page in the group, the text of item 5 shows. **Find on Music Index** below the fold opens the search in the same sheet (item 7).
4. A page from the group links at once (item 8). A page from the fold opens the confirmation of item 9 through `askConfirm` with a new entry of `CONFIRMS`. **Cancel** keeps the sheet open. The two entry points use the same group, fold and confirmation (item 9a).
5. `NostrSheet` gets an optional start query. With a start query, it searches when it opens, and again at each new open. The person page gives the name of the person (item 13). The other callers give no start query and keep an empty field (item 14).
6. Tests: the model of the tab Profile, the group and the fold with a page that has the nickname and a page that has a credit name of the person, the confirmation entry, and the start query in a model function. Each failure message names ADR 0294 with its item and the fix. The main session checks the search at the start in the browser.

## Packet 280c: The Correction Sheet (Items 15 To 21, Core, API And UI)

Start after packet 280b is committed. This packet changes the request contract of the correction and each of its callers in one change, so that no commit has a caller of the old contract.

Files: `crates/core/src/change_set.rs` (only `PersonOperation::Correct`, `correct_snapshot`, `person_operation`, `correct_credit`, `correct_block` and a new function for the possible changes), `crates/core/src/people.rs` (only the functions that the possible changes need), `crates/core/tests/change_set.rs`, `crates/api/src/people.rs` (only `preview_changes`, `make_changes`, `correct_drafts` and a new route handler for the possible changes), `crates/api/src/lib.rs` (only the new route), `crates/api/src/tests.rs`, `crates/api/ui/people.js` (only the functions of the correction: `CORRECT_EMPTY`, `correctAvailable`, `correctStart`, `correctOptions`, `correctBody`, `correctAnySelected`, `CORRECTED_BY`, `correctFindingLines`, `correctRows`), `crates/api/ui/peoplepages.js` (only `CorrectSheet` and `CorrectForm`), `crates/api/ui-tests/people.test.mjs`.

1. `PersonOperation::Correct` replaces `details` with `picture` and `website`. Each one changes only its own value of each credit. Change each caller in this packet: `correctBody`, the preview, the change set and `correct_drafts`, and the API test that sends `details`.
2. A new core function and route give the possible changes of item 15a: for each feed of the sheet, each kind (`key`, `payment`, `picture`, `website`, `role`, `other_payees`) that can change there, with its places. A place is `{ kind: "channel" }`, `{ kind: "item", number, title }` or `{ kind: "live_item", title }`. The number is the position of the item in the feed, from 1. The function takes the selected key, and it does not depend on the other selections.
3. The sheet asks for the possible changes when it opens and after a change of the menu "Key". A row shows only when a selected feed has a place for its kind (item 15). Remove `correctAvailable` when no caller stays.
4. The changes "Picture" and "Website" replace "Picture and information address" (item 16). The lines are the texts of item 17. The key warning stays (item 18).
5. Each feed row has one line for each place of a selected kind, with the words of item 19.
6. With no change for any selected feed, the sheet says "Each selected feed is correct." and the primary button is disabled (item 21).
7. Tests: a core test for each kind and each place kind, a core test that a correction with only `picture` changes no website and the reverse, an API test of the new route, and Node tests of the rows, the lines and the empty sheet. Each failure message names ADR 0294 with its item and the fix.

## Packet 280d: The Role Menu (Items 10 To 12, UI)

Start after packets 280a and 280c are committed.

Files: `crates/api/ui/roles.js`, `crates/api/ui/app.js` (only `RoleMenu`), `crates/api/ui/peoplepages.js` (only `PersonPage` where it passes values to `PersonFields`, and `PersonFields` for the usual role), `crates/api/ui/people.js` (only `savedValues` or the function that makes the values of the page, to keep `credit_roles`), `crates/api/ui-tests/roles.test.mjs`, `crates/api/ui-tests/people.test.mjs`.

1. `roleOptions` takes an optional list of pairs and gives the group "In your feeds" first. Each choice uses the existing value form `group|role`. A role that is in two groups of the list shows "{role} ({group})" in this group (item 11). With an empty list, there is no such group (item 12).
2. Only the menu "Usual role" of a person gives the list, from `credit_roles`.
3. Tests: the groups with and without a list, "Editor" in two groups, and a selection from the first group that gives the same value as the same pair in its own group. Each failure message names ADR 0294 with its item and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the roles of the person and the places of a correction. The UI makes the words only.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1). A confirmation is a sheet of Studio (R-CONFIRM-1).
- Each text names the person in neutral words, for example "their".
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0294 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packet 280a: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packet 280c: the commands of packet 280a and the Node tests pass with the new tests.
- Packets 280b and 280d: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark, and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 280b: the tab **Profile** with only "Check your feeds" below the keys. The sheet "Link {name} to a page" with the closed fold, and the confirmation after a page from the fold. "Find a Nostr profile" with the name and its results.
- Packet 280c: the sheet "Correct the Feeds" with no row "Role" when each credit has a role, and with the track lines.
- Packet 280d: the menu "Usual role" with "In your feeds" first.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-280-the-people-findings-of-the-rc35-check.md` (this file), the packet named in the note of the run
- `docs/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md`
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
