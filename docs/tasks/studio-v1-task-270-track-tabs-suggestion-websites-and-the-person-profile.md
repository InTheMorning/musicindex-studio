# Studio v1 Task 270: Track Tabs, The Websites Of A Suggestion And The Profile Of A Person

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0281](../adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 33, 36, 37 and 38.

Status: built. Packets 270a to 270e are committed. The human check passed on 2026-12-03.

- 270a (the track tabs) and 270b (the core and the API of the websites) change different files. They can run at the same time.
- 270c starts after the main session commits 270b.
- 270d starts after the main session commits 270a and 270c.
- 270e starts after the main session commits 270d.

## Technical Choices (Main Session)

- The view of a track page is `{ name: 'feed', id, page: 'track', track, tab }`. A view with no `tab` opens the tab `track` (ADR 0281 item 4).
- Each section of `PAGES.track` gets `tab` with its own ID: `track`, `credits`, `lyrics`, `payments` and `more`. A new export `trackTabs()` of `pages.js` uses `sectionTabs`, as `personTabs` and `settingsTabs` do (item 2).
- The row "Position" and **Remove the Track** stay below the section of the open tab, on each tab. ADR 0281 does not give a place for them, and this keeps them where the user finds them now.
- The pencil of a track tab comes from `changedPlaces` of the draft (ADR 0280). A model function gives the tabs of a track from the changed paths below `items/{cid}/`. The first name after `items/{cid}/` selects the tab. This map is a map of model fields to sections, not a feed rule (ADR 0065):
    - `track`: `title`, `enclosure`, `duration`, `alternate_enclosures`, `image`, `images` and `description`.
    - `credits`: `persons` and `fundings`. The section Credits holds the support links of the track.
    - `lyrics`: `transcripts`.
    - `payments`: `values`.
    - `more`: `pub_date`, `explicit`, `season` and `guid`.
    - The packet compares each name with the renderers of `TrackPage.shown` in `editor.js`, and reports each name that it adds or changes.
- The head section of the person page changes its ID from `profile` to `head`. The new section "Profile" of ADR 0281 item 15 takes the ID `profile`, with the tier `identity` and the tab `profile`.
- The core gives `website` on each `SuggestedCredit`: the trimmed `href` when `is_web_address` accepts it, else empty text (item 8). The UI groups by this text.
- `MakePerson` and `PersonItems` get `websites: Vec<String>`. The UI sends the selected websites in the sequence of the list of item 7. The core counts, for each website, the selected credits of the request whose trimmed `href` is that website. With the same count, the earlier website of `websites` wins (item 11). The core skips a text that `is_web_address` refuses.
- The source of item 12 comes from `Collection::feed_credits`: the first row that matches the first selected credit with the website gives the feed. The core reads the GUID, the title and the feed address of that feed, and it takes the host as `page_suggestions` takes it.
- The edit of a picture or a website is a model function of `people.js`, next to `addPersonValue` and `removePersonValue`. It does not go to the core before **Save**.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page sequences | extend | crates/api/ui/pages.js | `PAGES.track` gets `tab`, `PAGES.person` gets the section `profile` and the ID `head`. `sectionTabs` gives `trackTabs` (270a, 270d). |
| Feed page tabs | extend | crates/api/ui/shell.js | `pageTabs` keeps no feed tabs for a track page. `isTabChange` also accepts a tab change of one track (270a). |
| Segmented control | reuse | crates/api/ui/app.js | `PageTabs` shows the tabs, the pencil and the select menu of a narrow window (270a). |
| Track page | extend | crates/api/ui/editor.js | `TrackPage` renders the tabs and the section of the open tab (270a). |
| Changed places | reuse | crates/api/ui/editor.js | `ChangeContext` gives `changedPlaces` of the draft (270a). |
| Navigation history | reuse | crates/api/ui/app.js | `onPop` and the guard already use `isTabChange` (270a). |
| Suggestions | extend | crates/core/src/people.rs | `SuggestedCredit` gets `website`. `suggestion_list` fills it (270b). |
| Make a person | extend | crates/core/src/people.rs | `MakePerson`, `make_person`, `PersonItems` and `add_to_person` take the selected websites (270b). |
| Person values | reuse | crates/core/src/people.rs | `add_person_value` and `ValueSource` store a website with its source (270b). |
| People routes | extend | crates/api/src/people.rs | `make_person` and `add_items` pass `websites` to the core (270b). |
| Suggestion sheet model | extend | crates/api/ui/people.js | `makePersonStart`, `makePersonBody`, `addToRows` and `addItemsBody` get the group "Websites" (270c). |
| Suggestion sheet | extend | crates/api/ui/peoplepages.js | `CheckSuggestionForm` shows the group "Websites" (270c). |
| Person page | extend | crates/api/ui/peoplepages.js | `PersonPage.sections` and `PersonFields` move the values into the section `profile` (270d). |
| Pending tabs | extend | crates/api/ui/people.js | `PENDING_TABS` moves the values to the tab `profile` (270d). |
| Person values model | extend | crates/api/ui/people.js | `addPersonValue`, `removePersonValue` and `personValueLine`. A new edit function is next to them (270e). |
| Value rows | extend | crates/api/ui/peoplepages.js | `PersonFields.valueGroup` gets **Edit** (270e). |
| Address repair | reuse | crates/api/ui/app.js | `repairOnBlur` repairs a short address in the edit field (270e). |

## Constraints (each packet)

- No feed rule in the UI (ADR 0065). The core gives the website of a credit. The UI groups by its text and applies no address rule.
- Do not make a changed copy of a function. Extend it.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites the item of ADR 0281.
- A test message names the owner and the fix, for example: `ADR 0281 item 4: a tab change of one track keeps the draft. Accept the track view in isTabChange of shell.js.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy.
- Delete each test that asserts a rule that ADR 0281 replaces, in the same packet. Change each test that the new rule changes. Report each test that you deleted or changed, and why.
- Run `timeout 1500 tools/gate.sh` at the end of the packet. It must pass. When 270a and 270b run at the same time, a failure in the files of the other packet is not yours. Report it and do not change those files.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs an architecture choice that this file does not give.

## Packet 270a: A Track Page Has Tabs (ADR 0281 Items 1 To 6)

Read: `crates/api/ui/pages.js`, `crates/api/ui/shell.js` (`pageTabs`, `isTabChange`), `crates/api/ui/editor.js` (`TrackPage`, `AlbumEditor` near the call of `TrackPage`), `crates/api/ui/app.js` (`PageTabs`, `SettingsPage`, `onPop`), `crates/api/ui-tests/pages.test.mjs`, `crates/api/ui-tests/shell.test.mjs`.

Change: `pages.js`, `shell.js`, `editor.js`, the two test files and `docs/user-guide/tracks.md`, `docs/user-guide/find-your-way.md`.

1. In `PAGES.track`, give each section its `tab` (technical choices). Export `trackTabs()` with the labels Track, Credits, Lyrics, Payments and More, in this sequence.
2. Extend `isTabChange`: a move between two views with the name `feed`, the same `id`, the page `track`, the same `track` and a different `tab` is a tab change. A move to a different track is not a tab change. Update the comment of `pageTabs`: a track page has no feed tabs, and its own tabs come from `trackTabs`.
3. Write a model function in `shell.js` or `pages.js`, for example `trackTabsChanged(changedPlaces, cid)`. It reads `fields`, `new_entries` and `removed_from`, and it gives the IDs of the tabs with a change below `items/{cid}/`.
4. Give `TrackPage` the current view (or its `tab`). Below the head, render `PageTabs` with the tabs of `trackTabs()`, the pencil of each tab from step 3 and `onSelect` that calls `go({ ...view, tab })`. Render only the section of the open tab, then the row "Position" and **Remove the Track**. A tab that is not in the list opens `track`.
5. The pager buttons and each other link to a track open the new track with no `tab`, so it opens on Track.
6. Delete the test `a track page has no tabs, and the page of a show keeps the tab Live Shows` in `shell.test.mjs`, or change it so that it asserts only the tab Live Shows and that `pageTabs` gives no feed tabs for a track page.
7. Update `docs/user-guide/tracks.md` and `docs/user-guide/find-your-way.md`: a track page has five tabs.

Mechanical acceptance criteria (270a):

- A Node test of `pages.js`: `trackTabs()` gives Track, Credits, Lyrics, Payments and More, in this sequence, and each section of `pageSequence('track')` names one tab (items 1 and 2).
- A Node test of `isTabChange`: a tab change of one track is a tab change. A change of the track, of the feed or of the page is not (item 4).
- A Node test of the function of step 3: a changed `items/{cid}/title` marks `track`, a new entry `items/{cid}/persons/{x}` marks `credits`, `items/{cid}/persons` in `removed_from` marks `credits`, and a change of a different track marks no tab (item 3).
- `timeout 1500 tools/gate.sh` passes.

## Packet 270b: The Core Adds The Selected Websites (ADR 0281 Items 8, 10, 11, 12 And 14)

Read: `crates/core/src/people.rs` (`SuggestedCredit`, `suggestion_list`, `MakePerson`, `make_person`, `PersonItems`, `add_to_person`, `add_person_value`, `ValueSource`, `page_suggestions`), `crates/core/src/collection.rs` (`feed_credits`), `crates/api/src/people.rs` (`make_person`, `add_items`), the API tests `a_suggestion_makes_a_person_that_the_feeds_use` and `items_are_added_to_a_person_and_a_conflict_gives_409` in `crates/api/src/tests.rs`.

Change: `crates/core/src/people.rs`, `crates/api/src/people.rs` when it needs a change, `crates/api/src/tests.rs`.

1. Add `website: String` to `SuggestedCredit`, and fill it in `suggestion_list` (technical choices, item 8).
2. Add `websites: Vec<String>` to `MakePerson` and to `PersonItems`, with `serde(default)`.
3. In `make_person`, remove the copy of the website of the first credit into `href`. Keep the copy of `img` (item 14). Add each selected website with `add_person_value` and its `ValueSource` of item 12, in the same transaction. Set `href` of the person to the default of item 11. An empty `websites` adds no website.
4. In `add_to_person`, add each selected website that the person does not have, in the same transaction. Set the default of item 11 only when the person has no default website. A conflict adds no item (ADR 0278 item 30).
5. Change `make_person_makes_the_selected_links_only` and `a_made_person_skips_an_address_that_is_not_correct`: the website now comes from `websites`, not from the credits.

Mechanical acceptance criteria (270b):

- A core test: `suggestion_list` gives `website` for a credit with a web address, and empty text for a credit with an `href` that is not a web address (item 8).
- A core test: **Make the Person** with two selected websites adds only those two. The website with more selected credits is the default. Its source has the GUID, the title and the host of the feed of item 12 (items 10 to 12).
- A core test: with the same count, the first website of `websites` is the default (item 11).
- A core test: **Make the Person** with no selected website adds no website, and `href` stays empty (item 10).
- A core test: **Add the Items** adds the selected websites and keeps the default of a person that has one. For a person with no default, it sets the default of item 11 (items 10 and 11).
- A core test: a conflict in **Add the Items** adds no website (item 10).
- An API test: `POST /api/v1/people/suggestions/make` and `POST /api/v1/people/{id}/items` take `websites`.
- `timeout 1500 tools/gate.sh` passes.

## Packet 270c: The Sheet "Check: {name}" Offers The Websites (ADR 0281 Items 7, 9 And 13)

Read: `crates/api/ui/people.js` (`makePersonStart`, `makePersonBody`, `addToRows`, `addItemsBody`, `checkSheetStart`, `checkSheetLabel`), `crates/api/ui/peoplepages.js` (`CheckSuggestionSheet`, `CheckSuggestionForm`), `crates/api/ui-tests/people.test.mjs`, `docs/user-guide/people.md`.

Change: `people.js`, `peoplepages.js`, `people.test.mjs`, `docs/user-guide/people.md`.

1. Write a model function, for example `websiteRows(credits, selected, person, previous)`. It gives one row for each different `website` of the selected credits that is not empty, with its count of selected credits, in the sequence of the selected credits. A website that the selected person has does not show. A row that was in `previous` keeps its state. A new row is selected (items 7 and 9).
2. A credit that the person already has has no check box (ADR 0278 item 53). It is not a selected credit, so its website does not show (item 13).
3. Show the group "Websites" below the credits in `CheckSuggestionForm`. Each row has a check box, the address and the count text, for example "2 credits" or "1 credit". Give the list again after each change of the selected credits or of the menu "Person".
4. `makePersonBody` and `addItemsBody` send `websites`: the selected rows, in their sequence.
5. Update `docs/user-guide/people.md`: the sheet offers the websites of the selected credits.

Mechanical acceptance criteria (270c):

- A Node test of step 1: two credits with the same website give one row with "2 credits". A row that stays keeps a cleared check box. A website of the selected person does not show. A credit with an empty `website` gives no row (items 7 to 9).
- A Node test: the two bodies name only the selected websites, in the sequence of the list (item 10).
- `timeout 1500 tools/gate.sh` passes.

## Packet 270d: The Profile Of A Person Holds Its Values (ADR 0281 Items 15 To 19)

Read: `crates/api/ui/pages.js` (`PAGES.person`, `personTabs`), `crates/api/ui/peoplepages.js` (`PersonPage`, `PersonFields`, the sections `profile`, `summary`, `member`, `credits`, `where` and `more`), `crates/api/ui/people.js` (`PENDING_TABS`, `pendingTabs`, `profileRows`), `crates/api/ui-tests/pages.test.mjs`, `crates/api/ui-tests/people.test.mjs`, `docs/user-guide/people.md`.

Change: `pages.js`, `peoplepages.js`, `people.js`, the two test files, `docs/user-guide/people.md`.

1. In `PAGES.person`, rename the head section to `head`, with no tab. Add the section `profile` with the tier `identity` and the tab `profile`, before `summary` (technical choices, item 15).
2. The head shows the picture, the name with its pencil button, the role line and "Find on Music Index". Remove the list of the Nostr keys from the head (item 17).
3. The section `profile` holds the groups "Pictures", "Websites" and "Nostr keys", in this sequence. Move the two value groups from `PersonFields`, with their suggestions and their rows from linked pages. Move the Nostr keys from the section `credits`: each key with its profile, the result of its check, a copy button and **Remove**, then the keys that are not saved, the key suggestions of the linked pages and **Add a Nostr Key** (item 16).
4. The section `credits` holds the field "Name", the usual role, the fold of the credit names and **Add a Credit Name** (item 18).
5. In `PENDING_TABS`, `img`, `href`, `picture`, `website` and `npub` go to `profile`. `name` and `usual_role` stay in `feeds` (item 19).
6. Change the tests `the person page follows ADR 0272 item 11`, `Profile summary comes before linked pages`, `Person tabs group the sections by ADR 0277 items 93 to 96` and `pending person changes identify their tabs (ADR 0226 item 12)` for the new rules.
7. Update `docs/user-guide/people.md`: the tab **Profile** holds the pictures, the websites and the Nostr keys.

Mechanical acceptance criteria (270d):

- A Node test of `pages.js`: the head of the person page has no tab. The tab **Profile** has the sections `profile`, `summary` and `member`, in this sequence. The tab **Credits** has `credits`, `where` and `more` (items 15 and 18).
- A Node test of `pendingTabs`: a changed picture, website or key marks `profile` and not `feeds`. A changed name marks `feeds` (item 19).
- `timeout 1500 tools/gate.sh` passes.

## Packet 270e: A Picture Or A Website Has Edit (ADR 0281 Items 20 To 22)

Read: `crates/api/ui/people.js` (`addPersonValue`, `removePersonValue`, `personValueLine`), `crates/api/ui/peoplepages.js` (`PersonFields.valueGroup` or its new place after 270d), `crates/api/ui/app.js` (`repairOnBlur`), `crates/api/ui-tests/people.test.mjs`.

Change: `people.js`, `peoplepages.js`, `people.test.mjs`, `docs/user-guide/people.md`.

1. Write `editPersonValue` in `people.js`. It takes the values of one kind, the old address and the new text. It trims the new text.
    - The same address gives the values with no change.
    - An address that another row has gives the error "This address is already in the list." and no change.
    - Else the value keeps its place in the list and its default mark. The function removes its source and its profile, so `personValueLine` gives `Added in Studio`. When the value is the default, the default address changes to the new address.
2. Each row of "Pictures" and "Websites" has **Remove**, **Edit**, then **Make Default** or the tag "Default". **Remove** stays first (ADR 0193).
3. **Edit** opens the same field as the add row, with the address, and the buttons **Cancel** and **Change**. The field uses `repairOnBlur`. One row is in its edit state at a time. **Change** calls `editPersonValue`, and the error shows below the field. The edit is a change that is not saved (ADR 0196 item 6).
4. Update `docs/user-guide/people.md`: a picture or a website has **Edit**.

Mechanical acceptance criteria (270e):

- A Node test of `editPersonValue`: an edit keeps the place and the default, and it removes the source and the profile. The same address gives no change. An address of another row gives the error (item 21).
- A Node test: the buttons of a value row are **Remove**, **Edit**, then **Make Default** or "Default" (item 20).
- `timeout 1500 tools/gate.sh` passes.

## Visual Acceptance Criteria (main session, by screenshots at 1280 px and 390 px, in the two themes)

- 270a: a track page with many credits, with each tab open. A tab with a change shows the pencil. **Back** after a tab change with a draft change keeps the draft and asks no question (items 1 to 5).
- 270c: the sheet "Check: {name}" with the group "Websites" (items 7 to 9).
- 270d: the tab **Profile** of a person with pictures, websites and keys, and the tab **Credits** (items 15 to 19).
- 270e: a website row in its edit state, and the error for an address that the list has (items 20 and 21).
- Each UI packet: `$edges()` of `tools/drive-ui.mjs` is empty, and the fit check at 390 px and 761 px gives no finding.

## Human Acceptance Criteria

- The operator makes a person from a suggestion with a website in its credits, and sees the website in **Profile**.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. The sheet "Check: Richard M Stallman" with "A new person" listed two credits of track 7 and the group "Websites" with `https://stallman.org/`, selected. After **Make the Person**, the tab **Profile** showed the website with the line "From "The Heycitizen Experience" on files.heycitizen.xyz" and the mark **Default**. The picture of the credits also showed, with the line "Added in Studio". Finding 78 of the [UI findings](../reviews/2026-11-23-ui-findings.md) records that line.
