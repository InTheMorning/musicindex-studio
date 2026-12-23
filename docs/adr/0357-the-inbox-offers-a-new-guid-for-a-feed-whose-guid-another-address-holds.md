# ADR 0357: The Inbox Offers A New GUID For A Feed Whose GUID Another Address Holds

- Status: Accepted
- Date: 2026-12-21
- Owner: operator
- Accepted: 2026-12-21 by the operator, from mockups a to d in `.studio-dev/guid-repair/` (not in Git) and two questionnaires. The operator selected the Inbox as the place, "Give a new GUID" as the first action and no typed title for a GUID that the repair changes.
- Technical choices: items 2 to 5, 7, 12 to 17 and 20 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0356](../archive/adr/0356-the-inbox.md) items 7 and 8. The count of the row Inbox also has the rows of "To repair" (item 9). The Inbox page starts with the section "To repair" (item 10).
- Changes: [ADR 0249](../archive/adr/0249-studio-strongly-discourages-a-feed-guid-change.md) items 3 and 4. A GUID change of this repair needs no typed title (items 18 and 19).
- Uses: [ADR 0368](0368-feed-types-and-feed-identity.md) for the GUID of a feed from its address. [ADR 0377](0377-recipients-wallets-and-splits.md) items 67 to 77 for a change set. [ADR 0369](0369-review-and-write.md) for the two sides of a link. [ADR 0322](0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 5 to 12 for two files of the collection with the same GUID.
- Uses: [ADR 0388](0388-feed-check.md) for the Notice "Music Index has another address". [ADR 0382](0382-feed-moves-retirement-and-copies.md) for a move. [ADR 0363](0363-the-server-sign-in-and-sessions.md) for each read on a server. [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) for a `manual` file host.
- Uses: Stophammer ADR 0088 for `GET /v1/feeds/by-url`, and Stophammer ADR 0058 for a copy.
- Revised: 2026-12-21. The section "Open Points" has the answers of the Stophammer session. No item changed.
- Bar: crosses modules (the Music Index client, the Inbox core, the write guard and the found list), and opposite choice by mistake. [ADR 0368](0368-feed-types-and-feed-identity.md) stops each GUID change at the write. Without this record, an agent keeps the typed title for the repair, or changes a GUID with no check of the public feed.

## Context

A person moves releases from a host such as Wavlake to a file host of their own. The new file keeps the `podcast:guid` of the old feed, and the old feed stays on the old host. One GUID then names two feeds at two addresses.

Music Index keeps the first address as the source of the GUID. It stores the second address as a copy and refuses its content (Stophammer `src/db.rs`, `classify_submission`). Thus Music Index and the apps show the old feed, and a change to the new file has no effect.

Studio does not show this condition at the configuration of a file host. `feeds_by_url` in `crates/core/src/musicindex.rs` drops each answer of `GET /v1/feeds/by-url` that is not a `feed_url` match. The feed check gives the Notice "Music Index has another address" ([ADR 0388](0388-feed-check.md)), and its sheet offers a redirect or a request to the operator of Music Index. It does not offer a new GUID.

Studio can make a GUID from an address (`podcast_guid_for_url` in `crates/core/src/guid.rs`). It has no operation that changes the GUID of a hosted feed. It also has no operation that corrects each link to that feed in the other feeds of the collection.

The operator asked for the detection, for the repair with a new GUID from the address and for correct links in the collection. The operator also asked for a notice at the configuration of a file host.

Terms:

- Held GUID: a feed of the collection has a `podcast:guid` that Music Index holds for a feed at a different address. The feed at that address continues to give that GUID. Project term, new.
- Held address: the address at which Music Index holds that GUID. Project term, new.

## Decision

### The Detection

1. The core reads `GET /v1/feeds/by-url` with the public address of a feed. A `copy` match with the GUID of the hosted file is a candidate. The core then reads the held address from `GET /v1/feeds/{guid}`.
2. Before the core gives a held GUID, it reads the feed at the held address. The candidate is a held GUID only when that feed gives the same `podcast:guid`. The proof is the public feed, not the index, as [ADR 0386](0386-the-inbox-and-link-requests.md) item 3 says for a link.
3. A candidate is not a held GUID in each of these conditions. The Notice of [ADR 0388](0388-feed-check.md) stays for them.
    - The held address gives no feed, or it gives a different GUID.
    - The held address redirects to the address of the collection feed, or its feed names that address in `itunes:new-feed-url`. This is a move ([ADR 0382](0382-feed-moves-retirement-and-copies.md)).
    - The held address is the address of a feed of the collection. ADR 0322 items 8 to 12 give that condition.
    - The GUID is the UUID v5 of the address of the collection feed. The collection feed is then the source of the GUID, and a new GUID from the address is the same GUID.
4. The core does these reads at the start step and at **Refresh** of the Inbox, with the reads of [ADR 0386](0386-the-inbox-and-link-requests.md) item 4. It also does them for each found file of a file host search that has a public address. Each read on a server follows [ADR 0363](0363-the-server-sign-in-and-sessions.md).
5. The core gives each held GUID with its feed and the address of that feed. It also gives the held address, the host of the held address and the time of the read. The UI calculates nothing.

### The Found List Of A File Host

6. A row of the found list with a held GUID shows the mark "GUID held elsewhere" and the line "Music Index holds this GUID at {held address}".
7. When one row or more has that mark, a warning shows above the list. It stays after **Add N to Studio**.
    - Title: "{n} {type word} have a GUID that another address holds". The type word is the plural type word of the rows when they have one type, for example "releases". For different types the word is "feeds".
    - Text: "Music Index holds each of these GUIDs at a different address. Apps use the feed at that address, and they do not read your file. Add them to Studio. The Inbox then offers a repair."
    - After the add, the warning has the button **Open the Inbox**.
8. The start selection of the found list does not change. A file with a held GUID starts selected as each other file.

### The Inbox

9. The count of the row Inbox is the count of the waiting links in "To confirm" plus the count of the rows in "To repair".
10. The Inbox page starts with the section "To repair" when that section has a row. The section has one group with the heading "A GUID that another address holds" and this hint: "One GUID names one release. **Give a New GUID** makes your file a separate release and corrects the links in your pages after Review. **Keep the GUID** writes nothing. Use it when you remove the release at the other address." When the group has two rows or more, its heading has **Give All N a New GUID…**.
11. A row has these parts in this sequence:
    - The sentence "{title} has a GUID that a feed on {host} holds", and the type line of the feed.
    - **Keep the GUID** and **Give a New GUID** (primary). Below 520 px they go to their own line, as [ADR 0386](0386-the-inbox-and-link-requests.md) item 18 says.
    - The proof line with the warning icon: "Music Index holds this GUID at {held address}. Apps play that feed and do not read your file at {address}. Studio read it at {time}."
12. **Keep the GUID** writes no feed. It moves the row into the fold "Declined: N" of [ADR 0386](0386-the-inbox-and-link-requests.md) item 10 with the cause "You keep the GUID". The fold has **Show Again** for that row. Operator choice, 2026-12-22 (finding 202): the fold has the name "Declined: N".
13. A row leaves "To repair" when the hosted file of the feed no longer gives the held GUID. It also leaves when a condition of item 3 applies.

### The Sheet

14. **Give a New GUID** opens the sheet "Give {title} a New GUID". **Give All N a New GUID…** opens the sheet "Give N {type word} a New GUID" for each row of the group. The sheet has these parts:
    - "What changes": the count of feeds that get a new GUID, with the line "Studio makes each GUID from the address of the file. The tracks keep their GUIDs." Then the count of links that follow. Each feed of the collection that has such a link gets one line with its count.
    - "What Studio cannot change": "Links in pages of other people. A playlist or a split of a different person continues to name the feed at the other address." and "The feed at the other address. It stays with the old GUID. Apps show the two feeds until you remove one."
    - The line "Nothing is written now. Review shows each change before the write."
    - **Back** and the primary button **Review in N Feeds**, as [ADR 0386](0386-the-inbox-and-link-requests.md) item 20 names it. N is the count of feeds with a change.
15. The core gives the counts and the lines of the sheet from the same plan that item 17 applies. The UI calculates nothing.

### The New GUID And The Links

16. The new GUID is the GUID that a new feed at the public address of the file gets ([ADR 0368](0368-feed-types-and-feed-identity.md) item 5): the UUID v5 of the address, or a random UUID v4 on a `manual` file host that changes file names. Each item keeps its GUID.
17. The core changes the `feedGuid` of a `podcast:remoteItem` in each draft of the collection, at each place of a feed where the element can be. These rules select the links:
    - A link with a `feedUrl` equal to the address of the collection feed changes.
    - A link with no `feedUrl` changes.
    - A link with a `feedUrl` equal to the held address does not change. It names the feed at the other address.
    - A link with a different `feedUrl` does not change, and the sheet names it in a line "Not changed: {count} links with a different address".
    - The `feedUrl` and the `itemGuid` of a link do not change.
    - The two sides of a link between two feeds of the collection change together ([ADR 0369](0369-review-and-write.md)).
18. **Review in N Feeds** puts the new GUID and the changed links into the drafts as one change set ([ADR 0377](0377-recipients-wallets-and-splits.md) items 67 to 77) and opens Review. Discard of the change set puts each value back.
19. Review of a feed with a GUID change of this repair shows the panel "This write changes the GUID" of [ADR 0368](0368-feed-types-and-feed-identity.md) item 11. The panel has the two GUIDs, the consequences and **Keep the Old GUID**. The panel has no field for the title, and the write button is on. The draft keeps a mark of the repair with the new GUID. The core accepts the write with no typed title only when the GUID of the draft is the GUID of that mark. Each other GUID change keeps ADR 0368 items 11 and 12, and a grant write keeps ADR 0368 item 13.
20. **Keep the Old GUID** in that panel puts back the GUID of that feed and each link that item 17 changed for it.
21. After the write, the known GUID of the feed is the new GUID ([ADR 0368](0368-feed-types-and-feed-identity.md) item 9). The write sends the podping as each other write.

## Alternatives Considered

- A notice row on Overview and a sheet with one select menu for each feed (mockups b and c). Not chosen by the operator: the Inbox already lists what waits for a decision.
- A Warning in the feed check of each feed with one button. Not chosen: a person with many feeds repairs them one at a time.
- A typed title for each feed, or one typed word for the repair. Not chosen by the operator: the sheet names each feed, and Review shows each change.
- A new GUID with no read of the held address. Rejected: the index can be old. A GUID change for a feed that the other host removed makes a new fault.
- A change of each link with the old GUID, also with the held address in `feedUrl`. Rejected: such a link names the other feed, and the person can want that link.

## Consequences

- At each start, Studio makes one more index read for each feed of the collection that has a public address. A candidate adds one index read and one read of the held address.
- A person who moved feeds from another host sees the fault after the file host search and in the Inbox. One action repairs all feeds.
- After the write, the file is a new feed with no history in the apps. Payments and playlists of other people that name the old GUID continue to go to the feed at the other address.
- The pending GUID change stays a change that the core guards. Only the mark of the repair removes the typed title, and only for the GUID that the repair made.

## Invariants

- Studio changes no GUID without **Give a New GUID** and Review.
- The proof of a held GUID is the feed at the held address, not the index.
- An item GUID does not change.

## Open Points

- Stophammer has no route that lists the copies of a host. Studio reads `GET /v1/feeds/by-url` for each feed.
- The behavior of Music Index after a copy address gives a new GUID, from the Stophammer session on 2026-12-21 (Stophammer `81cda44`, through the orchestrator session):
    - The node indexes the address as a new feed when no record holds the new GUID (`classify_submission` in Stophammer `src/db.rs`). The admission rules of a new feed apply.
    - `GET /v1/feeds/by-url` then gives the new GUID with a `feed_url` match, so the detection of item 1 stops and item 13 applies.
    - The node does not remove the copy row of the old GUID. This is a Stophammer defect that is not corrected. No rule of this record uses that row after the repair.
    - The node reads the address again only after a podping that arrives through gossip. A podping that goes only to Hive possibly does not arrive. The Stophammer session did not examine this caution again.
    - No committed test proves the full sequence. The first task examines it with a test node before the UI work.
- Stophammer adds no host read now. If the start step is slow with a large collection, the main session sends the measurement to the orchestrator session.
- The first report of this fault came from a page on `headstarts.uk` that the main session could not read (HTTP 403). The real feeds of that publisher are not examined.

## Checks

Mechanical:

- A Rust test of the Music Index client: a `copy` answer of `GET /v1/feeds/by-url` gives its match kind and GUID, and `feeds_by_url` still gives only a `feed_url` match (item 1).
- A core test: a candidate is a held GUID when the held address gives the same GUID. It is none for each of the four conditions of item 3.
- A core test: the plan of item 17 for a collection with a release, an artist page, a publisher page and a playlist. It changes each link with the own address or with no `feedUrl`. It keeps a link with the held address, counts a link with a different address, and keeps each `itemGuid`.
- A core test: the new GUID is the UUID v5 of the public address, and a `manual` file host that changes file names gives a UUID v4 (item 16).
- A core test: a write with the mark of the repair and its GUID passes with no typed title. A write with the mark and a different GUID stops. A grant write stops (item 19).
- A core test: Discard of the change set, and **Keep the Old GUID**, put back the GUID and each changed link (items 18 and 20).
- An API test: the found list gives the mark and the held address of a file (item 6).
- A Node test of the Inbox model: the count of item 9, the section and the group button of item 10, and the row parts of item 11.
- A Node test of the found list model: the title of item 7 for one type and for different types.

Visual:

- The found list with the warning and the marks, before and after the add, at 1280 px and at 390 px.
- The Inbox with "To repair", with one row and with three rows, at 1280 px and at 390 px, in the dark and the light theme.
- The sheet for one feed and for three feeds, at 1280 px and at 390 px.
- The panel "This write changes the GUID" of a repair in Review, at 1280 px and at 390 px.
