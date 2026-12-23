> Archived: superseded by [ADR 0379](../../adr/0379-the-page-of-a-person.md) on 2026-12-23. ADR 0379 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0294: The Profile Rows, The Page Link, The Role Menu, The Key Search And The Correction Sheet Of A Person

- Status: Superseded by ADR 0379
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, through the questionnaire. The operator selected the recommended drawing of four questions: the link sheet of a person, the menu "Usual role", the sheet "Correct the Feeds" and the sheet "Find a Nostr profile" with the tab **Profile**.
- Source: findings 66 to 69, 72 and 73 of the [UI findings](../../reviews/2026-11-23-ui-findings.md), with their operator choices.
- Technical choices: each item that the drawings do not give is a choice of the main session.
- Bar: crosses modules (the core of People, the correction of a change set, the API and the UI). It also prevents an opposite choice by mistake: without this record, an agent keeps the rows of ADR 0281 item 15 and the link with one click of ADR 0163 item 3.
- Changes: [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 15. The tab **Profile** has no rows "Credits" and "Payment addresses" (items 1 and 2).
- Changes: [ADR 0163](0163-one-sheet-finds-and-links-a-page-on-music-index.md) items 1 to 3. The link row has a new label, and the sheet puts the pages with the name of the person first. A page with a different name asks first (items 3 to 9).
- Changes: [ADR 0112](0112-a-credit-role-comes-from-a-list.md) item 7. The menu "Usual role" starts with the roles of the person (items 10 to 12).
- Changes: [ADR 0137](0137-the-people-list-fills-nostr-keys-and-open-entries.md) item 1. From the page of a person, the sheet "Find a Nostr profile" starts with the name and searches (items 13 and 14).
- Changes: [ADR 0278](0278-people.md) items 71 and 72. The sheet "Correct the Feeds" shows only the changes that a selected feed needs, in action lines (items 15 to 21).
- Uses: [ADR 0373](../../adr/0373-editor-pages-and-fields.md) for the fold, [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0374](../../adr/0374-interface-components.md) for the sheet layout, musicindex ADR 0085 R-CONFIRM-1 and R-CASE-1.

## Context

The operator check of rc.35 on 2026-12-03 found six problems on the page of a person:

- The tab **Profile** has two rows that only open a different tab (finding 66).
- "Link to an Artist or Label Page" does not say which page. The sheet offered the page of a different artist, and one selection linked it (finding 67).
- The menu "Usual role" does not show first the roles that the feeds give the person (finding 68).
- "Find a Nostr profile" starts with an empty field, but the name of the person is known (finding 69).
- The lines of "Correct the Feeds" state a result and not an action (finding 72).
- "Correct the Feeds" shows a change when the person has the type of value, also when no selected feed needs it (finding 73).

## Decision

### The Tab Profile (Finding 66)

1. The tab **Profile** holds the section "Profile" (the groups "Pictures", "Websites" and "Nostr keys"), then the row "Check your feeds". It has no row "Credits" and no row "Payment addresses". This changes ADR 0281 item 15.
2. The tabs **Credits** and **Payment** do not change.

### The Link To A Page (Finding 67)

3. The add row in the section of the linked pages reads **Link to Their Artist or Label Page**. It opens the sheet "Link {name} to a page". **Find a Page for {name}** at the head keeps the sheet and the title "Find a page for {name}" of ADR 0163 item 1.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
4. The sheet "Link {name} to a page" has the group "Pages with this name" first, open. A page is in the group when its title is the same as the name, the nickname or a credit name of the person, with no difference of case and of spaces at the ends.
5. With no such page, the group shows "No page has the name "{name}"."
6. The other artist and label pages of the collection are in the closed fold "Other pages in your collection (N)" (ADR 0028). The fold opens only after a selection by the user.
7. Below the fold, **Find a Page for {name}** opens the search of ADR 0163 item 2 in the same sheet.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
8. A page from the group of item 4 makes the link of ADR 0163 item 3 at once. The link also puts the title of the page in the field "Name" (ADR 0163 item 15 stays).
9. A page from the fold opens the confirmation "Link to a page with another name?" (musicindex ADR 0085 R-CONFIRM-1). It gives the two names: "The person is "{name}"." and "The page is "{title} · {type}"." Then it says "Studio links the page and puts its title in the field Name." Its buttons are **Cancel** and **Link Anyway**. **Cancel** keeps the sheet open.
9a. Items 4 to 9 apply to the pages of the collection in the two sheets: "Link {name} to a page" and "Find a page for {name}". A result of Music Index keeps the sheet "From Music Index" of ADR 0163 items 4 to 11, with its check box "Link this page".

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.

### The Menu "Usual Role" (Finding 68)

10. The menu "Usual role" of a person starts with the group "In your feeds". It holds each pair of a group and a role of the list that a credit of the person has in the feeds of the collection. The pairs are in the sequence of the role list, one time each, with no difference of case.
11. A role that is in two groups, for example "Editor", shows its group in this group: "Editor (Cast)". A role that is not in the list is not in this group, and "Other role…" stays for it. The group "Music" and the other groups of ADR 0112 follow as now. A pair of item 10 also stays in its own group.
12. The core gives the pairs of item 10 with the person, as `credit_roles`. The UI does not read the feeds for them. With no pair, the menu has no group "In your feeds".

### The Key Search From A Person (Finding 69)

13. **Add a Nostr Key** on the page of a person opens "Find a Nostr profile" with the name of the person in the field, and Studio starts the search at once. From the page of a person, the sheet keeps its present parts, with no list "Your people".
14. The other places that open "Find a Nostr profile" keep an empty field.

### The Sheet "Correct The Feeds" (Findings 72 And 73)

15. The sheet shows a change only when the core finds at least one place for it in the selected feeds. A change with no place has no row. This changes ADR 0278 item 71.
    Operator choice (2026-12-11, finding 155): a feed is a selected feed until the user clears its row. A change thus keeps its row after the user clears the change.
15a. The core gives, for each feed of the sheet, each change that it can make there and its places, also for a change that is not selected. The UI selects the rows of item 15 and the lines of item 19 from this result and from the selections. A selection does not ask the core again. A change of the menu "Key" asks the core again.
16. The change "Picture and information address" becomes two changes, "Picture" and "Website". Each one has its own row by item 15. A person with no picture thus has no row "Picture".
17. Each line of a change names the action in neutral words, with no count:
    - "Nostr key": "Put their Nostr key into each credit"
    - "Payment address": "Pay their default address in each payment"
    - "Picture": "Put their picture into each credit"
    - "Website": "Put their website into each credit"
    - "Role": "Give their usual role to each credit with no role"
    - "Replace other addresses named "{name}"": the line of ADR 0278 item 71 stays, because it gives the address and the warning.
18. The key warning of ADR 0203 item 58 stays after the line of the change "Nostr key".
19. Each feed row names each place of a selected change and its action, one line each, for example "Track 4 "Lies": put their Nostr key". A change in the channel says "Release: put their Nostr key". A live item says "Live show "{title}": put their Nostr key". The core gives the places. The UI makes the words only.
20. A feed with no change after the selected changes is not in the list (ADR 0278 item 72 stays).
21. With no change left for any selected feed, the sheet says "Each selected feed is correct." and the primary button is disabled.
    Operator choice (2026-12-11, finding 155): while the sheet shows changes and none is selected, it says "Select a change to see its feeds."

## Invariants

- No feed rule in the UI (ADR 0065). The core gives the roles of item 10 and the places of items 15 and 19.
- No link without a selection by the user. A link to a page of the collection with a different name needs the confirmation of item 9.
- Each text names the person in neutral words, for example "their".

## Mechanical Guards

- A Node test of the model of the link sheet: the group of item 4 with a page that has the nickname, the fold count, and the confirmation only for a page from the fold.
- A Node test of the role menu choices: the group "In your feeds" first, with the roles of the person, and no group with no role.
- A Rust test and an API test: the person gives `credit_roles`, with a role in two groups and a role that is not in the list (items 10 to 12).
- A Rust test: the possible changes of a feed give no kind with no place, and give the channel, item and live item places of each kind (items 15, 15a and 19). A test for each kind.
- A Node test of the lines of items 17 and 19, and of the sheet with no change (item 21).
- A Node test of the model of the tab **Profile** with no rows "Credits" and "Payment addresses".

## Visual Checks

- The tab **Profile**, the link sheet with the fold closed, the confirmation, the menu "Usual role" and the sheet "Correct the Feeds", in Light and in Dark, at 1280 px and at 390 px. The sheet check at 390 px and at 761 px.

## Alternatives Considered

- A confirmation only, with no fold (finding 67). Not chosen: the operator selected the fold and the confirmation.
- Only the roles of the person and "More roles…" (finding 68). Not chosen: one more step for a new role.
- A count in each line of "Correct the Feeds" (finding 72). Not chosen by the operator.
- A field with the name that waits for **Find** (finding 69). Not chosen: the operator wants results with no typing.

## Consequences

- The tab **Profile** is shorter. The tabs **Credits** and **Payment** are the only place of their values.
- The link sheet needs the name match of item 4 in a model module. It is a display aid, not a feed rule.
- The correction preview of the core gives the change kinds and the places of each feed. The UI no longer uses `correctAvailable`.

## Non-Goals

- No change of the page "Check your feeds".
- No change of the role list of ADR 0112.
- No change of the sheet "From Music Index" of ADR 0163 items 4 to 11.
