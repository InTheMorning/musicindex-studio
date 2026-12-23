> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0281: A Track Page Has Tabs, And The Profile Of A Person Holds Its Values

- Status: Superseded by ADR 0373
- Date: 2026-11-30
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-11-30 by the operator, through the questionnaire, from drawings.
- Operator choice (finding 33): "A: one tab per section". Each tab of a track page shows only its own section.
- Operator choice (finding 36): "Yes, with check boxes". The sheet "Check: {name}" offers each website of the selected credits.
- Operator choice (finding 37): "Move them to Profile". The tab **Profile** holds the pictures, the websites and the Nostr keys of the person.
- Operator choice (finding 38): "Yes, add Edit". Each row of "Pictures" and "Websites" has **Edit**.
- Technical choices: items 2 to 5, 7 to 12, 14 to 17 and 19 to 21 are choices of the main session, after an independent review.
- Review: gpt-6-astra on 2026-11-30 found 9 gaps in the first text. This text corrects each one.
- Changes: [ADR 0277](0277-shell-and-navigation.md) item 49 (a track page has tabs), item 52 (`pages.js` gives the tabs of a track page), item 93 (the sections of the tabs **Profile** and **Credits**) and item 94 (the head does not list the Nostr keys).
- Changes: [ADR 0278](0278-people.md) item 30 (the transaction adds the selected websites), item 44 (the sequence of the sections), item 45 (the head does not list the Nostr keys) and item 46 (the contents of "Credits").
- Changes: [ADR 0196](../../adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) item 9 (the source line of a website from a credit) and item 10 (a row has **Edit**).
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 33, 36, 37 and 38.
- Bar: crosses modules (the core, `pages.js`, the editor and the person page). Without this record, an agent can keep the rule "A track page has no tabs" of ADR 0277 item 49, or the rule "A row has no **Edit**" of ADR 0196 item 10.
- Changed by: [ADR 0294](../../adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md), on 2026-12-03. Item 15: the tab **Profile** has no rows "Credits" and "Payment addresses".

## Context

A track page shows all its sections on one page. With many credits, the sections "Lyrics", "Payments" and "More" are far down the page (finding 33).

Since [ADR 0279](0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), a website and a key are values of the person, and a credit name is only a name. But the sheet "Check: {name}" takes only the keys of the selected credits, and not their websites (finding 36). The tab **Credits** holds the pictures, the websites and the keys. Thus the tab **Profile** of a new person shows no value of the person (finding 37). A row of "Pictures" or "Websites" has no **Edit**. To correct a value, the user removes it and adds it again, and the value loses its source line and its default mark (finding 38).

## Decision

### A Track Page Has Tabs

1. A track page has tabs below its head. Each tab shows one section of `pageSequence('track')`. The tabs are, in this sequence: Track, Credits, Lyrics, Payments and More.
2. Each section of `pageSequence('track')` names its tab, as the sections of the person page do (ADR 0277 item 95). The function that gives the tabs of the person page and of Settings also gives the tabs of a track page. `pageTabs` of `shell.js` keeps the tabs of a feed page (ADR 0277 item 52).
3. The tabs are the segmented control of ADR 0277 item 50, and they follow its rule for a narrow window. A tab with a change that is not saved shows the pencil of ADR 0277 item 80.
4. The open tab is part of the view of the track page, as in Settings. A track page opens on Track. A change of the tab on the same track of the same feed is a tab change: it keeps the draft and does not ask the leave question. **Back** and **Forward** follow the same rule.
5. The head of the track page and its notices stay above the tabs.
6. This replaces the sentence "A track page has no tabs." of ADR 0277 item 49.

### The Sheet Of A Suggestion Offers The Websites Of Its Credits

7. The sheet "Check: {name}" shows the group "Websites" below the credits. The group has one row for each different website of the selected credits, with a check box. Each row gives the count of the selected credits that have that website, for example "2 credits". The rows are in the sequence of the selected credits in the sheet.
8. The core gives the website of each suggested credit: its `href` when it is a web address, as `make_person` reads it now, else none. Two credits have the same website when the core gives the same text. The UI groups and counts the credits by that text, and it applies no address rule (ADR 0065).
9. Each check box is selected at the start. A change of the selected credits, or of the person in the menu "Person", gives a new list. A row that stays in the list keeps the state of its check box. With a person selected, a website that the person already has does not show.
10. The request of **Make the Person** and of **Add the Items** names the selected websites. The core adds only those websites, in the same transaction as the other items. A conflict adds no item (ADR 0278 item 30). The core no longer copies the website of the first credit by itself. An empty selection adds no website.
11. When the person has no default website, the selected website with the most credits becomes the default. With the same count, the first of these websites in the list of item 7 becomes the default. A person with a default website keeps it. An empty selection leaves the default as it is.
12. The source of a website from a credit is the first feed of the first selected credit that has the website. The core stores its feed GUID, its title and the host of its feed address, as for a value from a linked page. The source line is `From "{title}" on {host}`, as ADR 0196 item 9 gives for a page value.
13. A credit that the person already has shows no check box in the sheet (ADR 0278 item 53). Thus the sheet does not offer its website. "More from your feeds" keeps its one-item action of ADR 0278 item 55, and it adds no website. The user adds such a website in the group "Websites" of item 15.
14. This changes ADR 0278 item 30. The transaction also adds each selected website and sets the default of item 11. It changes no name, no picture and no default payment address of the person. The picture of **Make the Person** does not change.

### The Profile Of A Person Holds Its Values

15. The page of a person gets a new section "Profile" with the tier identity, in the tab **Profile**. The head keeps its place above the tabs, with no tab (ADR 0277 item 94). The tab **Profile** holds the section "Profile" first, then the rows "Credits", "Payment addresses" and "Check your feeds", then "Linked artist and label pages". The section "Profile" holds the groups "Pictures", "Websites" and "Nostr keys", in this sequence.
16. Each group keeps its suggestions and its rows from linked pages. The group "Nostr keys" has each key of the person with its profile, the result of its check, a copy button and **Remove**. Then it has the keys that are not saved, the key suggestions of the linked pages and **Add a Nostr Key**.
17. The head of the person page shows the picture, the name with its pencil button, the role line and "Find a Page for {name}". It does not list the Nostr keys, because the group "Nostr keys" shows them below the head. This changes ADR 0277 item 94 and ADR 0278 item 45.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
18. The tab **Credits** holds the section "Credits": the field "Name", the usual role, the fold of the credit names and **Add a Credit Name**. Then it holds "Where this person is" and "More from your feeds". This changes ADR 0277 item 93 and ADR 0278 items 44 and 46.
19. A picture, a website or a key with a change that is not saved puts the pencil on the tab **Profile**. It does not put it on the tab **Credits**.

### A Picture Or A Website Has Edit

20. Each row of "Pictures" and "Websites" has **Remove**, **Edit**, then **Make Default** or the tag "Default". **Remove** stays first (ADR 0193). **Edit** opens the same field as the add row, with the value, and the buttons **Cancel** and **Change**. The address repair of ADR 0279 item 13 applies.
21. An edit that changes the address keeps the place of the value in the list and its default mark. It removes the source and the profile of the value, so its source line becomes `Added in Studio`. An edit that gives the same address changes nothing. An address that another row of the list has gives the error "This address is already in the list." The edit is a change that is not saved, as an added value is (ADR 0196 item 6).
22. This replaces the sentence "A row has no **Edit**." of ADR 0196 item 10.

## Alternatives Considered

- Tabs that scroll to a section of one long page. The operator selected one tab for each section, because the page then stays short.
- Keep the Nostr keys in the head and also show them in "Profile". The tab **Profile** then shows each key two times.
- A new source line "Edited in Studio". An edited value is a value of the user, and the line of ADR 0196 item 9 already names it.
- A check box for each website in "More from your feeds". Its rows add one item at once (ADR 0278 item 55), and a sheet for each row adds a step to each add.

## Consequences

- The track page and the person page use one function for their tabs.
- The sheets of a suggestion change the website list of a person only through a check box. The default changes only for a person with no default website.
- A credit that the person already has does not offer its website. The user adds that website on the tab **Profile**.
- The tests of the person tabs and of the track page sequence change with this record.

## How This Decision Is Checked

Mechanical:

- A Node test of `pages.js`: the track page has the five tabs of item 1, in their sequence, and each section names one tab (items 1 and 2).
- A Node test of the shell model: a change of the tab of a track page is a tab change, and a change of the track is not (item 4).
- A Node test of `pages.js`: the head of the person page has no tab. The tab **Profile** has the section "Profile" first, and the tab **Credits** has the section "Credits" (items 15 and 18).
- A Node test of the person model: a changed picture, website or key marks the tab **Profile** (item 19).
- A Node test of the suggestion model: the website rows group and count the selected credits by the website of the core. A row that stays keeps its state, and a website of the selected person does not show (items 7 to 9).
- A core test: **Make the Person** adds only the selected websites, with the source of item 12. It sets the default of item 11. With no selected website, it adds no website (items 10 to 12).
- A core test: **Add the Items** adds the selected websites and keeps the default of a person that has one (items 10 and 11).
- A Node test of the person model: an edit keeps the place and the default, and it removes the source and the profile. The same address gives no change, and an address of another row gives the error (item 21).
- `tools/gate.sh` passes.

Visual, by screenshots of the main session at 1280 px and 390 px, in the two themes:

- A track page with many credits, with each tab open, and **Back** after a tab change with a draft change (items 1 to 5).
- The sheet "Check: {name}" with the group "Websites" (items 7 to 9).
- The tab **Profile** of a person with pictures, websites and keys, and the tab **Credits** (items 15 to 19).
- A website row in its edit state (item 20).

Human:

- The operator makes a person from a suggestion with a website in its credits, and sees the website in **Profile**.
