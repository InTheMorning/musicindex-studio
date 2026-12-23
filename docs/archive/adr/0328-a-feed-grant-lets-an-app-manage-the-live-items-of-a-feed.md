> Archived: superseded by [ADR 0364](../../adr/0364-connected-apps-and-grants.md) on 2026-12-23. ADR 0364 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0328: A Feed Grant Lets An App Manage The Live Items Of A Feed

- Status: Superseded by ADR 0364
- Date: 2026-12-08
- Owner: operator
- Proposed: 2026-12-08 by the main agent session, from step 1 of the brief of the orchestrator session (musicindex-research `research_notes/Live RSS metadata delivery paths/hitit-feed-grant-brief.md`, commit `a17927a`). The brief gives three choices of the operator on 2026-12-08. The section "Answers Of The Operator" gives the answers to the six questions.
- Accepted: 2026-12-08 by the operator, through the orchestrator session. The operator answered questions 1, 2 and 4. The orchestrator selected option A of questions 3, 5 and 6, and these three answers stay open for the operator.
- Revised: 2026-12-08 by the main agent session, on a message of the orchestrator session from HitIt ADR 0123 packet d. The `PATCH` route of item 16 uses the semantics of a JSON merge patch (RFC 7396). A missing field stays the same. A `null` clears a field of item 6 that a live item can be without: the description, the image address, `end`, `podcast:contentLink` and the item value block. When the item value block is clear, the channel value block applies (item 9). A `null` on the title, `start` or the stream enclosure gives the status 400 with the code `field_required` and the name of the field. A clear is a change of a field of item 6, thus the check of item 24 accepts it. The client crate sends a `LiveItemPatch` with a `FieldPatch` (keep, clear or set) for each field.
- Changes: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 45 to 53 (the show grant becomes a feed grant). [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) items 19, 23, 25, 27, 28, 42 and 43 (the grant check box, the routes, the client crate and the signals). [ADR 0058](0058-grant-vaults-and-connected-apps-on-the-server.md) items 1, 6, 10 and 13 (one grant vault for each feed grant, and the refusal codes). [ADR 0324](../../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 9 (the grant of a podcast live item).
- Uses: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 36 to 41 for the live item and its checks. [ADR 0323](../../adr/0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md) for the two live values. [ADR 0161](../../adr/0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) for the checks of a stream. [ADR 0304](../../adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) item 13 for the end time. [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) for the merge of a change into a draft.
- Bar: crosses repositories (Studio, HitIt and musicindex-live-publisher), and the protocol of the connected apps is difficult to change after the apps use it. Without this record, an agent can keep one grant for each live item, or let an app change the payment routes of the channel.

## Context

The operator stopped the check of HitIt task 020 on 2026-12-08, at step 13. The show grant of ADR 0327 items 46 to 52 needs a new grant for each live item. The user made the live item in Studio, approved its grant in Review, and copied the live item `guid` into HitIt. The operator judged this more work than a start and a stop of the live item in Studio by hand.

The operator gave this direction on 2026-12-08. After a pairing with a feed in Studio, HitIt can make, prepare, start, stop and delete the live items of that feed. The choices of the operator on 2026-12-08:

1. HitIt holds the Studio key and makes each Studio call. The live publisher does no Studio work.
2. A feed grant stays until the user removes it in Studio.
3. An app can delete a live item that is `pending` or `ended`. It cannot delete a `live` item.

The reasons of ADR 0110 stay: the pairing text, the key pair of the app, the fixed live value origin and the shared client crate. The operator accepts a risk. A stolen app key can add, change and delete the live items that are not `live`, in each granted feed of that app. A stolen key can also set the item value block of those live items (item 9). It cannot change the live value origin, the channel value block or another part of the feed.

Terms:

- Feed grant: the right of one connected app to manage the live items of one feed. Project term, new.
- Show grant: the right of one connected app for one live item (ADR 0327 item 47). Project term. This ADR removes it.
- Granted write: a write that an app asks for under a grant, with no Review by the user. Project term (ADR 0327 item 50).

### Finding 1 Of The Check

On 2026-12-08, at about 01:06 UTC, the first granted write of the app "hitit test" on `studio.musicindex.org` got 423 `vault_locked`. The section "Finding 1" gives the cause in the code. A feed grant must not have the same fault. Items 11 to 15 give the rules that prevent it.

## Decision

### The Feed Grant

1. A feed grant names one feed and one connected app. It keeps the live value origin of that app (ADR 0110 item 24). A feed has at most one feed grant for each app.
2. A feed can get a feed grant when it is an album feed, a show feed or a podcast that Studio can write (ADR 0327 item 36, ADR 0324 item 8). A feed on a host with "My signer" cannot get a feed grant, because no person is present to sign (ADR 0058 item 14).
3. A feed grant ends only in these conditions:
    - The user removes the feed grant.
    - The user removes the app (ADR 0110 item 21).
    - The feed leaves the collection, or the user retires it (ADR 0299).
4. A feed grant has no end time. The 24-hour end of ADR 0327 item 49 does not apply to it.

### What An App Can Do

5. Under a feed grant, an app can do these operations on the live items of the feed, and no other operation:
    - List the live items.
    - Make a live item with the status `pending`.
    - Change the fields of item 6 of a live item that is `pending` or `live`.
    - Change the status from `pending` to `live`, and from `live` to `ended`.
    - Set, change or remove each `podcast:liveValue` of a live item that is `pending` or `live` (ADR 0323 item 9).
    - Delete a live item that is `pending` or `ended`.
6. An app can set these fields of a live item: the title, the description, the image address, `start`, `end`, the stream enclosure (address, type and length), `podcast:contentLink` (address and text), each `podcast:liveValue` and the item value block (item 9). An app cannot set the `guid`, `podcast:person` or another element.
7. Studio gives a new live item a new UUID v4 `guid` (ADR 0327 item 37). The answer gives the `guid` to the app. The `guid` does not change after that.
8. Each live value that an app sets passes the check of ADR 0110 item 26: the origin of the `uri` is the origin of the grant.
9. An app can set the item value block of a live item that it makes or changes: one `podcast:value` element and its `podcast:valueRecipient` elements. When the app sets no item value block, the value block of the channel applies. The checks of the value block of a release apply, and the live value origin of ADR 0110 item 24 does not change. The reason of the operator: HitIt keeps its key safe, and Studio can remove a stolen key (item 3).
10. The checks of ADR 0327 item 39 and ADR 0161 apply to each granted write. Studio refuses a live item with no stream, with no `start`, or with a status that is not `pending`, `live` or `ended`. The refusal is 422 `live_item_invalid`, and it names the field. When an app changes the status to `ended`, the core sets the end time as ADR 0304 item 13 gives.

### The Grant Vault

11. A feed grant on a host that needs a secret has one grant vault. ADR 0058 items 1 to 5 give its format, as for a show grant. The grant vault holds the secrets of the host of the feed XML only.
12. Studio makes the grant vault when the user approves the feed grant (item 20). The user vault must be open at that time. Studio refuses the approval with 423 `vault_locked` when the user vault is locked. Thus a feed grant on a host with a secret is never active with no grant vault.
13. The grant vault key does not change after a write of the feed by the user. Studio makes the grant vault again only in two conditions (ADR 0058 item 7). The user changes the secret of the host of the feed XML, or moves the feed XML to a different host.
14. The refusal of a granted write gives the cause in its code:
    - 409 `grant_key_stale`: the key in the request does not open the grant vault. The client crate gets the wrapper again and sends the request again, one time.
    - 423 `grant_vault_incomplete`: the grant vault does not hold a secret that the host needs. The user must open the vault in Studio one time. Studio then makes the grant vault again.
    - The route never gives 423 `vault_locked` to an app, because the state of the user vault has no effect on a granted write.
15. A granted write uses only the host of the feed XML. The diff of a granted write plans no file operation, and it does not look up the host of a media file or of another feed. A media host with a secret thus does not stop a granted write.

### The Routes

16. The routes are under `/app/v1/`. Each request needs the signed event of ADR 0110 items 12 to 16. Each write has the grant vault key in its body (ADR 0110 item 23).

| Route | Body | Answer |
| --- | --- | --- |
| `GET /app/v1/feeds` | none | Each feed grant of the app: the grant ID, the feed title, the feed GUID and the live value origin. |
| `GET /app/v1/feeds/{grant_id}/wrapper` | none | The wrapper of the grant vault key (ADR 0110 item 23). |
| `GET /app/v1/feeds/{grant_id}/live-items` | none | Each live item of the feed, with the fields of item 6 and its status. |
| `POST /app/v1/feeds/{grant_id}/live-items` | the fields of item 6 | 201, with the new `guid` and the write result. |
| `PATCH /app/v1/feeds/{grant_id}/live-items/{guid}` | the changed fields of item 6 | The write result. |
| `POST /app/v1/feeds/{grant_id}/live-items/{guid}/status` | `live` or `ended` | The write result. |
| `PUT /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | `uri` and `protocol` | The write result. |
| `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | an optional `protocol` | The write result. |
| `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}` | none other than the key | The write result. A `live` item gives 409 `item_live`. |

17. The list route reads the feed XML in the release folder (ADR 0287 items 6 to 13). It thus needs no grant vault key. The write result has the version, the status of the live item and each live value, as ADR 0327 item 50 gives.
18. The routes `/app/v1/shows` of ADR 0110 item 23 go away. The client crate `studio-app-client` gives the operations of item 16, and its API tests use it (ADR 0110 item 30).

### The Approval And The Removal

19. The user approves a feed grant on the feed page, in the tab **Live Shows**. The tab has the section "Connected apps", with one row for each feed grant and the button **Let an App Manage Live Shows…**.
20. The button opens a sheet. The sheet has a select menu of the active apps and the live value origin of the selected app. It gives the list of item 5 in words. Its primary button is **Allow**. The sheet makes no feed change and needs no Review.
21. Each row of the section names the app and its live value origin, and has the destructive button **Remove**. A confirm with the title `Remove the grant of “{app}”?` comes first ([ADR 0193](../../adr/0193-a-destructive-button-is-the-first-button-of-its-row.md)). After the removal, the app gets 404 `no_grant` for this feed.
22. The page of each connected app lists its feed grants, each with **Remove**. The pairing sheet ends with a line that tells the user to open the tab **Live Shows** of a feed.
23. The list of granted writes of ADR 0327 item 52 moves to the section "Connected apps". It lists each granted write and each refused granted write, with the app, the live item, the change, the cause and the time.

### A Granted Write

24. For a granted write, Studio reads the hosted file, applies only the change, and makes its diff. Studio checks that the diff changes only the live items of item 5, and only the fields of item 6. The check ignores `lastBuildDate` (ADR 0127 item 21). Then Studio writes through `pipeline::write_draft` with the ID of that diff. The snapshot and the conflict check are the same as for each write.
25. A granted write is not an edit of the user. It never writes a change of the draft (ADR 0327 item 51).
26. ADR 0327 item 53 becomes: no write occurs without a diff that the user has seen, or a change that a feed grant of the user covers.
27. ADR 0327 item 57 stays: a connected app never gets a secret of the vault, and a granted write changes only what the grant covers.
28. Each granted write announces with a podping, as ADR 0327 item 50 gives, with no check box. The queue of ADR 0327 item 30 joins two announcements of one address within its wait.
29. Studio refuses a granted write with 409 `draft_open` while the feed has a draft with changes (ADR 0327 item 51). The app tries the write again after the user writes or discards the draft.

### The Show Grants From Before

30. No new show grant is made. The grant check box of ADR 0110 item 19 leaves the review sheet. The notice of ADR 0110 item 42 names the feed grant in place of the show.
31. The upgrade ends each active show grant. The app then gets 404 `no_grant`, and the user approves a feed grant.

### The Limits

32. A feed has at most 20 live items with the status `pending` from all apps. A create over that limit gives 409 `too_many_pending`.
33. The request limits of ADR 0110 item 40 apply to each route.

## Finding 1

This section is advisory and makes no rule. It gives four causes in the code of 0.1.0-rc.38 that give 423 `vault_locked` to a granted write. The code proves each cause. The cause of the 423 on 2026-12-08 is an inference until the operator does the checks at the end of this section.

- A. The diff of a granted write looks up the host of each library file of the feed (`crates/core/src/pipeline.rs:4563`). The host of a file is `files_connector_id`, or `connector_id` when the file has no file host (`crates/core/src/inventory.rs:329`). The grant vault holds only the secret of the host of the feed XML (ADR 0058 item 2).

    Studio marks each other host with a secret as locked (`crates/api/src/workspace.rs:1915`). The lookup thus fails with "host N needs the vault, and the vault is locked" (`crates/core/src/inventory.rs:139`). Studio records no refusal for this error (`crates/core/src/pipeline.rs:6482`). This cause applies to the first write in one condition. The media host of the feed has a secret, and it is not the host of the feed XML. Item 15 prevents it.
- B. Each write of the feed by the user makes the grant vault again with a new key (`crates/api/src/routes.rs:6429`, `crates/api/src/workspace.rs:2142`). The app keeps the key that it has (`crates/app-client/src/client.rs:316`). Its next write gets 423.

    Studio records the refusal "the grant vault did not open". This is against ADR 0058 item 7. It is a cause of the first write only when a user write came between the GET of the wrapper and the write. Item 13 prevents it.
- C. The route of the wrapper gives 423 when the grant vault file is missing, or has no wrapper for the app (`crates/api/src/routes.rs:11038` to `11040`). Studio records no refusal. When the app was not active at the time of the sync, the server log has "the grant vault of grant N failed: the app of the grant is not active". Item 14 prevents it.
- D. The grant vault leaves out a secret that the user vault does not hold, and gives no error (`crates/core/src/grant_vault.rs:49`). The write then fails the check of the secrets, and Studio records the refusal "the grant vault did not open". Item 12 prevents it.

The client crate changes each 423 to `Error::VaultLocked` (`crates/app-client/src/client.rs:519`). Thus the hint "Unlock the vault in Studio" is not correct for causes A to D. A write in the client also requests the wrapper first (`crates/app-client/src/client.rs:340`). Thus the 423 can come from the wrapper route, and not from the write route.

These checks find the cause:

1. On the page of the live show, read the list of granted writes. A refusal "the grant vault did not open" shows cause B or D. No refusal shows cause A or C.
2. Find the endpoint and the message of the 423 in the log of HitIt. The message of cause A starts with "host".
3. In Studio, compare the host of the feed XML and the file host of the test feed. Cause A needs a file host with a different secret.
4. In the deploy folder of the server, read the server log:

```sh
docker compose logs studio --since 2026-12-08T00:30:00Z --until 2026-12-08T01:30:00Z | grep -E 'grant vault|grant'
```

## Answers Of The Operator

The operator answered on 2026-12-08, through the orchestrator session. The proposed version in commit `8fcd304` gives the options of each question, with their good and bad points.

1. A granted write while the feed has a draft with changes: A, refuse, as today (item 29). Not chosen: B, a merge into the draft as ADR 0288 gives.
2. Each granted write announces: A (item 28). Not chosen: B, only a status change announces.
3. The active show grants at the upgrade: A, end each one (item 31). Not chosen: B, a change into a feed grant, because the app then gets a wider right that the user did not approve. Choice of the orchestrator, open for the operator.
4. The payment routes of a live item: the operator permits the item value block of a live item (item 9). The words of the operator: "permit for live item. hitit protects its credentials and studio can revoke a stolen key." Not chosen: A, no item value block, and B, a copy of the value block of an earlier live item.
5. The limit of pending live items: A, 20 for each feed (item 32). Not chosen: B, no limit. Choice of the orchestrator, open for the operator.
6. The place of the approval: A, the tab **Live Shows**, the list on the page of the app and a line in the pairing sheet (items 19 to 22). Not chosen: B, the page of the app only, and C, an approval in two places. Choice of the orchestrator, open for the operator.

## Consequences

- One approval covers each show of a feed. HitIt needs no copy of a `guid`.
- A stolen app key can add, change and delete the live items that are not `live` in each granted feed, until the user removes the app. It can send the payments of those live items to a different wallet (item 9). It cannot change the channel value block, the channel or the releases.
- The core changes the grant table: a grant names a feed and an app, and no live item. A migration ends each show grant (item 31).
- The client crate changes its operations, and HitIt uses it (HitIt ADR 0122 and its next ADR). The live publisher stops its Studio code (publisher ADR 0020 and its next ADR).
- ADR 0327, ADR 0110, ADR 0058 and ADR 0324 each get a "Changed by" line in the commit of the acceptance. Each of them has two or fewer "Changed by" lines.

## Checks

Mechanical. The build task adds these tests in `crates/api/src/tests/apps.rs` and `crates/core/tests/pipeline.rs`:

- An app makes a live item, sets its live value, starts it, ends it and deletes it under one feed grant. The hosted file has each step, and a second live item of the same feed needs no new grant (items 5 to 7).
- A delete of a `live` item gives 409 `item_live` (item 5).
- A change of the title of the channel or of the channel value block under a feed grant is refused (items 6 and 24).
- An app sets the item value block of a live item, and the hosted file has it. A live item with no item value block uses the value block of the channel (item 9).
- A granted write while the feed has a draft with changes gives 409 `draft_open` (item 29).
- Each granted write puts one announcement in the queue (item 28).
- An active show grant from before ends at the upgrade (item 31).
- A write of the feed by the user does not change the grant vault key, and the next granted write with the old key passes (item 13).
- A change of the host secret makes the grant vault again. The next granted write with the old key gives 409 `grant_key_stale`, and the client crate gets the wrapper again and passes (items 13 and 14).
- The approval of a feed grant on a host with a secret, while the user vault is locked, gives 423 `vault_locked`, and makes no grant (item 12).
- A granted write while the user vault is locked passes (item 14).
- The removal of a feed grant gives 404 `no_grant` to the app (item 21).
- The 21st pending live item gives 409 `too_many_pending` (item 32).

Visual: the section "Connected apps" of the tab **Live Shows**, the sheet of item 20 and the confirm of item 21, at 1100 px and at 390 px.

Human, by the operator: HitIt pairs with Studio on the server, makes a show, starts it and ends it, with the user vault locked.

## Alternatives Considered

- Keep the show grant, and let the app ask for a new show grant. Not chosen: the user still approves each show.
- A grant for each app on each feed of the user. Not chosen: the user does not approve the feeds one at a time, and a stolen key gets each feed.
- The live publisher keeps the Studio calls. Not chosen by the operator (choice 1).
