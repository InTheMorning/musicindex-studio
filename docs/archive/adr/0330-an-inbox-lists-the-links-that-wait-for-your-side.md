> Archived: superseded by [ADR 0356](../../adr/0356-the-inbox.md) on 2026-12-21. ADR 0356 restates each live rule of this ADR, with the changes of ADR 0333, ADR 0334 and ADR 0335. Item N of ADR 0356 is item N of this ADR.

# ADR 0330: An Inbox Lists The Links That Wait For Your Side

- Status: Accepted
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12 by the operator, through the orchestrator session, with ADR 0331 and ADR 0332 in commit `b626eb3`. The label **Decline** of item 10 stays as written.
- Proposed: 2026-12-12 by the main agent session, from mockups 7 and 8 of the People in RSS mockups (`.studio-dev/mockup-people-rss/`, not in Git). The operator asked for an inbox of link requests on 2026-12-12.
- Operator choice: 2026-12-12, from drawings in the questionnaire. The row Inbox is above People. Accept opens a short sheet before the write.
- Operator choice: 2026-12-12, through the orchestrator session, for question 1 of the [suite note](../../notes/2026-12-12-link-requests-advice-for-the-suite.md). It replaces the questionnaire choice that a request starts on "Anonymous (a new key)". A Nostr request uses the key of the master publisher feed of the user, and the Music Index path stays anonymous. [ADR 0331](../../adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) (Proposed) gives the request sheet.
- Changes: [ADR 0332](../../adr/0332-people.md) item 36 (the sequence of the bottom group).
- Uses: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 6, 7 and 55 for the two sides of a link and the same `rel` on each side. [ADR 0345](../../adr/0345-catalog-and-overview.md) items 7, 22 and 23 for the roles of a link. [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) for one page of each role. [ADR 0251](../../adr/0251-review-writes-the-two-sides-of-a-changed-link.md) for a link inside the collection.
- Uses: [ADR 0288](../../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) for the start step. [ADR 0057](../../adr/0057-the-private-network-guard-of-the-server.md) for each read on a server. [ADR 0329](../../adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md) item 1 for the page list. [ADR 0332](../../adr/0332-people.md) items 19 and 70 for no link without the user and no calculation in the UI.
- Uses: Stophammer ADR 0129 for the `waiting_link` rows of `GET /v1/feed-problems`.
- Corrected: 2026-12-12 by the main agent session, before the build. The accepted text read the waiting links from `GET /v1/feeds/{guid}?include=publisher`. That read gives only the links that the feed itself declares (Stophammer `src/query.rs`, `publisher_row_target`), so it cannot give a waiting link. Item 1, the context and the first consequence now name `GET /v1/feed-problems` of Stophammer ADR 0129. The two kinds of item 1 and each other item stay the same.
- Bar: crosses modules (the shell, the core links and the Music Index client), and it depends on a suite decision. Without this record, an agent can put the row in a different place, or let Accept write with no review.
- Revised: 2026-12-12 by the operator, through the orchestrator session, after the live Inbox walk with the collection "tj". That collection has 14 links between two of its feeds with one side only. They were written outside Studio before Studio managed the feeds. Item 2 and the term "Waiting link" changed. Before the revision, a link between two feeds of the collection was never a waiting link.
- Changed by: [ADR 0333](../../adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md), on 2026-12-12. Item 8: the summary line of a row gives the role word and "· claim", for example "Label · claim".
- Changed by: [ADR 0334](../../adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md), on 2026-12-12. Item 8: "To confirm" has three groups by the relation of the other feed, and **Accept All N…** is only in the group "Between your own feeds".
- Changed by: [ADR 0335](../../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md), on 2026-12-12. Item 16: a link to a person no longer waits for #800. ADR 0335 gives the person feed, and musicindex ADR 0144 gives the format.

## Context

A link between a release and an artist, label or publisher page has two sides. The release names the page in `podcast:publisher`, and the page lists the release in a channel `podcast:remoteItem`, with the same `rel` (ADR 0327 items 6, 7 and 55). When the two feeds are in one collection, Review writes the two sides (ADR 0251). A link that a different tool wrote before Studio managed the feeds can have one side only. When the other feed is in a different collection or in a different tool, one side waits. The user does not know that it waits.

On 2026-12-12 the operator asked for an inbox of requests to confirm a link. Each request has an Accept for the second side. The mockups 7 and 8 show the row, the page, the sheet "Accept the Link" and a sheet that sends a request.

Music Index calculates the two sides of each publisher link. A read of `GET /v1/feed-problems?guid={guid}` gives one `waiting_link` row for each link that a different feed declares and that this feed does not declare (Stophammer ADR 0129). The `direction` of the row tells which side this feed must write. Thus Studio can find a link that waits for its side with no message.

A request that a person sends needs a request form and a transport that each tool of the suite can read. That is a suite decision. This ADR does not make it. The person links of the draft "People In RSS" (musicindex-research `abe175e`) need namespace discussion #800, which has no pull request. This ADR does not include them.

Terms:

- Waiting link: a feed has a link to a feed of the collection, and the feed of the collection does not have the other side. The first feed can be outside the collection or in it. Project term, new.
- Inbox: the destination that lists the waiting links. Project term, new.

## Decision

### The Waiting Links

1. The core finds the waiting links of two kinds from Music Index:
    - A release outside the collection names a page of the collection. The read of the page gives a `waiting_link` row with the direction `music_to_publisher`.
    - A page outside the collection lists a release of the collection. The read of the release gives a `waiting_link` row with the direction `publisher_to_music` or `publisher_to_playlist`.
    - The core ignores a row with a `track_guid`, a `kind` or a `direction` that it does not know.
2. A link between two feeds of the collection is a waiting link when the hosted file of one feed does not have its side, and Studio has no pending change that writes that side. Accept writes the missing side through Review (ADR 0251), as for a link from outside. Decline is as for a link from outside. A link that Review writes has its two sides, so it does not show.
3. Before the core gives a waiting link, it reads the hosted file of the other feed and finds the side of that link in it. A link that the file does not have is not shown, because the index can be old. The proof of a link is the public feed, not the index.
4. The core reads the index and the files at the start step (ADR 0288) and when the user selects **Refresh** on the Inbox page. Each read on a server follows ADR 0057. Studio makes no request to a Nostr relay for the Inbox.
5. The core gives each waiting link with its two feeds and its state. It also gives the roles from the `rel` of the other side and the time of the read. The UI calculates nothing (ADR 0332 item 70).

### The Row In The Left Panel

6. The bottom group of the left panel starts with **Inbox**, with the Lucide icon `inbox`. The sequence is Inbox, People, File hosts, Settings, then Lock Studio. The other rows of ADR 0332 item 36 keep their places after these rows.
7. The row shows the count of the waiting links in "To confirm" with the class `count badge`. When the count is 0, the row shows no count.

### The Inbox Page

8. The page has these sections in this sequence:
    - "To confirm": one row for each waiting link. The row gives a sentence, for example "Harbor Records names Night Ferry as artist of Salt Flats", and a summary line with the kind of the other feed and the roles. It has **Decline** and **Accept** (primary). When the section has two rows or more, it starts with **Accept All N…**.
    - A closed fold "Not shown: N". It holds each declined link and each link that the index gives and that the hosted file does not have, with the cause.
9. When "To confirm" is empty, the page says "No link waits for your side."
10. **Decline** writes no feed. It moves the link into the fold with the cause "Declined". The fold has **Show Again** for a declined link.

### Accept

11. **Accept** opens the sheet "Accept the Link". **Accept All N…** opens the sheet "Accept N Links" with the same content for each link. The sheet shows the two sides: the side that the other feed has, and the side that your feed gets. It has the roles of the link as check boxes. The user can clear a role, as ADR 0345 item 23 lets.
12. The primary button of the sheet is **Review in N Feeds**. It puts the side of each accepted link into the draft of your feed and opens Review. Review writes the feed and sends the podping, as for each other change.
13. For a waiting link of the second kind in item 1, the side is a `podcast:remoteItem` in `podcast:publisher` of the release. A release has one page for each role (ADR 0257). When the release already has a page for a role of the link, the row names that page and has no **Accept**. It keeps **Decline**.
14. Accept changes no value block and no split.

### Later Parts

15. The Inbox reads no Nostr message. The section of the links that wait for the other side and the sheet that sends a request are in ADR 0331. The first side of a link in a public feed is the anonymous request: the Inbox of the other user finds it through Music Index, with no sender identity.
16. A link to a person (a credit with `feedGuid`, a person feed and `rel="member"`) waits for #800 and for a person feed in Studio.

## Acceptance Criteria

Mechanical:

- A core test gives the two kinds of item 1 from index rows of a test server. A core test gives a waiting link for a link inside the collection with one hosted side, and none when the draft of the own feed has the side (item 2).
- A core test gives no waiting link when the hosted file of the other feed does not have its side (item 3).
- A core test gives no **Accept** for a link of the second kind when the release has a page for its role (item 13).
- A core test puts the side of an accepted link into the draft, with the `rel` that the user kept, and changes no value block (items 12 and 14).
- A Node test of the shell model gives the sequence of item 6 and the count of item 7.
- `tools/pages.json` has an entry for the Inbox page, and `page-list.test.mjs` passes (ADR 0329 item 1).

Visual:

- The row Inbox and its count in the left panel, at 390 px, 761 px and the desktop width, in the dark and the light theme.
- The Inbox page with rows, with no row, and with the fold open.
- The sheet "Accept the Link" and the sheet "Accept N Links".

## Consequences

- At each start, Studio makes one index read for each page and each release of the collection, and one read for each hosted file of a waiting link. Inference: for a collection of 40 feeds, this is 40 index reads. The node does not fetch a feed for this route (Stophammer `docs/API.md`).
- A link that another tool writes becomes visible to the user before the user writes the other side.
- The Inbox works with Music Index only. A user with no network sees an empty Inbox and the time of the last read.

## Options Not Chosen

- Inbox below People. Not chosen by the operator: the count is easier to see first.
- One click writes the feed. Not chosen by the operator: each write of a public feed keeps one review.
- A sheet button that writes the feed directly ("Write Your Feed" in mockup 8a). Not chosen: Review already writes the two sides, the podping and the announcement choice, and a second write path is a changed copy of it.
- Messages first. Not chosen: the index already gives the waiting links of publisher feeds, and the request form is a suite decision.
- A Nostr request from a new random key. Not chosen by the operator on 2026-12-12: the Music Index path is the anonymous path, and a Nostr request names its sender.

## Questions To The Operator

No question is open. Item 10 uses the label **Decline**. Mockup 7 had "Not Me", but a page is not a person. The operator accepted the label with this ADR on 2026-12-12.
