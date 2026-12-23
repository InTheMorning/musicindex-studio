> Archived: superseded by [ADR 0386](../../adr/0386-the-inbox-and-link-requests.md) on 2026-12-23. ADR 0386 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0331: A Request To Confirm A Link Uses The Contact Ways Of The Other Feed

- Status: Superseded by ADR 0386
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12 by the operator, through the orchestrator session, with ADR 0330 and ADR 0332 in commit `b626eb3`.
- Proposed: 2026-12-12 by the main agent session, on the request of the orchestrator session after question 1 of the [suite note](../../notes/2026-12-12-link-requests-advice-for-the-suite.md).
- Operator choice: 2026-12-12, through the orchestrator session, quoted: "we extract any information we can from the target, then provide ways to contact based on that. nostr uses the declared key in the user's master publisher feed to send. musicindex remains anonymous".
- Orchestrator reading, 2026-12-12: Studio reads each contact item that the other feed gives, and shows only the contact ways that the other feed supports. A Nostr message is signed with the key that the master publisher feed of the user declares, not with a new random key. The anonymous path is the Music Index path.
- Operator choice: 2026-12-12, through the orchestrator session, for questions 1 and 4. The master publisher feed is the publisher page (`podcast:publisher`, the role `hosting`) of the feed with the first side. A user with two publisher pages sends with two keys (item 7). Studio sends only, and reads no relay to receive a request (item 12).
- Orchestrator choice: 2026-12-12, for questions 2 and 3. The operator did not get these questions. The request object is one JSON object with a version field, with addresses only and no free text (item 10). A request goes to the relays of the kind 10050 list of the receiver, as NIP-17 gives (item 9).
- Revised: 2026-12-12 by orchestrator choice, with task 316 part d. Item 9 names the tag `link_request` and item 10 names the fields of the request object. No other repository read a request before this revision, so Studio sets the names. A sent message cannot change, so a change of these names needs a new version number.
- Changes: none.
- Uses: [ADR 0356](0356-the-inbox.md) for the Inbox page. ADR 0356 item 15 names the section and the sheet that this ADR adds to it.
- Uses: [ADR 0074](../../adr/0074-nostr-keys-for-artists-labels-and-contributors.md) item 2 for the feed key in `<podcast:txt purpose="npub">`, and item 1 for the `npub` of `podcast:person`. [ADR 0276](../../adr/0276-a-person-has-one-list-of-nostr-keys.md) for the keys of a person. [ADR 0051](../../adr/0051-the-core-signs-nostr-events-with-secp256k1.md) for the signature of an event. [ADR 0057](../../adr/0057-the-private-network-guard-of-the-server.md) for each read and each send on a server.
- Uses: Stophammer ADR 0103 for the scheme `nostr_npub` in `source_entity_ids` of `include=source_ids`. Stophammer ADR 0049 §4 for the two sides of a publisher link.
- Bar: crosses repositories (the request reaches the tool of another user), and a sent message is difficult to change later. Without this record, an agent can send from a new random key, or send free text in a request.
- Changed by: [ADR 0333](0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md), on 2026-12-12. Item 2: the row gives the role word and "· claim", as ADR 0356 item 8 does.
- Changed by: [ADR 0335](../../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md), on 2026-12-12. Item 6: the Nostr key of a person feed is a contact item of that feed. Musicindex ADR 0144 replaces #800 as the source of person links.

## Context

ADR 0356 lists the links that wait for the side of the user. In the other direction, the feed of the user has the first side. A feed outside the collection does not have the other side. Music Index already shows that link in the Inbox of the other user, if that user has an inbox. The other user can have no inbox, or can read it rarely. Thus the user needs a way to ask the owner of the other feed.

On 2026-12-12 the operator decided that Studio takes each contact item from the other feed. Studio offers only the ways that the feed supports. A Nostr message uses the key that the master publisher feed of the user declares. Music Index stays the anonymous path.

The Studio core already reads `podcast:txt` with `purpose="npub"`, `itunes:email`, `managingEditor` and `webMaster`.

Terms:

- Outgoing waiting link: a feed of the collection has the first side of a link. The other feed is outside the collection and does not have the other side. Project term, new.
- Contact way: one method that tells the owner of the other feed about a link. Project term, new.
- Master publisher feed: the publisher feed whose key signs a Nostr request of the user. Project term, new, from the operator answer. Item 7 gives the selection.

## Decision

### The Section "Waiting For The Other Side"

1. The core finds each outgoing waiting link from the same index rows as ADR 0356 item 1, in the other direction. A release of the collection names a page outside it, and that page does not list the release. Or a page of the collection lists a release outside it, and that release does not name the page.
2. The Inbox page gets the section "Waiting for the other side" after "To confirm". Each row gives a sentence, for example "Salt Flats names Harbor Records as label", and the time of the last request, if one was sent. The row has **Ask to Confirm…**.
3. A link leaves the section when the index or the hosted file of the other feed gives its side. Then the row moves to the fold "Confirmed" for 30 days, with the date.

### The Contact Ways

4. When the sheet opens, the core reads the hosted file of the other feed and its Music Index record with `include=source_ids`. It finds these contact items:
    - The feed key: `<podcast:txt purpose="npub">` of the channel (ADR 0074 item 2), or the `nostr_npub` value of `source_entity_ids`.
    - An email address: `itunes:email` in `itunes:owner`, then `managingEditor`, then `webMaster`.
    - A website: the channel `link`.
5. The core gives each contact way that the items support. The UI shows only these ways:
    - **Music Index**: always present. The sheet says "Their Inbox shows this link through Music Index. Music Index does not name you." It sends nothing.
    - **Nostr**: present only when the other feed has a key and item 7 gives a sender key.
    - **Email**: present when the other feed has an email address. **Open an Email** opens the mail app of the user with the fixed text of item 9. Studio sends no email.
    - **Website**: present when the other feed has a website. **Open the Website** opens it. The sheet shows the fixed text of item 9 with **Copy**.
6. A person key (`podcast:person` `npub`, ADR 0074 item 1 and ADR 0276) becomes a contact item when person links come with #800. Until then, the sheet reads only the items of item 4.

### The Nostr Way

7. The master publisher feed of a request is the page in the field Publisher (the role `hosting`, in `podcast:publisher`) of the feed with the first side. When that feed is a page, the master publisher feed is that page. Thus a user with two publisher pages sends with two keys. The sender key is the key that the master publisher feed declares in `<podcast:txt purpose="npub">`. Studio makes no new key for a request. When the master publisher feed declares no key, the Nostr way is not available, and the sheet says "Add a Nostr key to {page} to send by Nostr."
8. Studio signs only when the vault or the signer of the user holds the secret of that key (ADR 0051). When it does not, the Nostr way is not available, and the sheet names the key that it needs.
9. The message is a NIP-17 direct message to the feed key. Studio sends it to the relays of the kind 10050 list of the receiver. When the receiver has no such list, the Nostr way is not available. Its text is fixed, and the user does not edit it: "{sender page} links to {other feed} as {roles}. Studio, or each tool with an Inbox, can confirm it." The rumor (kind 14) has the tag `["link_request", "{request object of item 10 as JSON}"]`. A Nostr app with no Inbox shows only the text.
10. The request object holds only addresses and no free text. Its fields are `version` (the number 1), `feedGuid` and `feedUrl` of the feed with the first side, and `otherFeedGuid` of the other feed. It has `itemGuid` only when the link has an item. An example: `{"version":1,"feedGuid":"…","feedUrl":"https://…","otherFeedGuid":"…"}`. A tool that receives it reads the public feed before it shows a request.
11. **Send the Request** is the primary button. The core records the time and the way of each sent request, and the row of item 2 shows them. **Send Again** is available after 7 days.
12. Studio reads no relay to receive a request. The Inbox stays index-only (ADR 0356 items 4 and 15). The receiver reads the alert in a Nostr app.

## Acceptance Criteria

Mechanical:

- A core test gives the outgoing waiting links of item 1 from index rows of a test server, and none for a link inside the collection.
- A core test gives the contact ways of item 5 for a feed with each set of the items of item 4, and only **Music Index** for a feed with none.
- A core test selects the master publisher feed of item 7 for a release and for a page, and gives two keys for two publisher pages.
- A core test gives no Nostr way when the master publisher feed has no key (item 7), when the signer does not hold its secret (item 8), and when the receiver has no kind 10050 list (item 9).
- A core test makes a NIP-17 message whose seal is signed by the sender key and whose tag holds the request object of item 10 with no free text.
- `tools/pages.json` and `tools/sheets.json` have entries for the section and the sheet, and their list tests pass.

Visual:

- The section "Waiting for the other side" and the sheet "Ask {name} to Confirm", at 390 px, 761 px and the desktop width, in the dark and the light theme.
- The sheet with all four ways, and with **Music Index** only.

## Consequences

- A Nostr request names its sender. The receiver can block the key of the sender.
- A request to a feed with no contact item depends on Music Index only.
- The NIP-46 permissions in `crates/core/src/nip46.rs` need `sign_event:13` for the seal. Inference from NIP-17: the gift wrap uses a new random key, and the seal is signed by the sender.

## Options Not Chosen

- A Nostr request from a new random key. Not chosen by the operator on 2026-12-12.
- A message with free text from the sender. Not chosen: a message with free text needs moderation, and the proof of a link is the public feed.
- Studio sends an email. Not chosen: Studio has no mail server, and the mail app of the user sends from the address of the user.

## Questions To The Operator

No question is open. The operator and the orchestrator answered questions 1 to 4 on 2026-12-12, as the header gives.
