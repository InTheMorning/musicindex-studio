# Studio v1 Task 316: The Inbox And The Request To Confirm A Link

Decision: [ADR 0330](../adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md), [ADR 0331](../adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) and [ADR 0333](../adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md). Read them first. They own each rule of this task. Also read [ADR 0251](../adr/0251-review-writes-the-two-sides-of-a-changed-link.md), [ADR 0257](../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md), [ADR 0288](../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) and [ADR 0057](../adr/0057-the-private-network-guard-of-the-server.md).

Status: parts a (`8426601`) and b (`6a11346`) are built. Part c is built with its corrections c2. The main session made the part c screenshots, and the check of the visual criteria by the orchestrator is open. Part d is next. Part e waits for a pushed musicindex-lib revision with `publisher/src/link_state.rs` (ADR 0333 item 2).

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

## Part c: Waiting For The Other Side

Read ADR 0331 items 1 to 5, 10 and 11. The Nostr way (items 6 to 9) is part d. Do not write Nostr code in part c.

Base components of part c, in addition to the table above:

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Waiting link read | reuse | crates/core/src/musicindex.rs | `MusicIndex::waiting_links` reads `GET /v1/feed-problems` with each page. |
| Inbox core | extend | crates/core/src/inbox.rs | `refresh`, `view`, `LinkKey`, `LinkKind`, `LinkFeed`, `role_words` and the hosted file check of `verify`. |
| Written copy | reuse | crates/core/src/pipeline.rs | `written_copy` gives the hosted form of a collection feed. |
| Feed contact fields | reuse | crates/core/src/feed.rs | `Feed::owner` (`itunes:owner` with `email`), `managing_editor`, `web_master` and `link`. |
| Inbox routes | extend | crates/api/src/inbox.rs | Add the two routes of item 6. |
| Inbox page | extend | crates/api/ui/inboxpage.js | Add the section, the fold and the sheet. |
| Inbox view model | extend | crates/api/ui/inbox.js | Add the view of the new section. |
| Copy button | reuse | crates/api/ui/app.js | `CopyButton` copies a text. |
| Outside links | reuse | crates/desktop-app/src/links.rs | `link_action` opens `http`, `https` and `mailto` addresses in the apps of the host. No change. |

1. Outgoing waiting links (ADR 0331 item 1). `LinkKind` keeps its meaning: the side that is missing. For an outgoing link, the other feed has the missing side. In `refresh`, for each page and each release of the collection, read the written copy (`written_copy`). Find each other feed that it links to and that is outside the collection:
    - A release with a `podcast:publisher` reference to a page outside the collection. The missing side is `PageListsRelease`.
    - A page with a remote item for a release outside the collection. The missing side is `ReleaseNamesPage`.
   For each such other feed, call `waiting_links(other_guid)` and keep only the rows with `feed_guid` equal to the GUID of the collection feed and the direction of the missing side: `music_to_publisher` for `PageListsRelease`, and `publisher_to_music` or `publisher_to_playlist` for `ReleaseNamesPage`. Read each other feed one time in a refresh. A link between two collection feeds is not an outgoing link.
2. A migration adds the table `outgoing_links` with the columns `page_guid`, `release_guid`, `kind`, `page_title`, `release_title`, `roles`, `requested_at`, `requested_way` and `confirmed_at`, keyed by the first three. The schema version goes up by one. Each refresh inserts or updates the row of each outgoing link that it finds.
3. Confirmation (item 3). In a refresh, a stored row with no `confirmed_at` that the index no longer gives: read the hosted file of the other feed with the check of `verify`. When the file has the side, set `confirmed_at` to now. When the file does not have the side and the written copy of the collection feed no longer has the first side, delete the row. When a read fails, keep the row as it is. A refresh deletes each row with `confirmed_at` older than 30 days. An index error keeps the stored rows as they are.
4. The response of `GET /api/inbox` gets `waiting_for_them` and `confirmed`. Each entry gives the `key`, the `page` and the `release` (`LinkFeed`), the `roles`, the `sentence` of the written side, for example "Salt Flats names Harbor Records as label." (item 2), the `summary` in the form of part b, `requested_at` (Unix seconds or null), `requested_way` (the label of the way or null) and, in `confirmed`, `confirmed_at`. The core gives each text. The UI formats only the dates, as part b does for `checked_at`.
5. Contact items and ways (items 4 and 5). A core function reads the hosted file of the other feed with `discover::read_feed` and gives the contact ways in this order:
    - **Email**, when the feed has an address: `itunes:owner` `itunes:email`, then `managingEditor`, then `webMaster`. Use only the address part of a value such as `name@example.com (Name)`.
    - **Website**, when the channel `link` is an `http` or `https` address.
    - **Music Index**, always.
   The core gives the fixed text of item 9: "{written side title} links to {other title} as {roles}. Studio, or each tool with an Inbox, can confirm it." With no role, leave out " as {roles}". For Email, the core gives the full `mailto:` address with the subject "Confirm a link to {other title}" and the fixed text as the body, encoded with the percent encoding of RFC 6068. The core also gives the request object of item 10: `{"version":1,"feedGuid":…,"feedUrl":…,"otherFeedGuid":…}`, with `itemGuid` only when the link has one. Part d sends it. Part c only tests it.
6. Routes:
    - `POST /api/inbox/contact` with a `LinkKey`: the title of the other feed, the ways of item 5 and the fixed text. A read error gives the Music Index way only and the error text.
    - `POST /api/inbox/requested` with a `LinkKey` and a way (`email` or `website`): sets `requested_at` to now and `requested_way`, then gives the Inbox response.
7. UI. The Inbox page gets the section "Waiting for the other side" after "To confirm", and the closed fold "Confirmed: N" after it. Use the same row and fold parts as part b. A row gives the sentence, the summary line and, when a request exists, "Asked by {way} on {date}". The row has **Ask to Confirm…**. A row of the fold gives "Confirmed on {date}". With no outgoing link, the section is not shown.
8. **Ask to Confirm…** opens the sheet "Ask {other title} to Confirm". The sheet shows the sentence, then a select menu "Way" with the ways of the core, in the order of the core. The first way is selected. Below it:
    - Email: the address, the fixed text and the primary button **Open an Email**. The button is a link to the `mailto:` address with `target="_blank"`. A click also calls `POST /api/inbox/requested`.
    - Website: the address, and the fixed text with **Copy** (`CopyButton`). The primary button **Open the Website** is a link with `target="_blank"`. A click on **Open the Website** or **Copy** also calls `POST /api/inbox/requested`.
    - Music Index: the text "Their Inbox shows this link through Music Index. Music Index does not name you." It has no primary button.
   The footer has **Close**. The sheet says nothing of Nostr in part c.
9. Add the section to the page entry of `tools/pages.json`, and the sheet to `tools/sheets.json`. Add the section, the fold and the sheet to the Inbox section of `docs/user-guide/find-your-way.md`.

Main session reading of ADR 0331, 2026-12-12, recorded here as a small point inside the accepted decision: the Email and Website ways send nothing from Studio. Studio records a request when the user selects **Open an Email**, **Open the Website** or **Copy**. The Music Index way records nothing, because it sends nothing. The "Send Again after 7 days" rule of item 11 applies to the Nostr way in part d.

Checks for part c: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p studio-core --test inbox`, the Inbox tests of `crates/api/src/tests.rs`, `tools/node --test crates/api/ui-tests/*.test.mjs`, and the `.mjs` syntax check of each changed UI file.

## Part c2: Corrections Of Part c

An independent review of the part c diff found these defects. Correct each one in `crates/core/src/inbox.rs` and add the test that the item names to `crates/core/tests/inbox.rs`.

1. A local read failure deletes request history. When `written_copy` gives `None` for a collection feed, `refresh_outgoing` must not delete a stored row of that feed. Delete a row with the branch "the file does not have the side and the written copy no longer has the first side" only when Studio read the written copy of that feed in this refresh. Test: a stored row of a feed with no written copy stays after a refresh, with its `requested_at`.
2. A link with a `feedGuid` and no `feedUrl` has no address. In `refresh_outgoing`, when the other feed of a candidate has no `url`, call `MusicIndex::feed_url(guid)` (reuse it, do not copy it) and store the address that it gives. A lookup error leaves `url` as `None` and changes no stored row. Test: a GUID-only reference gets the address from the index, and the contact ways then include Email.
3. An old index answer erases a confirmation. When a refresh saves a waiting candidate and the stored row has `confirmed_at`, keep `confirmed_at`. A confirmed row still leaves after 30 days. Test: a confirmed row stays confirmed when the index gives the waiting row again.
4. The `mailto:` body must use CRLF line breaks (RFC 6068 §5). Change each LF or CR alone in the body to CRLF before the encoding. Test: a title with a line break gives `%0D%0A` and no `%0A` that is not after `%0D`.
5. The email filter rejects a valid address such as `unlikely?address@example.com`. Reject only an empty part, whitespace, a control character, `<` and `>`. Encode the address with the percent encoding, and keep `@` as it is. Test: that address gives the Email way and `mailto:unlikely%3Faddress@example.com`.
6. Test gaps. Add a core test for a page that lists a `musicL` release outside the collection with the direction `publisher_to_playlist`. Add a core test that gives no outgoing link for a row with the reverse direction, and for a row with a `feed_guid` of a different feed.

Checks for part c2: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p studio-core --test inbox`.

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

Mechanical, part c, in `crates/core/tests/inbox.rs`, `crates/api/src/tests.rs` and `crates/api/ui-tests/`:

- A core test gives the outgoing links of both kinds from index rows of a test server, and none for a link inside the collection (ADR 0331 item 1).
- A core test sets `confirmed_at` when the hosted file of the other feed gets its side, deletes a confirmed row after 30 days, and keeps a row when the read fails (item 3).
- A core test gives the ways Email, Website and Music Index for a feed with an email address and a website, the address from `managingEditor` when `itunes:owner` has none, and only Music Index for a feed with no contact item (items 4 and 5).
- A core test gives the fixed text, the `mailto:` address with its encoded subject and body, and the request object with no free text (items 9 and 10).
- An API test: `POST /api/inbox/requested` records the time and the way, and `GET /api/inbox` gives them on the row (item 11).
- A migration test gives the new schema version.
- A Node test of the Inbox view model gives no section with no outgoing link, the "Asked by" line, and the fold count.

Visual, by the main session with screenshots in the dark and the light theme:

- The row Inbox and its count in the left panel, at 390 px, 761 px and the desktop width.
- The Inbox page with rows, with no row, and with the fold open.
- The sheet "Accept the Link" and the sheet "Accept N Links".
- Part c: the section "Waiting for the other side" with rows and the fold "Confirmed" open, at 390 px, 761 px and the desktop width.
- Part c: the sheet "Ask {name} to Confirm" with each way selected, and with Music Index only.
