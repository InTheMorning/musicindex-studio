# Studio v1 Task 316: The Inbox And The Request To Confirm A Link

Decision: [ADR 0330](../adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md), [ADR 0331](../adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) and [ADR 0333](../adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md). Read them first. They own each rule of this task. Also read [ADR 0251](../adr/0251-review-writes-the-two-sides-of-a-changed-link.md), [ADR 0257](../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md), [ADR 0288](../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) and [ADR 0057](../adr/0057-the-private-network-guard-of-the-server.md).

Status: part a is open. Parts b to e wait for the part before them. Part e also waits for a pushed musicindex-lib revision with `publisher/src/link_state.rs` (ADR 0333 item 2).

The task has five parts. Each part is one commit that passes `tools/gate.sh`.

- Part a: the core and the server routes of the Inbox (ADR 0330 items 1 to 5, 10, 12 to 14).
- Part b: the UI of the Inbox (ADR 0330 items 6 to 12) and its guide text.
- Part c: the section "Waiting for the other side" and the sheet with the ways Music Index, Email and Website (ADR 0331 items 1 to 5, 10 and 11). The main session writes its details after part b.
- Part d: the Nostr way (ADR 0331 items 7 to 9). The main session writes its details after part c.
- Part e: the link state words of ADR 0333 in the search sheet and the Inbox. The main session writes its details when the lib revision exists.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Music Index client | extend | crates/core/src/musicindex.rs | `feed_presence` and `feed_keys` read `GET /v1/feeds/{guid}`. Add a read of `GET /v1/feed-problems` that gives the `waiting_link` rows of Stophammer ADR 0129. |
| Guarded web read | reuse | crates/core/src/web.rs | `Web::with_policy` and `Web::get` apply ADR 0057 to each read and redirect. |
| Public feed read | reuse | crates/core/src/discover.rs | `read_feed` reads and parses a hosted feed. |
| Feed model | reuse | crates/core/src/feed.rs | `Feed::read` gives the channel `remote_items` and `publisher` with its remote items. |
| Collection feed list | reuse | crates/core/src/collection.rs | `Collection::feeds` gives each `FeedRow` with `podcast_guid`, the medium and the roles. |
| Collection schema | extend | crates/core/src/collection.rs | `MIGRATIONS` and `run_migrations`. Add one migration for the declined links. |
| Link sides in a draft | extend | crates/core/src/publisher.rs | `link` adds the two sides, and `list_on_page` adds the page side. Add the release side only, with the role check of ADR 0257. |
| Start step | extend | crates/api/ui/app.js | `useOutsideChecks` runs after the feed list loads. The Inbox read runs after it. |
| Left panel model | extend | crates/api/ui/shell.js | `leftPanel` gives the bottom group. |
| Left panel render | extend | crates/api/ui/app.js | `LeftPanelFooter` and `panelRows` render the rows. |
| Fold | reuse | crates/api/ui/pickers.js | `PickFold` with `startOpen=false`. |
| Sheet | reuse | crates/api/ui/editor.js | `useSheet` controls a dialog. |
| Role check boxes | reuse | crates/api/ui/editor.js | `LinkRolesSheet` and its choice model give role check boxes (ADR 0321 item 23). |
| Review after a link | reuse | crates/api/ui/editor.js | The `OPEN_REVIEW` event opens Review after a link operation. |
| Page and sheet lists | extend | tools/pages.json | Add the Inbox page. `tools/sheets.json` gets the two Accept sheets. |
| Test HTTP server | reuse | crates/core/src/testing.rs | `TestServer` serves the index rows and the hosted feeds. |
| Index fixture | reuse | crates/api/src/tests.rs | `musicindex_lookup_server` and `web_feeds`. |

## Rules For Each Part

1. Read `AGENTS.md`, then the ADRs above, then the code of the base components.
2. Read the Stophammer response form in `/home/citizen/build/stophammer/docs/API.md` near the lines that name `include=publisher`, `music_names_publisher` and `two_way_validated`. Do not change that repository.
3. Use each base component of the table. Do not make a changed copy of a component. Extend it.
4. The UI calculates nothing. The core gives each waiting link with its two feeds, its kind, its roles, its sentence parts and the time of the read (ADR 0330 item 5, ADR 0332 item 70).
5. Do not write the words of a link state in this task, before part e. Give the state as a typed value (`claim`) in the response only.

## Part a: Core And Server

1. The Music Index client reads `GET /v1/feed-problems?guid={guid}` of Stophammer ADR 0129, with each page of the cursor, and gives the rows of the kind `waiting_link` (ADR 0330 item 1, corrected 2026-12-12).
2. A core module `inbox` finds the waiting links of the two kinds of ADR 0330 item 1, for each page and each release of the collection. A link between two feeds of the collection is not a waiting link (item 2).
3. For each candidate, the core reads the hosted file of the other feed through the guarded web read and finds the side of the link in it (item 3). A link that the file does not have goes to "Not shown" with the cause "The feed of {title} does not have this link."
4. A migration adds a table of declined links, keyed by the two feed GUIDs and the kind. **Decline** and **Show Again** change only this table (item 10). The schema version goes up by one.
5. For a link of the second kind, the core gives no Accept when the release already has a page for a role of the link, and it names that page (item 13).
6. Accept puts the side of each accepted link, with the roles that the user kept, into the draft of the feed of the user (item 12). It changes no value block and no split (item 14). It uses `publisher::list_on_page` for the first kind and a new release-side function in `publisher.rs` for the second kind.
7. Routes:
    - `GET /api/inbox`: the last result, with "To confirm", "Not shown" and the time of the read.
    - `POST /api/inbox/refresh`: reads again (item 4).
    - `POST /api/inbox/decline` and `POST /api/inbox/show-again`.
    - `POST /api/inbox/accept`: one or more links with their roles. It gives the feed IDs whose drafts changed.
8. Each route keeps the access rules of the other collection routes. A read error of Music Index gives the last result and the error text.

## Part a2: Corrections Of Part a

The main session found these defects in the first build of part a. Correct each one in the working tree.

1. **The index read.** `GET /v1/feeds/{guid}?include=publisher` gives only the links that the feed itself declares (Stophammer `src/query.rs`, `publisher_row_target`). A page row always has `publisher_lists_music` true, and a release row always has `music_names_publisher` true. Thus `waits_for_user` never matches a real row.
    - Remove `MusicIndex::publisher_links` and `PublisherLink`. Add `MusicIndex::waiting_links(guid)`. It reads `GET /v1/feed-problems?guid={guid}` and follows `pagination` to the last page. A 404 gives an empty list. Read the form in `/home/citizen/build/stophammer/docs/API.md`, section `GET /v1/feed-problems` (near line 2117).
    - Keep only the rows with `kind` `waiting_link`, a `waiting_link` object, a null `track_guid`, and a known `direction`. Ignore each other row.
    - On a page of the collection, the direction `music_to_publisher` gives the kind `PageListsRelease`. On a release of the collection, `publisher_to_music` and `publisher_to_playlist` give the kind `ReleaseNamesPage`. Ignore a direction that does not agree with the medium of the feed of the collection.
    - The other feed is the `waiting_link` object: `feed_guid`, `feed_url`, `feed_title` and `feed_medium`.
    - The test server of `crates/core/tests/inbox.rs` serves this route with the API.md form. Remove the tests and the code that the old read needed.
2. **The model of the feed of the collection.** `pipeline::recorded_model` reads a snapshot before the last write. A snapshot is an old file. Replace it: use the draft when the feed has one, and else `pipeline::written_copy` (ADR 0234 item 7: the hosted copy in the release folder, or else the bytes of the last write). Remove `recorded_model`. Give `refresh`, `view` and `accept` a parameter `library: Option<&Library>`. The API passes the library of the workspace. Add a test for a feed with a written file and an old snapshot, and a test for an imported feed with only a hosted copy.
3. **Accept and a track reference.** `publisher::upsert` finds an entry by the feed identity only. When the page has a channel `remoteItem` with `feedGuid` R and an `itemGuid`, Accept of a link to R changes that item and adds no feed link. Extend the shared helper so that an entry with an `itemGuid` is not a match for a feed link. Accept then keeps the track reference and adds one feed link with only the roles that the user kept. Add a test for this case.
4. **Accept of a feed with no draft.** Make sure that Accept works for a feed of the collection that has no draft. Use the existing function that starts a draft (`pipeline::start_draft` or the function that the other link writes use). Add a test.

Checks for part a2: `cargo fmt --check`, `cargo clippy -p studio-core -p studio-api --all-targets -- -D warnings`, `cargo test -p studio-core -p studio-api`.

## Part b: UI

1. The bottom group of the left panel starts with **Inbox**, with the Lucide icon `inbox`, then People, File hosts, Settings and Lock Studio (item 6). The row shows the count of "To confirm" with the class `count badge`, and no count when it is 0 (item 7).
2. The Inbox page has "To confirm", then the closed fold "Not shown: N" (item 8). The empty text is "No link waits for your side." (item 9). The page has **Refresh** and the time of the last read.
3. A row of "To confirm" gives the sentence of the core, for example "Harbor Records names Night Ferry as artist of Salt Flats", and a summary line with the kind of the other feed and the roles. It has **Decline** and **Accept** (primary). A row with no Accept names the page that the release already has (item 13). With two rows or more, the section starts with **Accept All N…** (item 8).
4. **Accept** opens the sheet "Accept the Link". **Accept All N…** opens "Accept N Links". The sheet shows the side that the other feed has and the side that your feed gets, and the roles as check boxes (item 11). The primary button is **Review in N Feeds**. It calls the accept route, then opens Review (item 12).
5. The start step reads the Inbox after the outside checks of ADR 0288.
6. Add the page to `tools/pages.json` and the two sheets to `tools/sheets.json`.
7. Add a short section "Inbox" to `docs/user-guide/people.md` or to the guide page that describes the left panel. Find the correct page with `grep`.
8. The summary line of a row comes from the core, not from the UI (ADR 0332 item 70, ADR 0333 item 2). Add a field `summary` to `WaitingLink` in `crates/core/src/inbox.rs`. In part b it gives the kind of the other feed and the role words, for example "Release · label". Part e adds the state word of ADR 0333 item 7.
9. The mockups are in `.studio-dev/mockup-people-rss/people-in-rss-mockups.html` (mockups 7 and 8) and in `.studio-dev/mockup-people-rss/shots/i-above.png` and `i-accept.png`. Follow their layout. Use the existing row, fold, sheet and count badge parts of `crates/api/ui/` (for example `people.js` and `menu.js`). Do not make a changed copy of a part.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository.
- Do not change an ADR. If a rule cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.
- Put large temporary files in the ignored `target/` or `.studio-dev/` folders, not in `/tmp`. Delete your temporary files at the end.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.

## Acceptance Criteria

Mechanical, part a, in `crates/core/tests/` and `crates/api/src/tests.rs`:

- A core test gives the two kinds of ADR 0330 item 1 from index rows of a test server, and no waiting link for a link inside the collection (item 2).
- A core test gives no waiting link when the hosted file of the other feed does not have its side. The link is in "Not shown" with its cause (item 3).
- A core test gives no Accept for a link of the second kind when the release has a page for its role, and names that page (item 13).
- A core test puts the side of an accepted link into the draft, with the `rel` that the user kept, and changes no value block (items 12 and 14).
- An API test: decline moves a link to "Not shown" with the cause "Declined", and show again moves it back (item 10).
- A migration test gives the new schema version.

Mechanical, part b, in `crates/api/ui-tests/`:

- A Node test of the shell model gives the sequence Inbox, People, File hosts, Settings, Lock Studio, and the count of "To confirm" (items 6 and 7).
- A Node test of the Inbox view model gives the empty text of item 9, **Accept All N…** only with two rows or more, and no Accept for a row of item 13.
- `page-list.test.mjs` and `sheet-list.test.mjs` pass with the new entries.

Visual, by the main session with screenshots in the dark and the light theme:

- The row Inbox and its count in the left panel, at 390 px, 761 px and the desktop width.
- The Inbox page with rows, with no row, and with the fold open.
- The sheet "Accept the Link" and the sheet "Accept N Links".
