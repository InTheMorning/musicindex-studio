# ADR 0336: A Read-Only Feed Keeps Link Changes In Its Draft

- Status: Proposed. Items 15 and 19 to 21 are accepted.
- Date: 2026-12-12
- Owner: operator
- Proposed: 2026-12-12 by the main agent session, from UI finding 164 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The mockups of the Review step are in `.studio-dev/mockup-f164/` (not in Git).
- Operator decision: 2026-12-12, through the orchestrator session, option B of finding 164. The operator then selected layout A of the Review panel, and a folder on this computer with the public address of the feeds (items 13 to 20). The operator said: "the user wants to manually decide their folder structure."
- Operator decision, first part: A read-only release and a read-only page keep link changes in their drafts, as they keep the other edits. Review asks for the file host before the upload ([ADR 0382](0382-feed-moves-retirement-and-copies.md) item 19). A missing connector does not disable these controls: the Artist, Label and Publisher selects, **New Artist Page…**, **Find an Artist Page** and the Role field of a read-only page.
- Orchestrator choice: 2026-12-12, open question 3, from the recommendation of the main agent session. Studio announces a feed in a folder with a public address when **Check the Addresses** finds the written file, not at the write (item 21).
- Operator decision: 2026-12-16. Items 19 to 21 are accepted, because [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 13 and 45 uses them. Item 15 is accepted with them, because items 19 and 20 use its path. The other items stay Proposed.
- Changes: [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 5 (a feed of a link can be read-only).
- Uses: [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 15 to 21 for the draft, the Review choices and the connection of a read-only feed. [ADR 0369](0369-review-and-write.md) items 19 to 23 and 36 for the rows "Also write" and the write order. [ADR 0381](0381-the-start-and-the-add-pages.md) items 42 to 45 for the fields of a release. [ADR 0383](0383-catalog-and-overview.md) items 8 and 13 for the roles of a page. [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 28 for a link to a feed on a `manual` file host.
- Uses: [ADR 0369](0369-review-and-write.md) item 5 and [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 19 and 20 for the announcement after a write.
- Uses: [ADR 0370](0370-changes-from-outside-and-merges.md) items 18 and 19 for **Use This File Host**.
- Bar: crosses modules (the core link checks, the API routes, the release editor, the page editor, Catalog and Review). An agent can put back a connector check by mistake without this record, because ADR 0327 item 5 had one.

## Context

- The operator added the feed "Matt Finlay" of `phafe.com` and its releases to the collection "test". The feeds have no connector, so they are read-only ([ADR 0382](0382-feed-moves-retirement-and-copies.md) items 15 to 19).
- On the release "Government Approved (EP) [432Hz]", the Artist select did nothing. ADR 0327 item 5 said that each feed of a link is on a connected host, and that Studio does not offer a read-only release. The core refused a link with a feed that has no connector (`PublisherErrorKind::ReadOnly`, code `read_only`). The UI disabled each link control of a read-only feed, and did not tell why.
- But [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 16 gives a read-only feed the same fields as a connected feed. The title and the description of the release accepted edits, and only the link fields did not.
- From the release, the user thus could not give "Matt Finlay" the artist role. The user also could not find an artist page on Music Index or make a new artist page.
- The feeds of `phafe.com` are in subfolders of one folder address, for example `https://phafe.com/wp-content/uploads/rssfeed/music/matt_finlay/matt_finlay.xml`. The site has no API that Studio knows. A `manual` file host has no public address ([ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 7 and 8), so it cannot keep the address of a feed.
- `outside::host_for_address` finds the connected file host that has a public address at the start of the address of a feed. It gives the remaining part of the address as the path on that file host, with each subfolder. A folder on this computer writes a path with subfolders and makes the folders (`LocalFolder::write`). It refuses a path with `..`.
- Many places in the code examine the connector: `link`, `list_on_page`, `name_on_release`, `linked_releases`, the release credits, **Add Releases**, the Catalog page changes and the API `check_mediums`. The UI filters read-only pages out of the page lists (`writablePages`, the search of **Find an Artist Page**, the Catalog destinations).

## Decision

### What The Draft Of A Read-Only Feed Keeps

1. The draft of a read-only feed ([ADR 0382](0382-feed-moves-retirement-and-copies.md) item 17) keeps each link change, as it keeps the other edits. A link change is one of these:
   - A new link, a removed link, or a change of the roles of a link.
   - A change of the roles of a page ([ADR 0383](0383-catalog-and-overview.md) item 13).
   - A change of the artist, the label or the publisher of a release, of the release alias, or **Remove the Others** ([ADR 0381](0381-the-start-and-the-add-pages.md)).
   - **Add Releases** of an artist page.
   - A Catalog move or a gather ([ADR 0383](0383-catalog-and-overview.md)).
2. One feed of a link, or the two feeds, can be read-only. The core and the API do not refuse a link change because a feed has no connector. A link change on a read-only feed starts its draft from the last public read ([ADR 0382](0382-feed-moves-retirement-and-copies.md) item 17).
3. This changes ADR 0327 item 5. The sentence "Each of the two feeds is on a connected host." is replaced by "A feed of a link can be read-only (ADR 0336)." The sentence that starts with "Studio offers a release that is read-only or not in the collection" is replaced by "Studio offers a release that is not in the collection only for a one-way link from an artist page (ADR 0383 items 71 and 151)."
4. The other checks of a link stay: the medium of each feed, the GUID, and a role on the page (ADR 0327 item 4).

### The Controls

5. A missing connector does not disable the controls of a link. On a release, they are the Artist, Label and Publisher selects, the Release alias, **Remove the Others** and **Follow the Label Again**. On a page, they are the Role field, the custom roles, **Link a Release** and **Add Releases**. The other causes stay: a busy action, a draft that loads, and a feed file that the file host deleted.
6. The lists that offer a page or a release include the read-only feeds of the collection. These lists are the selects of item 5 and the search of **Find an Artist Page** ([ADR 0381](0381-the-start-and-the-add-pages.md)). They are also the Catalog destinations, the gather, the list "No artist yet" and the menus of a Review refusal ([ADR 0369](0369-review-and-write.md) items 25 and 26).
7. **New Artist Page…** opens its form also on a read-only release. The new page gets its own file host in the form, as before. With no connected file host, the form tells the user to connect one.

### The Write

8. Review of a feed names each read-only feed of the write: the feed of the Review and each row "Also write" ([ADR 0369](0369-review-and-write.md) item 20). For each one, Review gives the host name of its public address. While one of them has no file host, the write is off. Layout A of the mockups gives the panel: The panel replaces the write button in Review.
9. Studio writes the two sides of a link change together, or neither of them. While one side is read-only, Review of the other side also has the write off. In the Catalog review ([ADR 0383](0383-catalog-and-overview.md) item 97), the link partner of a feed with `read_only_no_host` is also blocked. Its reason names the read-only feed. Thus no write makes a link that only one feed has.
10. **Connect the File Host of This File** opens File hosts, as [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 20 says. A connector links each read-only feed whose file it finds, by `podcast:guid`. One connector can thus give a host to the two feeds of a link. The user then opens Review again.
11. "Move to a file host" moves one read-only feed, as [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 21 says. Review offers it for each read-only feed of the write.
12. On a `manual` file host, each feed of the write is its own file and its own upload ([ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 28). The upload sheets open one after the other in the write order: each release first, then each page ([ADR 0369](0369-review-and-write.md) item 22). Before the write, Review tells the count of uploads.

### A Folder With The Public Address Of The Feeds

13. When a read-only feed of the write has no file host, the panel of item 8 offers **Connect {host name}**, for example **Connect phafe.com**. It opens the sheet "Connect {host name}". The sheet has three rows: "Folder on this computer, then upload by hand", selected at the start, "SFTP server" and "Other file host types". The last two open the forms of File hosts, with no change.
14. The row "Folder on this computer, then upload by hand" has two fields: Folder and "Public address of the folder". Folder starts as `~/musicindex/{host name}`.

    Studio proposes the public address: the longest folder that starts the public address of each read-only feed of the write on this host. For the two feeds of `phafe.com`, it is `https://phafe.com/wp-content/uploads/rssfeed/music/`. The user can change the two fields.
15. The path of a feed in the folder is the remaining part of its public address, after the public address of the folder. It keeps each subfolder (`outside::host_for_address`). For example, the path of "Matt Finlay" is `matt_finlay/matt_finlay.xml`. Studio does not give its own folder layout. The feed keeps its address and its GUID. The user uploads the folder tree as it is.
16. The sheet lists "Feeds that keep their address · {count}". Each row shows the feed title and its path in the folder, and the user can change the path. A row shows "✓ Same address" when the path and the public address of the folder give the current address of the feed. With a different address, it shows "New address" and the new address, with the text "A new address moves the feed. Apps that use the old address do not get the change." The move follows [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 21 and 22.
17. **Connect** makes the folder file host with the public address. It gives each feed of the list this file host and its path, as **Use This File Host** does ([ADR 0370](0370-changes-from-outside-and-merges.md) items 18 and 19). The draft of each feed stays.
18. A new file of a feed, for example a new track or a new image, gets its path from the existing rules ([ADR 0382](0382-feed-moves-retirement-and-copies.md) item 21, [ADR 0381](0381-the-start-and-the-add-pages.md)). Review shows the path of each new file in the folder, and the user can change it before the write.
19. After the connection, the panel of item 8 shows "Studio writes {count} feeds to a folder". Each feed is one row, "Upload 1" to "Upload {count}", in the write sequence ([ADR 0369](0369-review-and-write.md) item 22), with its path in the folder. The button is **Write to the Folder**.
20. After the write, the sheet "Upload {count} files to {host name}" opens. Each file shows its path in the folder, its public address and one of these texts: "✓ Uploaded" when the file at the public address is the written file, or "Old file at this address". The buttons are **Show the Folder** and **Check the Addresses**. **Check the Addresses** reads each public address again.
21. A write to a folder with a public address sends no announcement at the write. When **Check the Addresses** finds the written file of a feed at its public address, it announces that feed. It uses the announcement choice of the write (ADR 0327 item 19). A feed with "Old file at this address" gets no announcement. [ADR 0369](0369-review-and-write.md) item 5 stays, because the announcement comes after the write.

## Acceptance Criteria

Mechanical:

- A core test: `link` joins a read-only release and a read-only page, and the two drafts have the link. No `read_only` error.
- A core test: each change of item 1 on a read-only feed starts its draft and keeps the change.
- An API test: the routes of the release credits, the page roles, **Add Releases** and the Catalog moves give no `read_only` for a read-only feed.
- An API test: in the Catalog review, the link partner of a read-only feed has a block that names the read-only feed (item 9).
- A Node test: `writablePages` (or its replacement) gives the read-only pages of a role, and the controls of item 5 have no `disabled` for a missing connector.
- A Node test: the model of the Review panel of item 8 lists each read-only feed of the write with its host name. The write is off while one has no host.
- A core test: the proposed public address of item 14 for two feeds in two subfolders of one folder is that folder. The path of each feed (item 15) keeps its subfolder.
- An API test: **Connect** of item 17 gives each listed feed the new folder file host and its path. The public address of each feed does not change. A changed path gives the new address of item 16.
- A Node test: the model of the sheet of item 20 gives "✓ Uploaded" or "Old file at this address" for each file from the result of the read.
- An API test: a write to a folder with a public address sends no podping and no pubnotify. **Check the Addresses** sends them only for a file that it finds written. The announcement choice of the write must be on (item 21).

Visual:

- Use a copy of the collection "test". Give "Matt Finlay" the artist role. The Artist select of "Government Approved (EP) [432Hz]" then lists "Matt Finlay". Review shows the panel of item 8 with the two feeds and `phafe.com`. Both themes, 1280 px and 390 px.
- In the same copy, **Connect phafe.com** with a folder in the build folder. The sheet proposes the public address of item 14, and each feed shows "✓ Same address" with its subfolder path. **Write to the Folder** writes the two files in their subfolders. The sheet of item 20 shows "Old file at this address" for each file, because nothing is uploaded.

## Consequences

- The user can prepare each link of a read-only collection before a file host is connected. The write then needs the file host of each feed.
- A read-only draft can hold more changes for a longer time. When the public file changes, the draft keeps its base, and the write shows a conflict ([ADR 0382](0382-feed-moves-retirement-and-copies.md) item 18).
- The Catalog review shows more blocked feeds, because a link partner waits for its read-only feed.

## Options Not Chosen

- Option A of finding 164: keep ADR 0327 item 5, and tell why the link controls are disabled, with **Connect the File Host of This File** below them. It needs no ADR change. But the user can not prepare a link before the connection, and the link fields act differently from the other fields of a read-only feed.

- A `manual` file host with a public address. [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 7 and 8 gives it no folder address and no file list. A folder on this computer already has a public address and writes the files that the user uploads.

## Open Questions

1. The row "Artist page" of "This release needs 1 thing" has no button on a read-only release ([ADR 0381](0381-the-start-and-the-add-pages.md) item 52). With this ADR, the Artist select is the way to link. Recommendation: keep the row without a button.
2. The select options do not show which pages are read-only. Recommendation: no marker. Review tells it at the write (item 8).
3. The user can close the sheet of item 20 before **Check the Addresses** finds each file. Then the announcement waits. Recommendation: while an announcement waits, Review of the feed offers the sheet again.
