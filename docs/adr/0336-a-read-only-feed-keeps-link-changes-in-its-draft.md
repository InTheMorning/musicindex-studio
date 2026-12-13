# ADR 0336: A Read-Only Feed Keeps Link Changes In Its Draft

- Status: Proposed
- Date: 2026-12-12
- Owner: operator
- Proposed: 2026-12-12 by the main agent session, from UI finding 164 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The mockups of the Review step are in `.studio-dev/mockup-f164/` (not in Git).
- Operator decision: 2026-12-12, through the orchestrator session, option B of finding 164. A read-only release and a read-only page keep link changes in their drafts, as they keep the other edits. Review asks for the file host before the upload ([ADR 0299](0299-feed-moves-and-retirement.md) item 19). A missing connector does not disable these controls: the Artist, Label and Publisher selects, **New Artist Page…**, **Find an Artist Page** and the Role field of a read-only page.
- Changes: [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 5 (a feed of a link can be read-only).
- Uses: [ADR 0299](0299-feed-moves-and-retirement.md) items 15 to 21 for the draft, the Review choices and the connection of a read-only feed. [ADR 0251](0251-review-writes-the-two-sides-of-a-changed-link.md) items 1 to 8 for the rows "Also write" and the write order. [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 2 to 6 for the fields of a release. [ADR 0321](0321-catalog-and-overview.md) items 8 and 13 for the roles of a page. [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) item 30 for a link to a feed on a `manual` file host.
- Bar: crosses modules (the core link checks, the API routes, the release editor, the page editor, Catalog and Review). An agent can put back a connector check by mistake without this record, because ADR 0327 item 5 had one.

## Context

- The operator added the feed "Matt Finlay" of `phafe.com` and its releases to the collection "test". The feeds have no connector, so they are read-only (ADR 0299 items 15 to 19).
- On the release "Government Approved (EP) [432Hz]", the Artist select did nothing. ADR 0327 item 5 said that each feed of a link is on a connected host, and that Studio does not offer a read-only release. The core refused a link with a feed that has no connector (`PublisherErrorKind::ReadOnly`, code `read_only`). The UI disabled each link control of a read-only feed, and did not tell why.
- But ADR 0299 item 16 gives a read-only feed the same fields as a connected feed. The title and the description of the release accepted edits, and only the link fields did not.
- From the release, the user thus could not give "Matt Finlay" the artist role. The user also could not find an artist page on Music Index or make a new artist page.
- Many places in the code examine the connector: `link`, `list_on_page`, `name_on_release`, `linked_releases`, the release credits, **Add Releases**, the Catalog page changes and the API `check_mediums`. The UI filters read-only pages out of the page lists (`writablePages`, the search of **Find an Artist Page**, the Catalog destinations).

## Decision

### What The Draft Of A Read-Only Feed Keeps

1. The draft of a read-only feed (ADR 0299 item 17) keeps each link change, as it keeps the other edits. A link change is one of these:
   - A new link, a removed link, or a change of the roles of a link.
   - A change of the roles of a page (ADR 0321 item 13).
   - A change of the artist, the label or the publisher of a release, of the release alias, or **Remove the Others** (ADR 0257).
   - **Add Releases** of an artist page.
   - A Catalog move or a gather (ADR 0321).
2. One feed of a link, or the two feeds, can be read-only. The core and the API do not refuse a link change because a feed has no connector. A link change on a read-only feed starts its draft from the last public read (ADR 0299 item 17).
3. This changes ADR 0327 item 5. The sentence "Each of the two feeds is on a connected host." is replaced by "A feed of a link can be read-only (ADR 0336)." The sentence "Studio does not offer a release that is not in the collection, or a release that is read-only." is replaced by "Studio does not offer a release that is not in the collection."
4. The other checks of a link stay: the medium of each feed, the GUID, and a role on the page (ADR 0327 item 4).

### The Controls

5. A missing connector does not disable the controls of a link. On a release, they are the Artist, Label and Publisher selects, the Release alias, **Remove the Others** and **Follow the Label Again**. On a page, they are the Role field, the custom roles, **Link a Release** and **Add Releases**. The other causes stay: a busy action, a draft that loads, and a feed file that the file host deleted.
6. The lists that offer a page or a release include the read-only feeds of the collection. These lists are the selects of item 5 and the search of **Find an Artist Page** (ADR 0298). They are also the Catalog destinations, the gather, the list "No artist yet" and the menus of a Review refusal (ADR 0251 item 10).
7. **New Artist Page…** opens its form also on a read-only release. The new page gets its own file host in the form, as before. With no connected file host, the form tells the user to connect one.

### The Write

8. Review of a feed names each read-only feed of the write: the feed of the Review and each row "Also write" (ADR 0251 item 4). For each one, Review gives the host name of its public address. While one of them has no file host, the write is off. The layout of the mockup that the operator selects gives the panel.
9. Studio writes the two sides of a link change together, or neither of them. While one side is read-only, Review of the other side also has the write off. In the Catalog review (ADR 0267), the link partner of a feed with `read_only_no_host` is also blocked. Its reason names the read-only feed. Thus no write makes a link that only one feed has.
10. **Connect the File Host of This File** opens File hosts, as ADR 0299 item 20 says. A connector links each read-only feed whose file it finds, by `podcast:guid`. One connector can thus give a host to the two feeds of a link. The user then opens Review again.
11. "Move to a file host" moves one read-only feed, as ADR 0299 item 21 says. Review offers it for each read-only feed of the write.
12. On a `manual` file host, each feed of the write is its own file and its own upload (ADR 0293 item 30). The upload sheets open one after the other in the write order: each release first, then each page (ADR 0251 item 7). Before the write, Review tells the count of uploads.

## Acceptance Criteria

Mechanical:

- A core test: `link` joins a read-only release and a read-only page, and the two drafts have the link. No `read_only` error.
- A core test: each change of item 1 on a read-only feed starts its draft and keeps the change.
- An API test: the routes of the release credits, the page roles, **Add Releases** and the Catalog moves give no `read_only` for a read-only feed.
- An API test: in the Catalog review, the link partner of a read-only feed has a block that names the read-only feed (item 9).
- A Node test: `writablePages` (or its replacement) gives the read-only pages of a role, and the controls of item 5 have no `disabled` for a missing connector.
- A Node test: the model of the Review panel of item 8 lists each read-only feed of the write with its host name. The write is off while one has no host.

Visual:

- Use a copy of the collection "test". Give "Matt Finlay" the artist role. The Artist select of "Government Approved (EP) [432Hz]" then lists "Matt Finlay". Review shows the panel of item 8 with the two feeds and `phafe.com`. Both themes, 1280 px and 390 px.

## Consequences

- The user can prepare each link of a read-only collection before a file host is connected. The write then needs the file host of each feed.
- A read-only draft can hold more changes for a longer time. When the public file changes, the draft keeps its base, and the write shows a conflict (ADR 0299 item 18).
- The Catalog review shows more blocked feeds, because a link partner waits for its read-only feed.

## Options Not Chosen

- Option A of finding 164: keep ADR 0327 item 5, and tell why the link controls are disabled, with **Connect the File Host of This File** below them. It needs no ADR change. But the user can not prepare a link before the connection, and the link fields act differently from the other fields of a read-only feed.

## Open Questions

1. The row "Artist page" of "This release needs 1 thing" has no button on a read-only release (ADR 0256 item 23). With this ADR, the Artist select is the way to link. ADR 0256 has three "Changed by" lines. A change of item 23 thus needs a consolidation first. Recommendation: keep item 23 now.
2. The select options do not show which pages are read-only. Recommendation: no marker. Review tells it at the write (item 8).
