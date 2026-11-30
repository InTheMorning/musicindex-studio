# Studio v1 Task 267: A Credit Name Is A Name, And Review Fills The People Values

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0279](../adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 21, 22, 24 and 25.

Status: done. The packets 267a, 267b and 267c are complete, with their screenshot checks. The human check passed on 2026-11-29. Review filled the default website of DuhLaurien into 2 empty credits. It also filled the default website of HeyCitizen into the empty Link of the publisher feed. Findings 27, 28, 31 and 35 of the UI findings are defects of 267c. Commit `64c35e0` corrects findings 31 and 35. ADR 0280 and task 268 decide and correct findings 27 and 28.

- 267a: done (2026-11-29). The main session added `normal` to `SuggestedCredit`, because the sheet "Check: {name}" did not show "Already in". It put back the causes `SameName` and `SameCreditName` in the test of `more_items`, and it corrected the fold hint and the user guide. A walk with the real data of an old schema ran migrations 54 to 56. The website went into "Websites", and the name row showed "The Doerfels" with "11 feeds · 116 credits". The sheet "Edit a Credit Name" has "Name" and "Nostr key" only, at 1280 px and 390 px, in the two themes. `$edges()` is empty, and the fit at 390 px and 761 px gives no finding.
- 267b: done (2026-11-29).
    - The main session moved the blur code of `editor.js` and `peoplepages.js` into one function `repairOnBlur` in `app.js`.
    - It also changed some helpers, so that they send the Undo field to the draft. These are the helpers of the publisher page, the support links, the license, the credits and the content links. Before this change, a repair that came while the focus stayed in the field went into the step of the typed text.
    - A walk on the field "Website" of a publisher page gave `https://homegrownhits.xyz` after the focus left `homegrownhits.xyz`. One Undo gave `homegrownhits.xyz`, and a second Undo gave the old address.
    - On the page of a person, the field "Website address" of **Add a Website** gave the same repair. The screenshots are at 1280 px and 390 px, in the two themes. That field holds a value before **Add**, and thus it has no Undo step.
    - `$edges()` is empty. With the page at its top, the page of a person gives no fit finding.
    - The publisher page gives word breaks in the addresses of "Linked releases" at 390 px and 761 px. This packet does not change that list. The defect is finding 26 of the UI findings.
- 267c: done (2026-11-29).
    - ChatGPT wrote the core fill, the routes, the panel and the line match. The main session moved the merge of the fill answers into `mergeAddedAnswer` in `feedcheck.js`, because the code was a copy in `app.js` and `editor.js`.
    - The main session replaced the line match of `DiffView`. The old match read the lines again for each value, and a credit before the `<guid>` of its item got no mark. `linePlaces` in `review.js` now gives the place of each line in one pass.
    - The default view "Simplified" showed no mark. `fieldRows` now gives `added` for a row and a summary that set a filled value.
    - An independent review (gpt-6-astra) found five defects, and the main session corrected each one. **Leave Them Out** found a credit only by its name, so it also removed the same value from a second credit with that name. Now each `Filled` value has the `index` of its credit. **Leave Them Out** also changed `href=""` to no attribute. Now it puts back the `previous` value, and a core test compares the bytes with the source (ADR 0012).
    - The credits of a live item got no fill. Now `credit_lists` gives the credits of the channel, of each item and of each live item. The listener of an unlock read an old `leftOut`. Now `leftOut` is a ref. A failed fill stopped the review. Now the review shows the draft as it is.
    - The wait timer of a review reads only the diff again, as before. The fill runs when the review opens and after each action.
    - A walk opened Review on "Bloodshot Lies - The Album" with The Doerfels in People. The panel "Added from People" said "The Doerfels: 21 credits in 1 feed". Each of the 21 key changes had the line "Added from People", at 1280 px and 390 px, in the two themes.
    - After **Leave Them Out**, the panel and the marks went away, and the top bar said "No changes". The panel of ADR 0245 item 11 then offered the People values. `$edges()` is empty, and the fit at 390 px and 761 px gives no finding.
- Technical choice (main session): the helper `field` of a live item does not send the Undo field. When the focus leaves the field, the repair is a separate step, because the focused field is a different field.

- Technical choice (main session): a credit name loses its column `href`. `Identity::of` gives `Npub` or `Name`, and it has no `NameHref`. Thus the suggestions also ignore the website of a credit (ADR 0279 item 1 and the first consequence).
- Technical choice (main session): the UI has no copy of the short address rule (ADR 0065). The field asks the core through a new API route when the focus leaves it (packet 267b).
- Technical choice (main session): the fill is in `change_set.rs`, near `correct_drafts`, because the module `people` writes no feed (ADR 0278 item 1). The fill changes the drafts directly, as `correct_drafts` does (ADR 0245, the note "Revised").
- Technical choice (main session): **Leave Them Out** sends back the list of filled values that the fill gave. The core removes a value only when the draft still has that value at that place. The UI keeps the IDs of the persons that the user left out until the review closes.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Identity of a credit | extend | crates/core/src/people.rs | `Identity::of` and `Identity::key` lose `NameHref` (267a). |
| Credit name match | extend | crates/core/src/people.rs | `credit_name_matches`, `uses`, `credit_name_uses` and `person_credits` match by the normal name or a key (267a). |
| Operation match | extend | crates/core/src/change_set.rs | `CreditMatch::matches` uses the identity with no `href` (267a). |
| Credit name insert | extend | crates/core/src/people.rs | `insert_credit_name`, `add_credit_name`, `change_credit_name`, `make_person` and `add_to_person` take no `href` (267a). |
| Linked credit name | extend | crates/core/src/change_set.rs | `link_credit_name` gives no `href` (267a, ADR 0276 item 7). |
| Migration list | extend | crates/core/src/collection.rs | `MIGRATIONS` gets migration 56 with a Rust step, as migration 54 has `migrate_credit_name_keys` (267a). |
| Person values | reuse | crates/core/src/people.rs | Migration 56 writes rows of `person_values` with `kind = 'website'`. Do not call `add_person_value`, because it fills an empty default. |
| Credit name sheet | extend | crates/api/ui/people.js | `LINK_FORMS['credit-names']`, `creditNameEdit`, `creditNameRows` and `sameCreditName` lose `href` (267a). |
| Short address repair | reuse | crates/core/src/feed/links.rs | `short_address_repair` is the one rule for 267b. |
| API routes | extend | crates/api/src/lib.rs | A route for the repair (267b) and two routes for the fill (267c). |
| Address field | extend | crates/api/ui/editor.js | `TextField` gets the repair when the focus leaves an address field (267b). |
| Person fields | extend | crates/api/ui/peoplepages.js | `PersonFields` gets the same repair and loses the button **Add https://** (267b). |
| Undo history | reuse | crates/api/ui/undohistory.js | `record` with the field `null` starts a step, so Undo puts back the typed text (267b). |
| Draft change | reuse | crates/core/src/pipeline.rs | `edit_draft` changes each draft for the fill (267c). |
| Review findings | extend | crates/core/src/people.rs | `credit_findings` gives no website difference for a website in `person.websites` (267c, ADR 0279 item 8). |
| Review panels | extend | crates/api/ui/feedcheck.js | `peoplePanelView` stays. A new view function gives the panel "Added from People" (267c). |
| Review sheets | extend | crates/api/ui/peoplepages.js | `useReviewFindings` and `ReviewPanels` show the fill panel. `ReviewSheet` in `editor.js` and `ChangeSetPage` in `app.js` call the fill before the diff (267c). |

## Constraints (each packet)

- No feed rule in the UI (ADR 0065). The core decides each match, each fill and each repair. The UI shows the result and sends the selections of the user.
- No write without a reviewed diff (ADR 0007). The fill changes only drafts.
- The module `people` writes no feed (ADR 0278 item 1).
- Do not make a changed copy of a function. Extend it.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites the item of ADR 0279.
- A test message names the owner and the fix, for example: `ADR 0279 item 1: a credit with the name of a credit name is a credit of the person. Remove href from credit_name_matches.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy.
- Delete each test that asserts a rule that ADR 0279 removes, in the same packet. Change each test that the new rule changes.
- Run `timeout 1500 tools/gate.sh` at the end of the packet. It must pass.
- Do not commit. Leave the change in the working tree and report it. Report each test that you deleted or changed, and why.

## Packet 267a: The Match And Migration 56 (ADR 0279 Items 1 To 4)

1. `Identity::of(name, npub)` gives `Npub` when the key is not empty, else `Name` with the normal name. Remove `NameHref` and its key form `href:`. Change each caller.
2. A credit of a feed is a credit of the person in two conditions. Its normal name is the normal name of the person or of a credit name. Or its key is in the key list of the person. `credit_name_matches` compares only the normal name. `uses`, `credit_name_uses`, `person_credits` and `CreditMatch::matches` use this rule.
3. `CreditName` has no `href`. The API gives no `href` for a credit name. `add_credit_name`, `change_credit_name`, `insert_credit_name`, `make_person`, `add_to_person` and `link_credit_name` take no `href`.
4. Migration 56 has a Rust step `migrate_credit_name_websites(tx)` in `people.rs`, then SQL:
    - For each credit name with an `href` that is not empty, add a row to `person_values` with `kind = 'website'`, the next `position` of that person and no source. Skip an address that the person already has (`INSERT OR IGNORE`). Do not change `people.href`.
    - Set `identity` of each credit name to the new key of item 1. When two credit names of one person get the same identity, keep the row with the lowest `id` and delete the other.
    - The `identity` column is unique. When two credit names of two different persons get the same identity, keep the row with the lowest `id` and delete the other row. The two persons stay. The first bullet already put the address of the deleted row into the websites of its person. A core test examines this case.
    - Then `ALTER TABLE person_credit_names DROP COLUMN href`.
    - Clear the person undo snapshots if they hold the old columns, as migration 54 does.
5. UI: the sheets "Add a Credit Name" and "Edit a Credit Name" have the fields "Name" and "Nostr key" only. A name row of "Credited as" has the name as its title, with no website. `sameCreditName` compares the normal form of the name only. Take the normal form from the API (for example a field `normal` on each credit name and each item), not from a UI copy of `normal_name`. If the API has no such field, add it in the core.
6. Change the export of the people and the account archive code only if it reads `href` of a credit name.

Mechanical acceptance criteria (267a):

- A core test: a credit with the name of a credit name and a different `href` is a credit of the person, and "Used in" counts it (items 1 and 11 of ADR 0276 as ADR 0279 changes them).
- A core test of migration 56: an `href` of a credit name goes into the websites of its person, the default does not change, and two credit names of one person with one normal name become one row.
- The schema version test gives 56.
- A Node test: the name row title is the name. The credit name sheet has no field `href`.

## Packet 267b: `https://` In The Field (ADR 0279 Items 13 And 14)

1. Add `POST /api/v1/address/repair` with the body `{ "text": "..." }`. The answer is `{ "repair": "https://..." }` from `short_address_repair`, or `{ "repair": null }`. The route needs no vault. It uses the same access rules as the other `/api/v1/` routes, on the desktop and on the server.
2. A model function in a UI model module (ADR 0042), for example `addressAfterBlur(current, sent, answer)`. It gives the new text when the answer has a repair and the field still holds the sent text. Else it gives `null`.
3. Each address field calls the route when the focus leaves it and the text is not empty. The address fields are each `TextField` with `type="url"` in `editor.js` and the picture and website fields of `PersonFields`. A new value goes in as a separate Undo step: call `history.record` with the field `null`, so one Undo puts back the typed text (ADR 0227).
4. Remove the button **Add https://** from `PersonFields`. Remove `ADDRESS_REPAIR_BUTTON` and `repairAddressValues` when nothing else uses them. A save that the core refuses still shows the error of ADR 0023 item 4.
5. Do not change the Review panel of ADR 0245 item 6.

Mechanical acceptance criteria (267b):

- An API test: `musicindex.org` gives `https://musicindex.org`. `has space.org` and `https://a.org` give `null`.
- Node tests of the model function: a repair with the same text gives the repair. A changed field gives `null`. A `null` answer gives `null`.
- A Node test: after the repair, one Undo gives the typed text.

## Packet 267c: Review Fills The People Values (ADR 0279 Items 5 To 12)

1. Core `change_set::fill_drafts(collection, feeds, left_out) -> Result<Vec<FilledPerson>, _>`. For each person not in `left_out`, and for each feed of `feeds` with a draft:
    - Each credit of the person (packet 267a rule) with no key gets the key of the person, when the person has exactly one key (items 5 and 6).
    - Each credit with no `href` gets `people.href`, the default website, when it is not empty (item 5).
    - A credit with a value is not changed (item 7). A picture is not changed (item 12).
    - A publisher feed gets the websites of the person when the person is the only person in `person_members` for that feed and the feed has a connector and a path (item 10). An empty channel `link` gets the default. Each other website, and the default when `link` has a different value, gets an `atom:link` with `rel="alternate"` when the channel has no `atom:link` with that `href`. No `link` and no `atom:link` is removed or replaced.
    - Use `pipeline::edit_draft` for each changed feed.
2. `FilledPerson` has `person_id`, `name` and a list of `Filled` values. Each `Filled` has `feed_id`, the place (channel, or the item GUID), the kind (`npub`, `href`, `link` or `alternate`), the credit name when the kind is `npub` or `href`, and `value`.
3. Core `change_set::leave_out(collection, filled)` removes each value of the list from its draft, only when the draft still has that value at that place.
4. `credit_findings` gives no website difference when the `href` of the credit is in the websites of the person (item 8).
5. Routes: `POST /api/v1/people/review-fill` with `{ "feed_ids": [...], "left_out": [...] }`, and `POST /api/v1/people/review-fill/leave-out` with `{ "filled": [...] }`. They need no vault.
6. UI: `ReviewSheet` in `editor.js` and `ChangeSetPage` in `app.js` call the fill before they load each diff, and after that they load the People findings. Use the refresh path that `correct_drafts` uses, so the editor holds the filled draft and a later edit keeps the fill.
7. A view function in `feedcheck.js` gives the panel "Added from People". It has one row for each person, with the name and the count, for example "Ann Bell: 3 credits in 2 feeds", and the button **Leave Them Out**. The button calls the leave-out route with the values of that person, adds the person to `left_out` and loads the diffs again.
8. Each change of the diff list that holds a filled value gets the line "Added from People". Match the change by its feed, its element and its new value. The match is display only.

Mechanical acceptance criteria (267c):

- Core tests of `fill_drafts`: an empty key and an empty `href` get the values. A different key and a different `href` do not change. A person with two keys gives no key. A publisher feed with one member gets `link` and `atom:link` elements. A publisher feed with two members gets nothing. A feed with no connector gets nothing.
- A core test of `leave_out`: it removes a filled value, and it keeps a value that the user changed after the fill.
- A core test: a credit `href` in the websites of the person gives no website difference.
- A round-trip check: a draft with no fill gives the same bytes (ADR 0012).
- Node tests of the panel view: the title, the person row, the count and the button label.

## Visual Acceptance Criteria (main session, by screenshots at 1280 px and 390 px, both themes)

- 267a: the sheet "Edit a Credit Name" with the fields "Name" and "Nostr key" only. The fold "Credited as" with a name row that shows only the name.
- 267b: a website field after the focus leaves `homegrownhits.xyz` shows `https://homegrownhits.xyz`.
- 267c: a Review with the panel "Added from People" and the line "Added from People" on a filled change.

## Human Acceptance Criteria

- The operator adds a website to a person whose credits have none, opens a release of that person, and sees the filled website in Review before the write.
