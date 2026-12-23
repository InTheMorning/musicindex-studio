> Archived: superseded by [ADR 0386](../../adr/0386-the-inbox-and-link-requests.md) on 2026-12-23. ADR 0386 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0334: An Inbox Row Tells Who Sent The Claim, And People Rows Show Their Pages

- Status: Superseded by ADR 0386
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12 by the operator, through the orchestrator session, with ADR 0335.
- Proposed: 2026-12-12 by the main agent session, from UI finding 159 (the Inbox rows) and UI finding 162 (the People list) in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The mockups are in `.studio-dev/mockup-inbox-claims/` (not in Git). The review page of the mockups is the private artifact "Inbox claim mockups".
- Operator choice: 2026-12-12, from drawings in the questionnaire. The Inbox uses layout B: three groups by the relation of the other feed. **Accept All** is only in the group of your own feeds.
- Operator choice: 2026-12-12, from drawings in the questionnaire. A People row shows a marker for each page and each person feed, and an outline marker for each one that is missing. It shows **Link It** for a page with the same name and no link.
- Changes: [ADR 0330](0330-an-inbox-lists-the-links-that-wait-for-your-side.md) item 8 (the sections of the page and the place of **Accept All N…**). [ADR 0332](../../adr/0332-people.md) item 37 (the row of the section "People").
- Uses: [ADR 0333](0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md) item 7 for the summary line "{Role} · claim". [ADR 0356](0356-the-inbox.md) items 3, 10 and 13 for the proof read, **Decline** and the blocked row. [ADR 0332](../../adr/0332-people.md) items 19, 20 and 70 for no link without the user and no calculation in the UI. [ADR 0132](../../adr/0132-a-person-can-be-part-of-many-artists-and-labels.md) and ADR 0332 item 44 ("Linked artist and label pages") for the link of a person to a page. [ADR 0028](../../adr/0028-summary-lines-and-one-open-entry.md) for a fold.
- Bar: crosses modules (the core Inbox, the core People list and two pages of the UI). Without this record, an agent can put **Accept All** above a claim from a stranger. An agent can also calculate the relation of a feed in the UI.
- Changed by: [ADR 0335](../../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md), on 2026-12-12. Item 11: "No person feed" shows only for a person with no person feed and no linked page (operator choice of 2026-12-12). Item 13: the person feed markers show when ADR 0335 is built. Item 14: the hint gets a third sentence.

## Context

A row of "To confirm" shows two titles, the summary line and two buttons. The user cannot see who wrote the claim, what the proof is, or what Accept writes. A claim from a feed that the user does not know looks the same as a claim between two feeds of the user. **Accept All N…** at the top of the section accepts each row, also a claim from a stranger (UI finding 159).

The People list shows "Linked to {feed}" only when the person has a link. The user cannot see which people have no page. A person with a page of the same name and no link looks like a person with no page (UI finding 162). Middle Season in the collection "tj" is an example.

A person feed does not exist in Studio yet. UI finding 161 asks for one, and the suite decision is open with the orchestrator.

Terms:

- Relation: how the other feed of a claim is related to the collection. It is one of "own", "known" and "stranger". Project term, new.
- Proof line: the line of a row that tells what the hosted file of the other feed contains, and when Studio read it. Project term, new.

## Decision

### The Relation Of The Other Feed

1. The core gives each row of "To confirm" a relation:
    - Own: the other feed is in the collection.
    - Known: the other feed is not in the collection, and it shares one of these with the collection:
        - the host of its feed URL
        - a person of the collection in its credits
        - an address of a person of the collection in its value block.
    - Stranger: each other row.
2. The core finds the relation from two sources: the hosted file that it reads for ADR 0356 item 3, and the catalog and People of the collection. It makes no other network read. The UI calculates no relation (ADR 0332 item 70).
3. The core gives each row its facts as text lines, from the same data:
    - The host: "Feed on {host}, the host of N of your feeds", or "Feed on {host}. You have no feed on that host."
    - The people: "Credits {name} from your People list", or "No website, no Nostr key, no person in common with you".
    - The payees: "Its value block pays {names}", or "Its value block pays N addresses that are not yours".
    - A row with the relation "own" has no facts.

### The Groups Of "To confirm"

4. "To confirm" has three groups in this sequence. Each group has a heading with its count, and one lead sentence:
    - "From feeds you do not know · N": "Someone you do not know says that a feed of yours is part of their feed. **Check each fact before you accept.**"
    - "From feeds you know · N": "These feeds share a host, a person or a payee with you."
    - "Between your own feeds · N": "One of your feeds lists another of your feeds, but the second feed does not link back. **Accept** writes the link back after Review. **Decline** writes nothing. No payment changes."
5. A group with no row does not show. When "To confirm" is empty, ADR 0356 item 9 applies.
6. **Accept All N…** is only in the heading of "Between your own feeds", when that group has two rows or more. It opens the sheet "Accept N Links" of ADR 0356 item 11 with the rows of that group. The other groups have no **Accept All**.

### The Row

7. A row has these parts in this sequence:
    - The sentence and the summary line of ADR 0333 item 7, then **Decline** and **Accept** (primary).
    - The proof line: "Its hosted file names your page. Studio read it at {time}." and **Open Their Feed**, which opens the feed URL in the browser. The icon is a check in the success color for the relations "own" and "known", and a warning in the warning color for "stranger".
    - The facts of item 3, as a list.
    - The blocked line of ADR 0356 item 13, when the row has one.
    - The fold "What Accept and Decline do", with the two texts of item 8 side by side. Below 760 px, the two texts are in one column.
8. The core gives the two texts of the fold from the role and the kind of the link. For example, for an artist claim on a release: Accept: "Middle Season lists this release, and apps show Middle Season as its artist. Accept only if Middle Season made it. No payment changes." Decline: "Studio writes nothing. The release still names Middle Season, but apps show it only as a claim."
9. The fold is open in the group "From feeds you do not know". It is closed in the two other groups.
10. Below 520 px, **Decline** and **Accept** go to their own line below the summary line, at the right.

### The People Row

11. A row of the section "People" (ADR 0332 item 37) has a line of markers below the role line. The line "Linked to {feed}, {feed}" goes. The markers are:
    - "Artist page: {title}" or "Label page: {title}" for each linked publisher feed, with the dot of its role (ADR 0345 item 11).
    - "Person feed" for a person feed of the person.
    - "{title} has an artist page. Link It" (or "a label page") for a publisher feed of the collection with no link to the person. The normal name of the feed is the same as the nickname or the name of the person. The marker is an action button.
    - "No page" in outline, when the person has no linked page and no marker **Link It**.
    - "No person feed" in outline, when the person has no person feed.
12. **Link It** adds the feed to "Linked artist and label pages" of the person, as the add on the page of the person does (ADR 0332 item 44). It makes the same pending changes, and a feed write goes through Review. Each link has the user as its evidence (ADR 0332 item 19).
13. The markers "Person feed" and "No person feed" show only when Studio can make a person feed (UI finding 161). Until then, the row shows only the page markers of item 11.
14. Below the list, a hint gives the meaning of the two words: "An artist or label page is a feed of releases. A person feed is the feed of one person, with links to each feed that credits that person." The second sentence shows only with item 13.
15. The core gives the markers. The UI calculates no name match.

## Acceptance Criteria

Mechanical:

- A core test gives the relation "own", "known" for each of the three causes of item 1, and "stranger".
- A core test gives the fact lines of item 3 for a known row and a stranger row, and no fact for an own row.
- A Node test of the Inbox view model gives the three groups in the sequence of item 4, and hides an empty group (item 5).
- A Node test of the Inbox view model puts **Accept All** only on "Between your own feeds" with two rows or more (item 6).
- A Node test of the Inbox view model gives the fold open only in the group of item 9.
- A core test gives the marker **Link It** for a person with no link to a publisher feed of the same normal name. After the link, it gives no **Link It** (item 11).
- A core test gives "No page" only for a person with no linked page and no **Link It**.
- A Node test of the People view model gives no person feed marker while Studio has no person feed (item 13).

Visual:

- The Inbox with rows in the three groups, at 390 px, 761 px and the desktop width, in the dark and the light theme. **Decline** and **Accept** are not cut at 390 px.
- The People list with each marker of item 11 that applies, in the two themes and at 390 px.

## Consequences

- The core reads more of the hosted file that it already reads: the host, the credits and the value block. It makes no new network read.
- A user sees a claim from a stranger first, with a warning, and cannot accept it through **Accept All**.
- A person with a page of the same name gets a one-click link, and the user still selects it.

## Options Not Chosen

- Layout A: one list with a chip on each row. Not chosen by the operator: a stranger row can be among known rows, and **Accept All** covers each row.
- The date when Music Index first saw the other feed, as a fact. Not chosen now: the index does not give it. A Stophammer field is a suite request. A later ADR can add it.
- Only the markers of what exists on a People row. Not chosen by the operator: the user must see at once who has no page.

## Questions To The Operator

No question is open. The operator selected layout B and the People markers on 2026-12-12.
