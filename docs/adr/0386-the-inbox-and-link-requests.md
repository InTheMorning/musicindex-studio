# ADR 0386: The Inbox And Link Requests

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0331](../archive/adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md), Contact Ways for Link Requests.
- Supersedes: [ADR 0333](../archive/adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md), Shared Link States.
- Supersedes: [ADR 0334](../archive/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md), Inbox Claim Groups and People Markers.
- Supersedes: [ADR 0356](../archive/adr/0356-the-inbox.md), The Inbox.

## Context

The Inbox shows links that wait for a decision of the user. A waiting link has a first side, and a feed in the collection lacks the other side. An outgoing waiting link has its first side in the collection and lacks its side in an external feed. The Inbox lets the user ask the owner to add that side.

The two sides of a publisher link use the same `rel`. [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 6, 7 and 55.

## Decision

### Find And Read Waiting Links

1. The core reads `GET /v1/feed-problems?guid={guid}` for each page and release of the collection. It reads all pages of results. The node serves the index result without a feed read. Stophammer ADR 0129 owns this API.
    - On a collection page, `music_to_publisher` identifies a release that names the page.
    - On a collection release or playlist, `publisher_to_music` or `publisher_to_playlist` identifies a page that lists the release or playlist.
    - The core uses only rows with `kind` set to `waiting_link`, a `waiting_link` object, and a null `track_guid`. The direction must agree with the collection feed.
2. The core also shows a waiting link between two collection feeds when one hosted side is missing and no draft adds that side. It hides the row if a draft removes the first side. **Accept** and **Decline** work as for an external link. Review writes the two sides of a link between collection feeds. [ADR 0369](0369-review-and-write.md).
3. The public feed is the proof of a link. The core shows a candidate only after it finds the first side in the other feed.
    - When the index gives a `feed_medium` for a page candidate, the core accepts only `publisher`, with no difference between capital and small letters. It skips other media before the feed read.
    - If the public feed does not confirm the link, the Inbox omits the record. The shell logs one line for that record with the two GUIDs, the public address and the cause. The log address has no user name, password or query.
4. The core does these reads at startup after the checks for external changes, and when the user selects **Refresh**. At startup, it makes one index read for each page and release of the collection. It makes one read for each hosted file of a waiting link. For a release with credits, it also makes one index read of the credit links. For each person feed, it makes one index read and one read of the hosted file. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 31 to 33.

    Studio makes no request to a Nostr relay during the Inbox read. Each server read and send follows the network policy. The Inbox shows the time of the last read. If the index read fails, the Inbox keeps the last result and shows the error. A failed read of one person feed does not stop the refresh. With no earlier result, it is empty. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 63.
5. The core supplies the two feeds, the link state, the sentences, the roles from the `rel` of the first side, and the read time. The UI displays these values and formats the time. The UI calculates no waiting link. An Inbox link keeps only known roles. Studio shows and accepts only these roles in a claim. [ADR 0383](0383-catalog-and-overview.md) items 7, 22 to 25, 73, 88 and 140.
6. An external person feed can make a claim on a collection release. The person-feed rules give the conditions, the row text, the effect of **Accept**, and the requirement for Stophammer indexing. [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) items 13, 14 and 19. Musicindex ADR 0144 owns the format.

### Inbox Navigation And Sections

7. The bottom group of the left panel starts with **Inbox** and the Lucide icon `inbox`. Then it shows People, File hosts, Settings and Lock Studio in sequence. [ADR 0332](0332-people.md) item 36 gives the positions of the other rows.
8. The Inbox row uses the class `count badge` for the count of "To confirm" plus "To repair". It hides the count at zero. [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) item 9.
9. The page starts with "To repair" when that section has a row. Then it shows "To confirm", "Waiting for the other side" when it has rows, the "Confirmed: N" fold when it has rows, and the "Declined: N" fold when it has rows. When "To confirm" is empty, it says "No link waits for your side." [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) item 10.
10. **Decline** writes no feed. It moves the link to the closed fold "Declined: N" with the cause "Declined". The fold holds only rows that the user put aside. **Show Again** restores a declined link with proof. The fold also holds rows from **Keep the GUID**. [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) item 12.

### Claim Groups And Rows

11. The core gives each "To confirm" row a relation from the proof read, the catalog and People. This needs no other network read. The UI calculates no relation.
    - `own`: the other feed is in the collection.
    - `known`: an external feed shares a feed URL host, credits a person in People, or pays a wallet address of a person in People. The core compares credit names in their normal form or uses a Nostr key.
    - `stranger`: each other verified row.
12. The core uses the same data for the facts and the relation. The UI calculates no fact. The core gives the facts in this sequence. A row with relation `own` has no facts.
    - "Feed on {host}, the host of N of your feeds" or "Feed on {host}. You have no feed on that host."
    - "Credits {name} from your People list" or "No website, no Nostr key, no person in common with you".
    - "Its value block pays {names}" or "Its value block pays N addresses that are not yours". Show this line only if the feed has a value block.
13. "To confirm" shows one row per waiting link and hides empty groups. The groups have these headings and lead texts, in this order:
    - "From feeds you do not know · N": "Someone you do not know says that their feed and a feed of yours belong together. **Check each fact before you accept.**"
    - "From feeds you know · N": "These feeds share a host, a person or a payee with you."
    - "Between your own feeds · N": "One of your feeds lists another of your feeds, but the second feed does not link back. **Accept** writes the link back after Review. **Decline** writes nothing. No payment changes."
14. **Accept All N…** shows only in the heading of "Between your own feeds" when that group has two rows or more. The sheet includes only eligible rows from that group. This keeps external claims out of a batch.
15. A row shows the sentence and the summary line, then **Decline** and primary **Accept** when available. It then shows the proof line, the facts as a list, the blocked line if one applies, and the fold "What Accept and Decline do". The summary gives the other feed type when known, then the claim text, as in "Album · Label · claim". Musicindex ADR 0080 R-WORD-1 gives the type of a music feed.
16. The proof line of a claim from a release says "Its hosted file names your page." The proof line of a claim from a page says "Its hosted file lists your release." Then each proof line says "Studio read it at {time}." **Open Their Feed** opens the feed URL in the browser. The proof icon is a check in the success color for `own` and `known`. It is a warning in the warning color for `stranger`.
17. The fold "What Accept and Decline do" starts open for `stranger` and closed for `known` and `own`. The core gives the two texts from the role and direction of the link. For example, an artist claim on a release by Middle Season can have these texts.
    - Accept: "Middle Season lists this release, and apps show Middle Season as its artist. Accept only if Middle Season made it. No payment changes."
    - Decline: "Studio writes nothing. Middle Season still lists the release, but apps show it only as a claim."
18. The fold shows the two texts side by side, or in one column below 760 px. Below 520 px, put **Decline** and **Accept** on their own line below the summary, at the right.

### Accept A Link

19. **Accept** opens "Accept the Link". **Accept All N…** opens "Accept N Links" with the same content for each link. The sheet shows the side in the other feed and the side that the collection feed gets. It shows the roles as check boxes that the user can clear. [ADR 0383](0383-catalog-and-overview.md) items 23, 73 and 88.
20. The primary button is **Review in N Feeds**, or **Review in 1 Feed** for one feed. It adds the missing side with only the selected roles to each applicable draft and opens Review. Each feed write from the Inbox goes through Review. Review writes the feed and sends the podping. Accept changes no value block or split. [ADR 0369](0369-review-and-write.md).
21. For a page that lists a release, Accept adds a `podcast:remoteItem` in `podcast:publisher` of the release. If the release has a different page for a role of the link, the row names that page. It offers **Decline** only. A row also offers only **Decline** when the feed that gets the link is not on a connected file host. The row then gives this cause. [ADR 0381](0381-the-start-and-the-add-pages.md).

### Outgoing Links And Contact Ways

22. The core finds outgoing links from the written side and the same index rows in the other direction. A collection release names an external page that omits it, or a collection page lists an external release that omits the page. This section only shows links to feeds outside the collection. After a write, the core also adds each such link that the new file has and the file before the write did not have. Music Index is not necessary for that row. A credit that links to a person feed gets its row only from the index. The next refresh confirms the link when the hosted file of the other feed has its side.
23. The page of an artist shows the same state and **Ask to Confirm…** on the row of the release ([ADR 0383](0383-catalog-and-overview.md) item 73). An outgoing row in the Inbox shows its sentence, the claim summary and **Ask to Confirm…**. For example, the sentence can say "Salt Flats names Harbor Records as label." The summary starts with the type of the other feed when known. Then it gives the role words and "· claim". With no type, it starts with the role words.

    If the core records a request, the row shows "Asked by {way} on {date}". **Ask to Confirm…** opens "Ask {name} to Confirm".
24. A confirmed link leaves "Waiting for the other side" when the index or the hosted file of the other feed gives its side. It moves to the closed fold "Confirmed: N" for 30 days and shows "Confirmed on {date}".
25. When the sheet opens, the core reads the hosted feed and its Music Index record with `include=source_ids`. It takes these contact items:
    - The channel feed key in `<podcast:txt purpose="npub">`, or the `nostr_npub` value of `source_entity_ids`. [ADR 0378](0378-credits-and-nostr-keys.md) item 2 and Stophammer ADR 0103.
    - The first email address from `itunes:email` in `itunes:owner`, then `managingEditor`, then `webMaster`.
    - The channel `link` when it is an HTTP or HTTPS website.
    - The Nostr key of a person feed is also a contact item. [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) item 18.
26. The core uses the contact items to supply each available contact way. The sheet shows only these ways in "Way". The sequence is Email, Website, Nostr, then Music Index. The first available way starts selected.
    - An email address gives **Email**. The sheet shows the address and the fixed text. **Open an Email** opens the user's mail app. The `mailto:` subject is "Confirm a link to {other title}". The body is the fixed text. Studio uses RFC 6068 encoding and sends no email.
    - A website gives **Website**. The sheet shows the address and the fixed text with **Copy**. **Open the Website** opens the site.
    - **Nostr** needs the keys, signing access and relay list of items 28 to 30. When the receiver has a key and a condition in items 28 to 30 prevents a send, the sheet shows one cause below "Way".
    - **Music Index** is always available. The sheet says "Their Inbox shows this link through Music Index. Music Index does not name you." This way sends and records nothing.
27. Email, Website and Nostr use this fixed text: "{sender page} links to {other feed} as {roles}. Studio, or each tool with an Inbox, can confirm it." The text includes " as {roles}" only when there are roles. The sender cannot edit the text.

### Nostr Requests

28. The master publisher feed is the feed with the first side if that feed is a page. For a release, it is the page in Publisher, with the role `hosting` in the written `podcast:publisher`. Studio sends only from a publisher page in the collection. Each page uses the key it declares in `<podcast:txt purpose="npub">` as its sender key. The sheet gives these causes.
    - If the release has no page in Publisher, the sheet says "Add a publisher page to {release title} to send by Nostr."
    - If the collection does not contain the page in Publisher, the sheet says "{page title} is not in Studio. Studio sends by Nostr only from a publisher page in Studio."
    - If the page has no key, the sheet says "Add a Nostr key to {page} to send by Nostr."
29. Studio signs only with the vault or a connected NIP-46 signer that holds the secret of the sender key. When each can sign, Studio uses the vault. The Nostr way is unavailable without the secret. The sheet says "To send by Nostr, Studio needs the secret of {short npub}. Add it to a file host, or connect a signer with that key." [ADR 0365](0365-file-host-connectors.md).
30. Studio sends the NIP-17 direct message to the other feed's key. It uses a maximum of 3 relays from the newest kind 10050 list of the receiver, in list sequence. Without a receiver relay, the Nostr way is unavailable. The sheet says "{other title} has no list of relays for messages, so Studio cannot send by Nostr."
31. The NIP-17 rumor is kind 14 and has the fixed text and the tag `["link_request", "{request object as JSON}"]`. The sender signs the kind 13 seal. NIP-46 permissions in `crates/core/src/nip46.rs` include `sign_event:13`. The kind 1059 gift wrap uses a new random key. A Nostr app without an Inbox shows only the text.
32. The request object contains addresses only. It has `version` with the number 1, `feedGuid` and `feedUrl` of the first side, and `otherFeedGuid` of the other feed. It has `itemGuid` only for an item link. Each change to the tag name `link_request` or to a request field name requires a new version number. A tool that receives a request reads the public feed before it shows the request.
33. The Nostr way shows the sender page and short key, the receiver short key and the fixed text. **Send the Request** is the primary button for the first send. For 7 days after a Nostr send, the sheet has no send button. It says "Sent on {date}. You can send again on {date + 7 days}." Then it offers **Send Again**. Email and Website actions leave the Nostr timer unchanged.
34. The core records the time and way after a relay accepts a Nostr send. The sheet closes after the relay accepts it. For Email and Website, the core records the time and way when the user selects **Open an Email**, **Open the Website** or **Copy**. The row shows the last recorded time and way.
35. The Inbox receives through Music Index only. The public first side is the anonymous request, which Music Index finds without sender identity. Studio reads no relay to receive a request. The receiver reads a Nostr alert in a Nostr app and can block the sender's key.

### Shared Link States And Search

36. The states are Confirmed, Role from the release, Claim and Name. The core supplies the label, help text, marker and row text from `musicindex_publisher::LinkState` for each row with a state. The UI uses these values without calculating a state or duplicating its words. Studio pins a published revision of musicindex-lib with `link_state`. Musicindex ADR 0143 R-LINKSTATE-1 to R-LINKSTATE-4.
37. The core gives the search rows their link states from the three levels. A name match follows [ADR 0379](0379-the-page-of-a-person.md) item 54. A row is a feed, so no row has the state Name.

    | Level | Link state | Heading | Note |
    | --- | --- | --- | --- |
    | 1 | Confirmed when `agreed_roles` is nonempty | "Confirmed" | "The feed and its releases name each other and give the role." |
    | 2 | Role from the release for a match, with the role "Artist". Otherwise no state. | "Two-way links" | "The feed and its releases name each other. The role comes from the release, or they give no role." |
    | 3 | Claim when `two_way_link_count` is 0 | "Claims" | "No release names this feed back. Only the name matches." |

38. The sheet keeps the level sequence. The type line uses the shared row text and the release count where applicable. [ADR 0379](0379-the-page-of-a-person.md) item 53.
    - A filled dot identifies a Confirmed row. Examples are "Artist · N releases" and "Label · N releases". Musicindex ADR 0158 R-AGREED-2 gives the agreed roles.
    - An inferred artist has "Artist · role from the release · N releases" and a hollow artist dot.
    - A level 2 row without a match has "Feed · two-way links, no role". A claim has "Claim" and a hollow feed dot.
39. A type line with a link state uses the state's help text as its tooltip and as the accessible description of its row. Hide the dot from screen readers because the words give the state. Musicindex ADR 0068 R-STATUS-1 item 4.
40. Incoming and outgoing claim rows have "Claim" as the view model label. A claim with a role shows the hollow dot in the role color, the role word, and "· claim" in the muted text color. Example: "Label · claim". A row in the "Confirmed: N" fold shows its date and has no claim state.
41. The line "⚠ {page} does not list it yet" identifies the page that must list the release. [ADR 0369](0369-review-and-write.md) item 36. The Catalog and page-head feed dot shows the feed role. [ADR 0383](0383-catalog-and-overview.md) items 11 and 19 to 21. The People labels "In the credits of this feed", "Only in Studio" and "Already linked" describe a person in Studio.

### People Markers

42. The core supplies the People row markers and compares names. The UI calculates no name match. The UI displays the markers on a line below the role line. The markers replace the line "Linked to {feed}, {feed}". [ADR 0332](0332-people.md) item 37.
    - "Artist page: {title}" or "Label page: {title}" for each linked publisher feed, with its role dot. [ADR 0383](0383-catalog-and-overview.md) item 11.
    - "{title} has an artist page. Link It" or "{title} has a label page. Link It" as an action button for an unlinked collection publisher feed. Its normal title must match the normal nickname or name of the person.
    - "Person feed", or "No person feed" in outline. [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) item 15 gives the condition of each.
43. **Link It** opens **Profile** with the same pending change as an add in "Linked artist and label pages". **Save** uses the same credit offers as the other link actions. Each feed write goes through Review. The user is the evidence of each link. [ADR 0332](0332-people.md) items 19 and 44, [ADR 0379](0379-the-page-of-a-person.md).
44. The hint below the People list starts with "An artist or label page is a feed of releases." The hint then has two more sentences for the person feed. [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) items 15 to 17 and 19.

## Rejected Options

- A new random sender key for Nostr gives no publisher identity.
- Free text needs moderation. The public feed gives the proof.
- An email from Studio needs a mail server. The mail app uses the user's address.
- One claim list can mix claims from strangers with claims that the user accepts together.
- Music Index does not give the date when it first saw the other feed.
- One search level for each link state leaves out a two-way link without a state.
- A separate set of link state words in the UI can give different words for the same state.
- A line that says only "Claim" does not identify the page that must list the release.
- People markers for existing pages only hide who has no page.
- A direct Accept write bypasses Review and duplicates the write path.
- Inbox below People makes the count harder to see.
- Messages as the source of Inbox rows need a shared request format. The index already supplies publisher links.

## Open Points

- The operator has an open decision on a browser signer (NIP-07) for link requests. [UI findings, finding 229](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- The proof line uses "at" before a date. The proposed change to "on" before a date is open. [UI findings, finding 218](../reviews/2026-11-23-ui-findings.md#finding-218-at-stands-before-a-date-in-seven-texts).
- The Inbox UI for GUID repairs awaits task 361. [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 9 to 12.

## How This Decision Is Checked

- `crates/core/tests/inbox.rs` checks link directions, hosted proof, links inside the collection, role conflicts and selected draft roles. It also checks relation facts, outgoing confirmation, contact ways, sender selection, the Nostr message and the send interval. It checks the five messages for unavailable Nostr sends.
- `crates/core/src/connector/relay.rs` checks that `key_lists` gives the relays of the newest kind 10050 list in list sequence.
- `crates/api/src/tests.rs` checks Decline and Show Again, the log line, draft changes, the last result on index error, request records and Nostr send.
- `crates/api/ui-tests/inbox.test.mjs` checks the panel sequence and display of a supplied count. It checks claim groups, batch eligibility, fold states, link text and the Accept and Nostr sheet models.
- `crates/core/src/lookup.rs` and `crates/core/src/link_state.rs` check the search states and the shared link words. `crates/core/src/people.rs` checks the page markers. `crates/api/ui-tests/people.test.mjs` checks the search headings, notes and type lines, and the People markers and pending **Link It** action.
- `crates/api/ui-tests/page-list.test.mjs` checks route coverage in `tools/pages.json`. `crates/api/ui-tests/sheet-list.test.mjs` checks dialog coverage in `tools/sheets.json`.
- Examine the Inbox entry in `tools/pages.json` for "Waiting for the other side". Examine the request sheet entry in `tools/sheets.json`. Run the two list tests.
- Walk the Inbox at 390 px, 761 px and 1280 px in the dark and light themes. Examine the sidebar count, the three claim groups and the empty text. Examine the hollow dot, role word and muted text.
- Examine an empty Inbox with no fold at 390 px and 1280 px. Then examine "Declined: 1" closed and open at these widths.
- Examine the two row buttons at 390 px and each Accept sheet. Examine a "To confirm" row of a link between collection feeds at 390 px and the desktop width. Examine the fit at 390 px and 761 px. Use `$edges()` for the layout check. [ADR 0376](0376-shell-navigation-and-page-fit.md) item 141.
- Walk "Waiting for the other side" and "Ask {name} to Confirm" at 390 px, 761 px and 1280 px. Use the dark and light themes. Open the "Confirmed: N" fold. Examine the sheet with all four ways and with Music Index only. Select each contact way in turn.
- Examine the Nostr sheet before a send and after a send. Examine each message for an unavailable Nostr send. Use 390 px and the desktop width in the dark and light themes.
- When the GUID repair UI is available, examine "To repair" with one row and with three rows. Use 390 px and 1280 px in the dark and light themes. [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) visual checks.
- Examine the search sheet with all three levels and a help tooltip in the dark and light themes. Examine each applicable People marker in these themes at 390 px.
- Examine a person feed claim and its People markers at 390 px in the dark and light themes. [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) visual criteria.
- The [operator human checks](../runbooks/operator-human-checks.md) have no open check for these rules.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0331 | 1: 22. 2: 9, 23, 40. 3: 24. 4: 25. 5: 26, 28, 29, 30. 6: 25. 7: 28. 8: 29. 9: 27, 30, 31. 10: 32. 11: 33, 34. 12: 35. Revision: 31, 32. Consequences: 26, 31, 35. |
| ADR 0333 | 1: 36. 2: 36. 3: 37, 38. 4: 37, 38. 5: 38. 6: 39. 7: 15, 23, 40. 8: 41. 9: 41. Consequences: 36. |
| ADR 0334 | 1: 11. 2: 11. 3: 12. 4: 13. 5: 9, 13. 6: 14, 19. 7: 15, 16, 17, 18, 21. 8: 17. 9: 17. 10: 18. 11: 42, 44. 12: 43. 13: 44. 14: 44. 15: 42. Consequences: 11, 13, 14, 43. |
| ADR 0356 | 1: 1. 2: 2. 3: 3. 4: 4, 35. 5: 5. 6: 7. 7: 8. 8: 3, 9, 10, 13, 14, 15, 16, 17, 18, 23, 40. 9: 9. 10: 10. 11: 19. 12: 20. 13: 21. 14: 20. 15: 22, 23, 35. 16: 6. Invariants: 3, 20. Consequences: 1, 3, 4. |
