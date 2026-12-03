# Studio v1 Task 263: Add To A Person, Write The Key, And Start With What Studio Found

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0272](../adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 1 to 12.
Source: [UI load pilot](../research/2026-11-29-ui-load-pilot/README.md), problems 2 and 3. [UI findings](../reviews/2026-11-23-ui-findings.md), findings 14 and 19. Step 3 of the operator order of 2026-11-29.

Status: built in packets 263a to 263d. The visual checks of the main session passed on 2026-11-29. `$load()` on the tab Profile of the pilot walk gives 1 hint word. The human check of the operator passed on 2026-12-03.

- Technical choice (main session, 263d): the row "Credits" counts only the feeds with a credit of the person. A feed where the person is only a payee is not in the count.

- Technical choice (main session): the summary of the row "Credits" is "{Roles} on {n} tracks of {m} feeds". `{Roles}` is the roles of the credits of the person, A to Z, with a capital first letter, joined with "and". `{n}` counts the track places with a credit of the person. A channel credit adds "the album" in place of the track count, as `whereText` does. With no role, the word is "Credited".
  - Examples: "Host on 21 tracks of 1 feed", "Vocalist and Guitarist on the album and 3 tracks of 2 feeds", "Credited on 2 tracks of 1 feed".
- Technical choice (main session): the summary of the row "Payment addresses" gives one count for each address type, LNURL first: "1 LNURL address", "2 node addresses", "1 LNURL address and 2 node addresses".
- Technical choice (main session): for item 9, the core gives the person that matches the name of a payee with the same rule as a suggestion (ADR 0270 item 39). The match moves to one core function that the suggestions and the payee sheet use. It is not copied.
- Technical choice (main session): "no Nostr key" counts a credit of the person in that place with an empty key. A credit with a different key is the finding of ADR 0270 item 58, not this line.

## Goal

Build ADR 0272. The buttons of a person name the person. "Where this person is" shows each place with a credit of the person that has no key, and one button writes the key through Review. With no person, the sheet "Check" starts on a new person. The tab Profile starts with the rows "Credits", "Payment addresses" and "Check your feeds".

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Person places | extend | crates/core/src/people.rs | `PersonPlace` (line 2212) gets `no_key: usize`, the number of credits of the person in the place with an empty key. `uses` (line 2297) counts it where it reads `feed_credits`. |
| Person name match | extend | crates/core/src/people.rs | `person_names` (line 2857) and the match in `suggestions` (near line 2985) move into one public function, for example `person_for_name(collection, name) -> Option<PersonId>`. `suggestions` uses it. |
| Person routes | extend | crates/api/src/people.rs | One read route gives the person for a name, for the payee sheet. Register it in crates/api/src/lib.rs adjacent to `/people/{id}/check` (line 328). |
| Name helper | reuse | crates/api/ui/people.js | `displayName` (line 129) gives the nickname, else the name. |
| More rows | extend | crates/api/ui/people.js | `moreAddLabel` (line 2273) takes the person and gives "Add to {name}". "Add Anyway" stays. |
| Credit name row | extend | crates/api/ui/peoplepages.js | `CreditRow` (line 111) gets the label "Remove from {name}" and the normal button style (`class="button"`). |
| Where entries | extend | crates/api/ui/people.js | `whereLine` (line 760) adds "no Nostr key" as the last part of `detail` when `place.no_key > 0`. `whereEntries` (line 767) gives `noKey`, the sum of `no_key` of the feed. |
| Key button label | new | crates/api/ui/people.js | Searched people.js, peoplepages.js and app.js: no label for a count of credits. Add `writeKeyLabel(n)`: "Write the Key in 1 Credit…" or "Write the Key in N Credits…". |
| Correction sheet | extend | crates/api/ui/peoplepages.js | `CorrectSheet` (line 1536) and `CorrectForm` (line 1544) get an optional `start` state. `PersonPage` mounts `CorrectSheet` with `feedIds: [feed]` and loads `/people/{id}/check` before it opens. |
| Correction start | extend | crates/api/ui/people.js | `correctStart` (line 1738) gets an option for the key only: `key` true when the person has a key, each other change false. `correctKeyStart` stays. |
| Check sheet start | extend | crates/api/ui/people.js | `checkSheetStart` (line 2166) takes the people list. With no person, `personId` is `NEW_PERSON` and the menu does not show. |
| Check sheet | extend | crates/api/ui/peoplepages.js | `CheckSuggestionForm` (line 322) hides the menu "Person" (line 361) when the collection has no person. |
| Payee sheet start | extend | crates/api/ui/people.js | `walletToPersonStart` (line 2197) takes the people list and the matching person ID. |
| Payee sheet | extend | crates/api/ui/peoplepages.js | `WalletPersonForm` (line 1861) gets the start after `/people` and the match route load, and hides the menu with no person. |
| Navigation row | reuse | crates/api/ui/peoplepages.js | `ListRow` (line 137) gives a row with a summary that opens a tab with `go({ ...view, tab })`. |
| Check row model | reuse | crates/api/ui/people.js | `checkRow` (line 711). |
| Profile rows model | new | crates/api/ui/people.js | Searched people.js, pages.js and app.js: no model for a summary row of a tab. Add `profileRows(person)`: the rows "Credits", "Payment addresses" and "Check your feeds", each with its summary lines and its target (`feeds`, `payment` or the check page). |
| Link section model | extend | crates/api/ui/people.js | Add `linkSection(rows)` adjacent to `LINK_HINT` (line 1226): with no row, `{ heading: false, hint: false, empty: false }`, else each part true. |
| Person sections | extend | crates/api/ui/pages.js | The person page (line 56): the new section `summary` (tab `profile`) comes before `member`. The section `check` goes into `summary`. |
| Add row | reuse | crates/api/ui/peoplepages.js | `AddRow` (line 445). |
| People UI tests | extend | crates/api/ui-tests/people.test.mjs | Tests at lines 132, 971, 1033, 1044, 1071, 1124, 1424, 1632, 1655 and 1874 change or get siblings. |
| Page UI tests | extend | crates/api/ui-tests/pages.test.mjs | Tests at lines 157 and 166: the new section sequence. |
| Core people tests | extend | crates/core/src/people.rs | The test module of the file: `no_key` and the name match. |
| Load walk | extend | .studio-dev/ui-load/pilot.json | Line 36 picks "A new person". With no person, the menu is gone, so the step only fills the name. |

## Constraints

- No feed rule in the UI (ADR 0065). The core gives `no_key` and the match. The UI shows them.
- Remove, hide or combine. Add no hint. The rows of item 10 have no hint line.
- Do not copy `CorrectSheet`, `CorrectForm`, `ListRow`, `CreditRow` or the match of `suggestions`. Extend them.
- The removal of item 2 does not change. Only the label and the style change.
- **Add Anyway** and **Correct the Feeds** of a row with the key warning do not change (ADR 0272 item 1).
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites ADR 0272 or ADR 0270, not ADR 0203 or ADR 0182.
- A test message names the owner and the fix, for example: `ADR 0272 item 7: with no person, the sheet has no menu "Person". Start checkSheetStart on NEW_PERSON.`
- Do not commit. Leave the change in the working tree and report it.

## Packets

### 263a: Core And API

- `PersonPlace.no_key` and its count in `uses`. A credit of the person matches by credit identity or by key, as `uses` does now.
- `person_for_name` from `person_names` and the match of `suggestions`. `suggestions` uses it.
- The read route of the payee match. Its answer is `{ "person_id": N }` or `{ "person_id": null }`.
- Core tests: a place with two credits of the person with no key and one with a key gives `no_key` 2. The suggestions give the same `person_id` as before. The match gives the lowest ID for two matches.

### 263b: The Button Words And The Key (items 1 to 6)

- Items 1 to 3: `moreAddLabel` and `CreditRow`. The button can go to a second line on a narrow screen. Do not truncate it.
- Item 4: `whereLine` ends with "no Nostr key".
- Item 5: the entry has **Write the Key in N Credits…** (primary) before **Open the {release word}**, only when `person.keys.length > 0` and `noKey > 0`.
- Item 6: the button loads the check and opens the correction sheet for that one feed, with only "Nostr key" selected.

### 263c: The Sheets With No Person (items 7 to 9)

- Item 7: `CheckSuggestionForm` with no person: no menu, the state of "A new person".
- Item 8: with one person or more, no change.
- Item 9: `WalletPersonForm` follows items 7 and 8, with the route of 263a for the start person.

### 263d: The Tab Profile (items 10 to 12)

- Items 10 and 11: the section `summary` with the three rows from `profileRows`, then `member`.
- Item 12: `linkSection` with no row gives only the add row.
- `.studio-dev/ui-load/pilot.json`: change the step at line 36.

## Acceptance criteria

Mechanical:

- `tools/gate.sh` passes.
- A core test: `no_key` counts only the credits of the person with an empty key (263a).
- A core test: `person_for_name` gives the same person as the suggestion match, and the lowest ID for two matches (263a).
- A Node test: `moreAddLabel` gives "Add to {nickname}", else "Add to {name}", and "Add Anyway" for a row with the key warning (item 1).
- A Node test: the credit name row model gives "Remove from {name}" and the role normal (item 2).
- A Node test: `whereLine` ends with "no Nostr key" for `no_key > 0` and not for 0 (item 4).
- A Node test: the entry model gives `writeKeyLabel(N)` with the correct N only when the person has a key (item 5).
- A Node test: the key start of `correctStart` selects only `key` (item 6).
- A Node test: `checkSheetStart` with no person gives `NEW_PERSON` and no menu. With a person that matches, it gives that person. With a person that does not match, it gives `SELECT_PERSON` (items 7 and 8).
- A Node test: `walletToPersonStart` gives the same three states (item 9).
- A Node test: `profileRows` gives the three rows in sequence with their summaries and targets, also with no credit ("No credits yet") and no address ("No payment address yet") (item 10).
- A Node test: the person section sequence has `summary` before `member` in the tab Profile (item 11).
- A Node test: `linkSection` with no row gives only the add row (item 12).

Visual, by the main session:

- "Where this person is" with the button of item 5, the fold "Credited as", the sheet "Check" with no person, the payee sheet with no person and the tab Profile. At 1280 px and 390 px, in Light and Dark.
- Each row of item 10 opens its tab. The button of item 5 opens the sheet with only "Nostr key" selected.
- `$load()` on the tab Profile of the new person of the pilot walk gives fewer than 42 hint words.

Human, by the operator:

- On the page of a person with a key, **Write the Key in N Credits…** opens the sheet with only "Nostr key" selected, and Review writes the key.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. The operator added the key of "MaryKateUltra" to the person. On the tab **Credits**, **Write the Key in 2 Credits…** opened "Correct the Feeds: MaryKateUltra" with only "Nostr key" selected. Review of "The Heycitizen Experience" gave the build date, the generator and the key in the credits of tracks 4 and 19, and the write ended with "Written". Findings 66 to 73 of the [UI findings](../reviews/2026-11-23-ui-findings.md) record what the operator saw on the way.
