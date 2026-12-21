# Studio v1 Task 316: The Inbox And The Request To Confirm A Link

Decision: [ADR 0330](../archive/adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md), [ADR 0331](../adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) and [ADR 0333](../adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md). Read them first. They own each rule of this task. Also read [ADR 0251](../adr/0251-review-writes-the-two-sides-of-a-changed-link.md), [ADR 0257](../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md), [ADR 0288](../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) and [ADR 0057](../adr/0057-the-private-network-guard-of-the-server.md).

Status: parts a (`8426601`) and b (`6a11346`) are built. Parts c (`4394cea`, with its corrections c2) and d (`30362d6`) are built, and the orchestrator passed their visual checks. Part e (`cce5553`) is built. It pins musicindex-lib `f44a634` (ADR 0333 item 2). Part f is built. It comes from the revision of ADR 0330 item 2 on 2026-12-12.

The task has six parts. Each part is one commit that passes `tools/gate.sh`.

- Part a: the core and the server routes of the Inbox (ADR 0330 items 1 to 5, 10, 12 to 14).
- Part b: the UI of the Inbox (ADR 0330 items 6 to 12) and its guide text.
- Part c: the section "Waiting for the other side" and the sheet with the ways Music Index, Email and Website (ADR 0331 items 1 to 5, 10 and 11). The main session writes its details after part b.
- Part d: the Nostr way (ADR 0331 items 4 and 7 to 12).
- Part e: the link state words of ADR 0333 in the search sheet and the Inbox. The main session writes its details when the lib revision exists.
- Part f: a link between two feeds of the collection is a waiting link when one hosted side is missing (ADR 0330 item 2, revised 2026-12-12).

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

## Part d: The Nostr Way

Read ADR 0331 items 4, 5 and 7 to 12, and ADR 0051. Read NIP-17, NIP-44 and NIP-59 for the message form. Part d adds the Nostr way to the sheet of part c. It does not change the other three ways.

Base components of part d, in addition to the tables above:

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Contact ways | extend | crates/core/src/inbox.rs | `contact` gives the ways of part c. Add the Nostr way and the reason when it is not available. |
| Feed key in a feed | reuse | crates/core/src/profiles.rs | `feed_keys` reads the channel `podcast:txt` with `purpose="npub"`. |
| Feed key in the index | reuse | crates/core/src/musicindex.rs | `MusicIndex::feed_keys` gives the `nostr_npub` values of `source_ids`. |
| Event signature | reuse | crates/core/src/nostr_events.rs | `sign_with_keys` and `parse_secret_key`. |
| Relay lists of a key | extend | crates/core/src/connector/relay.rs | `key_lists` reads kinds 10002 and 10063 from `LOOKUP_RELAYS`. Add the relays of the kind 10050 list. |
| Relay write | reuse | crates/core/src/connector/relay.rs | `publish` sends `EVENT` and waits for `OK`. `connect` applies the network policy of ADR 0057. |
| NIP-44 | reuse | crates/core/src/nip46.rs | `nostr::nips::nip44` (feature `nip44`) encrypts. `RemoteSigner::nip44_encrypt` and `RemoteSigner::sign_event` do it with the NIP-46 signer. |
| NIP-46 permissions | extend | crates/core/src/nip46.rs | `PERMISSIONS`. Add `sign_event:13` (ADR 0331, Consequences). |
| Vault keys of hosts | extend | crates/core/src/connector.rs | `secret_of` gives the secret of a connector row. Add one public function that gives the `Keys` of each nsite and Blossom row with the signing mode `vault`. |
| NIP-46 signer slot | reuse | crates/api/src/workspace.rs | `SignerSlot::Connected` holds the `RemoteSigner` of the user. |
| Test relay and signer | reuse | crates/core/src/testing/relay.rs, crates/core/src/testing/signer.rs | `TestRelay` and `TestSigner`. Extend `TestSigner` only if it cannot sign kind 13. |
| Request record | reuse | crates/core/src/inbox.rs | `requested` sets `requested_at` and `requested_way`. Add the way `nostr`. |

1. Receiver key (item 4). In `contact`, the feed key of the other feed is the first `npub` of `profiles::feed_keys` of the hosted file. When the file has none, use the first `nostr_npub` value of `MusicIndex::feed_keys(other_guid)`. A read error of the index gives no key and no error text.
2. Master publisher feed (item 7). The feed with the first side is the collection feed of the link. When it is a page, the master publisher feed is that page. When it is a release, the master publisher feed is the page of its field Publisher (`podcast:publisher`, the role `hosting`) in the written copy. The sender key is the first `npub` of `profiles::channel_keys` of the written copy of the master publisher feed. Use the existing release model for the field Publisher. Do not write a second parser of `podcast:publisher`.
3. Sender secret (item 8). Studio can sign as the sender key when one of these is true:
    - A connector row of the kind nsite or Blossom has the signing mode `vault`. Its secret parses to `Keys` with the public key of the sender.
    - The workspace has a connected NIP-46 signer, and its public key is the sender key.
   When both are true, use the vault keys. NIP-07 in the browser is not a source in part d (see the main session reading below).
4. Receiver relays (item 9). Extend `key_lists` so that it also gives the `relay` tags of the newest kind 10050 event of the key. Read them from `LOOKUP_RELAYS`. Use a maximum of 3 relays, in the order of the list.
5. The Nostr way. The core gives the way `nostr` with the label "Nostr" after **Website** and before **Music Index**. It gives the way only when these items exist: the receiver key, the sender key, the sender secret and one receiver relay or more. When the receiver key exists and a different item is missing, the core gives no Nostr way and gives one reason text. The sheet shows the reason below the select menu "Way". The texts:
    - No sender key: "Add a Nostr key to {master publisher page title} to send by Nostr."
    - No sender secret: "To send by Nostr, Studio needs the secret of {npub of the sender, short form}. Add it to a file host, or connect a signer with that key."
    - No receiver relays: "{other title} has no list of relays for messages, so Studio cannot send by Nostr."
    - A release with no page in its field Publisher: "Add a publisher page to {release title} to send by Nostr." (main session choice, 2026-12-12)
    - A release whose page in the field Publisher is not in the collection: "{page title} is not in Studio. Studio sends by Nostr only from a publisher page in Studio." (main session choice, 2026-12-12)
   The short form of an `npub` is the form that the People page uses. Reuse it.
6. The message (items 9 and 10). A core function makes the three events of NIP-17 and NIP-59:
    - The rumor: kind 14, not signed, with the sender key as `pubkey` and the fixed text of part c item 5 as `content`. It has a `p` tag with the receiver key and the tag `["link_request", "{request object as JSON}"]`. The request object is the `LinkRequest` of part c.
    - The seal: kind 13, with the sender key and no tags. Its `content` is the rumor JSON, encrypted with NIP-44 from the sender to the receiver. Its `created_at` is a random time of 0 to 2 days in the past. The sender signs it.
    - The gift wrap: kind 1059, with a new random key and a `p` tag with the receiver key. Its `content` is the seal JSON, encrypted with NIP-44 from the random key to the receiver. Its `created_at` is a random time of 0 to 2 days in the past. The random key signs it.
   With vault keys, the core does each step. With the NIP-46 signer, the seal uses `RemoteSigner::nip44_encrypt` and `RemoteSigner::sign_event`, and the core does the gift wrap. The text holds no free text from the user.
7. Send. `POST /api/inbox/send` takes a `LinkKey`. The server makes the contact ways again, and refuses when the Nostr way is not available. Then it makes the message. It publishes the gift wrap to each receiver relay with `relay::publish` and the network policy of the workspace. When one relay or more gives `OK`, the core records the request with the way `nostr`. Then the route gives the Inbox response. When no relay gives `OK`, the route gives an error with the relay errors and records nothing.
8. Send Again (item 11). The last Nostr request of a link can be less than 7 days old. Then the Nostr way of the sheet gives no primary button. A later Email or Website request does not change this time (correction after the independent review, 2026-12-12). It shows "Sent on {date}. You can send again on {date + 7 days}." After 7 days the primary button is **Send Again**. Before the first Nostr request it is **Send the Request**. The core gives `can_send_at` (Unix seconds or null) with the Nostr way. The UI compares it with the current time and formats only the dates.
9. UI. When the Nostr way is selected, the sheet shows these items: the sender page and its short `npub` ("From {page} ({npub})"), the receiver short `npub`, the fixed text, and the primary button of item 8. While the send runs, the button is busy, as the other busy buttons of Studio are. An error shows with `ErrorNotice` in the sheet. After a send, the sheet closes and the Inbox shows the "Asked by Nostr on {date}" line.
10. Studio reads no relay to receive a request (item 12). Do not add a relay read for kinds 14, 13 or 1059.
11. Update the sheet entry in `tools/sheets.json` and the Inbox section of `docs/user-guide/find-your-way.md` for the Nostr way.

Main session reading of ADR 0331, 2026-12-12, recorded here as small points inside the accepted decision:

- "The signer of the user" in item 8 is the NIP-46 signer that the workspace holds. A NIP-07 signer in the browser cannot be used by the server, and the desktop app has no NIP-07 signer. Open point: NIP-07 as a sender source, for a later part. The orchestrator accepted part d without it on 2026-12-12 and recorded the point for the operator.
- The tag name `link_request` and the fields of the request object are in ADR 0331 items 9 and 10 (revision of 2026-12-12, orchestrator choice). That revision goes in the commit of part d.
- "Send Again after 7 days" applies only to the Nostr way, because only that way sends from Studio.

Checks for part d: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p studio-core --test inbox`, `cargo test -p studio-core nip46`, `cargo test -p studio-core relay`, the Inbox tests of `crates/api/src/tests.rs`, `tools/node --test crates/api/ui-tests/*.test.mjs`, and the `.mjs` syntax check of each changed UI file.

## Part e: The Words Of A Link State

Read ADR 0333 items 1 to 9. Part e takes the words of each link state from `musicindex_publisher::link_state` at musicindex-lib `f44a634`. It changes the search sheet "Find a page for {name}" and the rows of the Inbox.

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Link state words | new | crates/core/src/link_state.rs | Searched crates/core/src/lookup.rs, crates/core/src/inbox.rs and the musicindex-lib crates `search` and `value`. No Studio module gives the words of a link state. The new module only maps the shared `LinkState` to the response. |
| Shared link states | reuse | ~/build/musicindex-lib/publisher/src/link_state.rs | `LinkState::label`, `help_text`, `marker` and `row_text` (ADR 0333 item 1). |
| Shared role words | reuse | ~/build/musicindex-lib/publisher/src/roles.rs | `KnownRole::screen_word` gives "Label" and "Publisher". |
| Search rows | extend | crates/core/src/lookup.rs | `LookupRow` gets the field `link` from the level (ADR 0333 item 3). |
| Inbox rows | extend | crates/core/src/inbox.rs | `WaitingLink` and `OutgoingLink` get the field `link` (ADR 0333 item 7). |
| Search sheet levels and type lines | extend | crates/api/ui/people.js | `LOOKUP_LEVELS` and `lookupKind` (ADR 0333 items 4 and 5). |
| Search row | extend | crates/api/ui/peoplepages.js | `LookupRow` shows the help text (ADR 0333 item 6). |
| Inbox view model and rows | extend | crates/api/ui/inbox.js, crates/api/ui/inboxpage.js | `inboxView` and the row render (ADR 0333 item 7). |

1. The core module `link_state` gives `LinkStateWords` for a `LinkState` and the roles of a row. It has the label, the help text and the marker of the shared library. It also has the role words, the state words and the row text. The state words are `row_text("")` of the shared library, for example "claim". A row with no role word gives the label as its row text, for example "Claim".
2. A search row gets `link` from its kind (ADR 0333 item 3). A row with two-way links and no role gets no `link`.
3. A row of "To confirm" and a row of "Waiting for the other side" get the words of a claim with the roles of the link. A row of the fold "Confirmed" gets no `link`. The field `summary` gives only the kind of the other feed, for example "Release". The Inbox read makes it again for each stored row.
4. The search sheet gets the headings, the notes and the type lines of ADR 0333 items 4 and 5. The help text is the tooltip of the type line and the `aria-description` of the row. The dot stays `aria-hidden`.
5. An Inbox row shows a hollow dot in the color of its first role, the kind of the other feed, the role words, then the state words in the muted color. An example is "Release · Label · claim". The help text is the tooltip.
6. The People guide gets the new headings and notes.

Studio session choice, 2026-12-12, accepted by the orchestrator: Studio adds only the crate `musicindex-publisher` at `f44a634`. The crates `musicindex-search` (`e84bab5`) and `musicindex-value` (`5e35cf5`) keep their pins, because the search crate has a diff of about 11,000 lines up to `f44a634`. The build then has two copies of the search crate. A later task moves the three pins to one revision.

Pin follow-up, 2026-12-12, accepted by the orchestrator: the crates `musicindex-search`, `musicindex-value`, `musicindex-publisher` and `musicindex-build-info` use musicindex-lib `28668fe`. The build has one copy of each crate. `note_code` gives the codes `role_unavailable` and `too_many_exclusions` for the two new causes of the search crate.

Main session reading of ADR 0333 item 7, recorded as a small point inside the accepted decision: ADR 0330 item 8 asks for the kind of the other feed in the summary line. The Inbox row keeps that kind word before the role words. The view model has the row text of the core, "Label · claim", with the label "Claim".

Checks for part e: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p studio-core --lib lookup:: link_state::`, `cargo test -p studio-core --test inbox`, the Inbox and search tests of `crates/api/src/tests.rs`, `tools/node --test crates/api/ui-tests/*.test.mjs`, and the `.mjs` syntax check of each changed UI file.

## Part f: Links Inside The Collection

Read ADR 0330 item 2, as revised on 2026-12-12. Before this revision, the Inbox left out each link between two feeds of the collection. A link that a different tool wrote can have one side only. An example is the page The Doerfels of the collection "tj". Its hosted file lists Don't Forget Me, and the hosted Don't Forget Me has no `podcast:publisher`. Part f shows such a link in "To confirm".

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Inbox read | extend | crates/core/src/inbox.rs | `snapshot` keeps a candidate from a feed of the collection, and gives the other `LinkFeed` its `id`. |
| Inbox view | extend | crates/core/src/inbox.rs | `view` keeps a link to a feed of the collection, with the tests of items 2 and 3 below. |
| Hosted check of the other feed | reuse | crates/core/src/inbox.rs | `verify_candidate` reads the hosted file of the other feed, as for a feed from outside (ADR 0330 item 3). |
| Accept and Review | reuse | crates/core/src/inbox.rs, crates/core/src/pipeline.rs | Accept puts the side into the draft. Review writes it (ADR 0251). |
| Inbox test setup | extend | crates/core/tests/inbox.rs | `Setup` gets a hosted file for a feed of the collection. |

1. `snapshot` does not skip a candidate when its feed is in the collection. The other `LinkFeed` gets `id`, the GUID, the URL, the title and the medium from `link_feed` of that feed. The hosted check of the other feed stays (ADR 0330 item 3).
2. `view` does not skip a link when the other feed is in the collection. It leaves out the link when the model of the own feed (the draft, or else the written copy) has the side already. This is the existing test. It is the "pending change" of ADR 0330 item 2.
3. Main session reading inside the revised item 2: `view` also leaves out an inside link when the model of the other feed does not have its side. Then Studio has a pending change that removes that side, and Accept must not add the side back.
4. The words, the sentence, the summary, the decline and the item 13 check are as for a link from outside. A row of an inside link gets no Ask to Confirm, because the other side is already written.
5. `refresh_outgoing` and the section "Waiting for the other side" do not change. An outgoing link to a feed of the collection stays out (ADR 0331 item 1).
6. The test `inbox_finds_both_kinds_and_excludes_collection_links` asserts the old rule in its last four lines. Change those lines to the rules of items 1 and 2. Do not keep a test of the old rule.

Checks for part f: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p studio-core --test inbox`, the Inbox tests of `crates/api/src/tests.rs`, and `tools/node --test crates/api/ui-tests/*.test.mjs`.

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

- A core test gives the two kinds of ADR 0330 item 1 from index rows of a test server (item 1). Part f replaces its test of item 2.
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

Mechanical, part d, in `crates/core/tests/inbox.rs`, `crates/core/src/connector/relay.rs`, `crates/api/src/tests.rs` and `crates/api/ui-tests/`:

- A core test gives the Nostr way for a feed with a key (items 4, 5 and 9). The sender page has a key in the vault, and the receiver has a kind 10050 list on a `TestRelay`.
- A core test gives the receiver key from `MusicIndex::feed_keys` when the hosted file has no `podcast:txt` key (item 4).
- A core test selects the master publisher feed of a release (its field Publisher) and of a page (the page) (item 7). It gives two different sender keys for two releases with two publisher pages.
- Core tests give no Nostr way and the reason text of part d item 5 in each of its five cases (items 7 to 9).
- A core test opens the gift wrap with the receiver key (items 9 and 10). The wrap key is not the sender key. The seal is kind 13, and the sender key signs it. The rumor is kind 14 with the fixed text. Its `link_request` tag holds the request object with no other field.
- A core test makes the seal with a `TestSigner` and gives the same rumor (item 8).
- A relay test gives the relays of a kind 10050 list from `key_lists`.
- An API test: `POST /api/inbox/send` publishes one gift wrap to the `TestRelay`, records the way `nostr`, and gives `can_send_at` 7 days later. A second send before that time is refused (item 11).
- A Node test of the sheet model gives **Send the Request**, the "Sent on" text before 7 days, and **Send Again** after 7 days.

Mechanical, part e, in `crates/core/src/link_state.rs`, `crates/core/src/lookup.rs`, `crates/core/tests/inbox.rs` and `crates/api/ui-tests/`:

- A core test gives the link state of ADR 0333 item 3 for a row of each level, and no state for a level 2 row with no name match.
- A core test gives the label, the help text and the row text from `musicindex_publisher::LinkState`, not from a Studio string.
- A Node test gives the headings and the notes of ADR 0333 item 4, and the type lines of item 5.
- A Node test of the Inbox view model gives the label "Claim" and the row text "Label · claim" for a claim of the role label.

Mechanical, part f, in `crates/core/tests/inbox.rs`:

- A core test: a link inside the collection from index rows, with its side in the hosted file of the other feed and not in the hosted file of the own feed, gives one "To confirm" row. The other feed of the row has its `id` (ADR 0330 item 2).
- A core test: the same link gives no row when the draft of the own feed has the side (ADR 0330 item 2).
- A core test: the same link gives no row when the draft of the other feed does not have its side (part f item 3).
- A core test: Accept of an inside link puts the side into the draft of the own feed, and changes no value block.

Visual, by the main session with screenshots in the dark and the light theme:

- The row Inbox and its count in the left panel, at 390 px, 761 px and the desktop width.
- The Inbox page with rows, with no row, and with the fold open.
- The sheet "Accept the Link" and the sheet "Accept N Links".
- Part c: the section "Waiting for the other side" with rows and the fold "Confirmed" open, at 390 px, 761 px and the desktop width.
- Part c: the sheet "Ask {name} to Confirm" with each way selected, and with Music Index only.
- Part d: the sheet with the Nostr way before a send and after a send (the "Sent on" text). The sheet with each reason text of part d item 5. Each at 390 px and the desktop width.
- Part e: the search sheet with a row of each level. The tooltip of a type line shows the help text.
- Part e: a claim row of the Inbox. The hollow dot, the role word and the muted word "claim" are readable.
- Part f: a "To confirm" row of an inside link, with the collection "tj" copy or a harness link, at 390 px and the desktop width.
