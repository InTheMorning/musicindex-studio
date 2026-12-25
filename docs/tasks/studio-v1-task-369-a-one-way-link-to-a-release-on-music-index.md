# Studio v1 Task 369: A One-Way Link From An Artist Page To A Release On Music Index

Decisions: [ADR 0383](../adr/0383-catalog-and-overview.md) items 71, 73 and 151, [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) item 25 and [ADR 0386](../adr/0386-the-inbox-and-link-requests.md) items 22 to 27.

An artist lists a release of a different host on the artist page. The feed of the release does not change. The owner of the release confirms the link in the Inbox.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Link of a page to a release | reuse | crates/core/src/publisher.rs | `list_on_page` with `PageRelease::Remote` changes only the page draft. |
| Batch of artist releases | extend | crates/core/src/publisher/credits.rs | `add_releases_to_artist` gets the verified releases of Music Index. |
| Read of a hosted feed | reuse | crates/core/src/discover.rs | `read_feed` reads the feed at its address. |
| Outgoing links | extend | crates/core/src/inbox.rs | `outgoing_candidates` gives the links of one written feed. |
| End of a write | extend | crates/core/src/pipeline.rs | The write stores the new outgoing links. |
| Route of the batch | extend | crates/api/src/routes.rs | `add_artist_releases` gets the list `music_index`. |
| Add sheet | extend | crates/api/ui/editor.js | `GatherPagesSheet` in the mode for releases gets the group "On Music Index". |
| Search results with check boxes | extend | crates/api/ui/pickers.js | `SearchResults` has the property `selection`. |
| Release rows | extend | crates/api/ui/shell.js | `releaseRows` gives the state of an outside release. |
| Request to the owner | extend | crates/api/ui/inboxpage.js | `AskConfirmSheet` moves to a shared part for the Inbox and the page. |

## Operator Choices

- Operator choice, 2026-12-25: the group "On Music Index" is in the sheet of **+ Add release**. The sheet opens each time. A new release then needs one more click.
- Operator choice, 2026-12-25: the Inbox of the owner gets the link with no action of the user. **Ask to Confirm…** shows on the row and in the Inbox of the user. Studio sends no message without a click.

## Choices Of The Main Agent

Each line is open for the operator.

- Only an artist page gets the group. A label page and a publisher page keep **+ Link a Release**.
- A release of a different host can name a different artist page. Studio permits the link, and it stays a claim until the owner confirms it.
- A read-only feed of the collection can be selected in "On Music Index". The page then shows no request state for it, because Studio treats it as a feed of the user.
- One step adds a maximum of 20 releases from Music Index, because Studio reads the hosted file of each one.
- A link that Studio wrote before this task shows no state on the page until the Inbox has it.
- After a redirect, the link keeps the address that Music Index gives.
- If Studio cannot store the new outgoing links after a write, the write stays a success. The next refresh of the Inbox stores them.
- If the role of an old link changes, the row and the Inbox show the old role until the next refresh.
- A release that already names the artist page shows "Waiting for the owner" until the next refresh of the Inbox.
- A write that removes a link keeps its row in the Inbox until the next refresh. The record of a sent request also stays.
- For a local folder and for the temporary area, Studio stores the link at the write. The Inbox then shows the link before the user uploads the file.
- A write with a placeholder GUID stores no link. The first write with the real GUID stores each link.

## Acceptance Criteria

Mechanical:

- A core test adds a release of Music Index to an artist page. Only the page draft changes, and the link has the role `artist`.
- A core test refuses a hosted feed with a different GUID or type, and a release that the collection can write. No draft changes.
- A core test stores the outgoing link after the write of the page, before Music Index gives it. A refresh confirms it from the hosted file of the release.
- An API test adds a collection release and a release of Music Index in one step. **Undo** restores each draft.
- A Node test gives the group "On Music Index", the two owner lines, the count of the button and the selection that stays after a new search.
- A Node test gives the three states of an outside row.
- A core test and an API test give the code `music_index_release` for an incorrect release. An unreadable feed also gives its technical cause.

Visual, main session, with screenshots at 1280 px, 761 px and 390 px in the dark and the light theme:

- The sheet with no free collection release, with results and with a selection.
- The row of the release before the write, after the write, after a request and after the confirmation.
- The sheet of **Ask to Confirm…** on the artist page.
