> Archived: superseded by [ADR 0386](../../adr/0386-the-inbox-and-link-requests.md) on 2026-12-23. ADR 0386 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0356: The Inbox

- Status: Superseded by ADR 0386
- Date: 2026-12-21
- Owner: operator
- Accepted: 2026-12-21. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0330 had three "Changed by" lines, the limit of that decision, and [ADR 0357](../../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) changes its items 7 and 8. This ADR makes no new decision. It restates each live rule of ADR 0330 with the changes of ADR 0333, ADR 0334 and ADR 0335.
- Supersedes: [ADR 0330](0330-an-inbox-lists-the-links-that-wait-for-your-side.md), An Inbox Lists The Links That Wait For Your Side.
- Changes: [ADR 0332](../../adr/0332-people.md) item 36. The bottom group of the left panel starts with **Inbox**, then People (item 6).
- Changed by: [ADR 0357](../../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 9 and 10, on 2026-12-21. Item 7: the count also has the rows of "To repair". Item 8: the page starts with the section "To repair".
- Uses: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 6, 7 and 55 for the two sides of a link and the same `rel` on each side. [ADR 0345](../../adr/0345-catalog-and-overview.md) items 7, 22 and 23 for the roles of a link. [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) for one page of each role. [ADR 0251](../../adr/0251-review-writes-the-two-sides-of-a-changed-link.md) for a link inside the collection.
- Uses: [ADR 0288](../../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) for the start step. [ADR 0057](../../adr/0057-the-private-network-guard-of-the-server.md) for each read on a server. [ADR 0329](../../adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md) item 1 for the page list. [ADR 0332](../../adr/0332-people.md) items 19 and 70 for no link without the user and no calculation in the UI.
- Uses: [ADR 0331](0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) for the links that wait for the other side and the request sheet. [ADR 0333](0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md) item 7, [ADR 0334](0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md) items 1 to 10 and [ADR 0335](../../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) items 13, 14 and 19. Items 8 and 16 restate their changes of ADR 0330. The three ADRs stay current for their other rules.
- Uses: Stophammer ADR 0129 for the `waiting_link` rows of `GET /v1/feed-problems`.
- Source: the archived ADR 0330 keeps its context, its corrections, its revision of item 2, its alternatives and the operator choices of 2026-12-12.

## Context

A link between a release and an artist, label or publisher page has two sides. The release names the page in `podcast:publisher`, and the page lists the release in a channel `podcast:remoteItem`, with the same `rel` (ADR 0327 items 6, 7 and 55). A link can have one side only. The user does not know that the other side waits.

Music Index calculates the two sides of each publisher link. A read of `GET /v1/feed-problems?guid={guid}` gives one `waiting_link` row for each link that a different feed declares and that this feed does not declare (Stophammer ADR 0129). The `direction` of the row tells which side this feed must write.

Terms:

- Waiting link: a feed has a link to a feed of the collection, and the feed of the collection does not have the other side. The first feed can be outside the collection or in it. Project term.
- Inbox: the destination that lists the things from Music Index that wait for a decision of the user. Project term.

## Decision

The item numbers are the item numbers of ADR 0330.

### The Waiting Links

1. The core finds the waiting links of two kinds from Music Index:
    - A release outside the collection names a page of the collection. The read of the page gives a `waiting_link` row with the direction `music_to_publisher`.
    - A page outside the collection lists a release of the collection. The read of the release gives a `waiting_link` row with the direction `publisher_to_music` or `publisher_to_playlist`.
    - The core ignores a row with a `track_guid`, a `kind` or a `direction` that it does not know.
2. A link between two feeds of the collection is a waiting link when two conditions apply. The hosted file of one feed does not have its side. Studio has no pending change that writes that side. Accept writes the missing side through Review (ADR 0251), as for a link from outside. Decline is as for a link from outside. A link that Review writes has its two sides, so it does not show.
3. Before the core gives a waiting link, it reads the hosted file of the other feed and finds the side of that link in it. A link that the file does not have is not shown, because the index can be old. The proof of a link is the public feed, not the index.
4. The core reads the index and the files at the start step (ADR 0288) and when the user selects **Refresh** on the Inbox page. Each read on a server follows ADR 0057. Studio makes no request to a Nostr relay for the Inbox.
5. The core gives each waiting link with its two feeds and its state. It also gives the roles from the `rel` of the other side and the time of the read. The UI calculates nothing (ADR 0332 item 70).

### The Row In The Left Panel

6. The bottom group of the left panel starts with **Inbox**, with the Lucide icon `inbox`. The sequence is Inbox, People, File hosts, Settings, then Lock Studio. The other rows of ADR 0332 item 36 keep their places after these rows.
7. The row shows the count of the waiting links in "To confirm" with the class `count badge`. When the count is 0, the row shows no count.

### The Inbox Page

8. The page has these sections in this sequence:
    - "To confirm": one row for each waiting link, in the three groups of ADR 0334 items 4 and 5. A row has the parts of ADR 0334 items 7 to 10. Its summary line gives the kind of the other feed, then the role word and "· claim", for example "Album · Label · claim". The kind of a music feed follows musicindex ADR 0080 R-WORD-1. When Studio did not read the other feed and has no kind for it, the line starts with the role word (ADR 0333 item 7 gives the form of the role word and of "· claim"). It has **Decline** and **Accept** (primary). **Accept All N…** is only in the heading of the group "Between your own feeds", when that group has two rows or more. Its sheet has only the rows of that group (ADR 0334 item 6).
    - The section of the links that wait for the other side (ADR 0331).
    - A closed fold "Declined: N". It holds each declined link, with the cause. It does not show when it has no row. Operator choice, 2026-12-22 ([finding 202](../../reviews/2026-11-23-ui-findings.md)): a link that the index gives and that the hosted file does not have gets no row on the page, as item 3 gives. The shell writes one log line for each such record. A feed of the index that is not a page becomes no row.
9. When "To confirm" is empty, the page says "No link waits for your side."
10. **Decline** writes no feed. It moves the link into the fold with the cause "Declined". The fold has **Show Again** for a declined link.

### Accept

11. **Accept** opens the sheet "Accept the Link". **Accept All N…** opens the sheet "Accept N Links" with the same content for each link. The sheet shows the two sides: the side that the other feed has, and the side that your feed gets. It has the roles of the link as check boxes. The user can clear a role, as ADR 0345 item 23 lets.
12. The primary button of the sheet is **Review in N Feeds**. It puts the side of each accepted link into the draft of your feed and opens Review. Review writes the feed and sends the podping, as for each other change.
13. For a waiting link of the second kind in item 1, the side is a `podcast:remoteItem` in `podcast:publisher` of the release. A release has one page for each role (ADR 0257). When the release already has a page for a role of the link, the row names that page and has no **Accept**. It keeps **Decline**.
14. Accept changes no value block and no split.

### Other Parts

15. The Inbox reads no Nostr message. The section of the links that wait for the other side and the sheet that sends a request are in ADR 0331. The first side of a link in a public feed is the anonymous request: the Inbox of the other user finds it through Music Index, with no sender identity.
16. A person feed outside the collection that lists a release of the collection is a claim in the Inbox. ADR 0335 items 13 and 14 give its row and its **Accept**. ADR 0335 item 19 gives the condition: Studio reads no person feed claim before Stophammer indexes person feeds.

## Invariants

- The proof of a link is the public feed, not the index (item 3).
- Each write of the Inbox goes through Review (item 12).
- Accept changes no value block and no split (item 14).

## Consequences

- At each start, Studio makes one index read for each page and each release of the collection. It also makes one read for each hosted file of a waiting link. The node does not fetch a feed for this route (Stophammer `docs/API.md`).
- A link that another tool writes becomes visible to the user before the user writes the other side.
- The Inbox works with Music Index only. A user with no network sees an empty Inbox and the time of the last read.

## How This Decision Is Checked

The acceptance criteria of ADR 0330 stay the criteria of items 1 to 14. This record changes no test.

Mechanical:

- `crates/core/tests/inbox.rs` has the core tests of the waiting links, the proof read, the blocked row and Accept (items 1 to 3 and 12 to 14).
- `crates/api/ui-tests/inbox.test.mjs` has the tests of the sequence of item 6 and the empty text of item 9. Its count test proves that the row shows a given count and shows no count at zero. It does not prove the source of the count (item 7). Its **Accept All N…** test proves which group gets the button. It does not prove that the button is in the heading (item 8).
- `tools/pages.json` has an entry for the Inbox page, and `page-list.test.mjs` examines the list (ADR 0329 item 1).

This record names the test files. It did not examine each test body again. A claim that one test proves one item needs a read of that test.

Visual:

- The row Inbox and its count in the left panel, at 390 px, 761 px and the desktop width. Each width uses the dark and the light theme.
- The Inbox page with rows, with no row, and with the fold open.
- The sheet "Accept the Link" and the sheet "Accept N Links".

## Item Map

| ADR 0330 | This ADR |
| --- | --- |
| Items 1 to 7 | 1 to 7, with no change |
| Item 8 | 8 (changed: ADR 0333 item 7, the summary line. ADR 0334 items 4 to 10, the groups, the row parts and the place of **Accept All N…**. The section of ADR 0331 has its place in the sequence) |
| Items 9 to 15 | 9 to 15, with no change |
| Item 16 | 16 (changed: ADR 0335 items 13, 14 and 19, a person feed claim) |
