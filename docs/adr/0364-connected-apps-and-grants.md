# ADR 0364: Connected Apps And Grants

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0058](../archive/adr/0058-grant-vaults-and-connected-apps-on-the-server.md), Grant Vaults.
- Supersedes: [ADR 0110](../archive/adr/0110-a-connected-app-signs-each-request-with-its-own-key.md), Signed App Requests.
- Supersedes: [ADR 0328](../archive/adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md), Feed Grants.

## Context

A feed grant lets one connected app manage the live items of one feed. In a granted write, the app asks Studio to write a change that the feed grant covers. The user does not review each change. The app pairs with Studio and signs each request. Studio controls the collection, the vault and the write. A grant vault supplies the secret of the host of the feed XML when the user vault is locked.

## Decision

### App keys and pairing

1. Each connected app makes its own secp256k1 key pair and keeps its private key. The app selects its key storage, such as a file with mode 0600 or the operating system key store. Studio does not make, receive, show or keep the private key of an app.
2. Studio keeps the public key as 64 lowercase hexadecimal characters. On a server, each app public key can be active in only one account. It refuses a Nostr sign-in key of any account on that server with 400 `app_key_is_sign_in_key`.
3. **Connect an App** asks only for **Name of the app**. The recent unlock rule for `POST /api/v1/apps` is in [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) items 2 and 7.
4. Studio makes a waiting app and gives its pairing text one time. The text contains the public origin of Studio and a code, for example `https://studio.musicindex.org#pair=K7M2-Q9XD`. The code has 8 random Crockford base32 characters. Studio keeps only the SHA-256 of the normalized code.
5. Studio and the client accept the code without regard to case. They ignore spaces and hyphens, read `O` as `0`, and read `I` and `L` as `1`.
6. The pairing text uses the secret control of [ADR 0362](0362-vault-and-keys.md) items 21 to 25. **Copy** works while the text is hidden, and then shows **Copied**. Studio writes to the clipboard only on selection of **Copy**. The address bar, the page title, the waiting row, notifications and errors omit the text.
7. While the notice is open and the app is waiting, Studio reads its state at intervals of 2 seconds. When the app pairs, the notice shows “Connected”. Studio removes the pairing text from the page.
8. The code works one time and expires 15 minutes after issue. Studio removes the waiting app and its code at expiry, or when the user selects **Remove** on the waiting row. **Done** before pairing also removes them. The notice tells the user to select **Done** after the app says that it is connected.
9. The user gives the pairing text to the app. The app makes its key pair and signs `POST /app/v1/pair` with the new key. The body contains `code` and `live_value_origin`. Studio uses the code hash to find the waiting app. It records the public key and live value origin and makes the app active.

   Studio sends no long-term secret to the app. The app sends no long-term secret to the user.
10. An unknown or expired code gives 401 `app_code_invalid`. A code that an app used in the last 15 minutes gives 409 `app_code_used`. The error tells the user that a different program possibly used the pairing text and that the user must remove that app. A key active in a different account gives 409 `app_key_in_use`.
11. The live value origin is the scheme, host and port of the address where listeners get the live value. It uses `https` or `wss`. The origin has no path. An invalid origin gives 400 `live_value_origin_invalid`. To change the origin, the user connects the app again.

### Signed requests and the server index

12. The server serves `/app/v1/` on its configured public origin and applies the `Host` rule of [ADR 0204](0204-feed-files-moves-and-the-server.md) item 41. The desktop needs a loopback `Host`. The server accepts app requests without a browser `Origin`. See [ADR 0305](0305-shell-and-navigation.md) items 1 to 13 for access to the local API.

    Only the app credential opens `/app/v1/`. A session cookie gives no access to these routes. `/api/` and `/auth/` refuse this credential.
13. Each app request has `Authorization: Nostr <base64 event>`. The NIP-98 event has kind 27235 and these tags.

    - `u` gives the full request address. Studio uses its configured public origin to calculate the expected address. It does not use the `Host` header.
    - `method` gives the HTTP method.
    - `payload` gives the SHA-256 of the raw bytes of the body. Each request with a body needs this tag.

14. Studio refuses a body above 64 KiB before it calculates the hash. It checks the hash before it reads the JSON. A body above the limit gives 413 `body_too_large`.
15. Studio gives 401 `app_signature_invalid` in these conditions.

    - The event kind, ID or signature is incorrect.
    - The key does not belong to an active app in the workspace. Only `POST /app/v1/pair` accepts a new key.
    - The event's `created_at` differs from the server time by more than 60 seconds.
    - The `u` or `method` tag differs from the request in one or more characters.
    - For a request with a body, the `payload` tag is missing or its hash is incorrect.
    - Studio accepted the same event ID in the last 120 seconds.
    - The event's `created_at` is more than 60 seconds before the latest `created_at` that Studio accepted from the app.

16. The workspace keeps accepted event IDs for 120 seconds in its collection. It also keeps the latest accepted `created_at` for each app there. These records survive a restart. Studio records the event ID before the route runs. The app signs a new event if the route fails after that step.
17. Logs omit request bodies, `Authorization` headers, signed events, pairing texts and grant vault keys.
18. Studio records the time and client address of the last accepted request of each app. Only the account user sees those details under “Last used” in “Connected apps”. The row also shows the short key and the live value origin. The core uses `short_address` from `musicindex-value` for the short `npub`. Its form is the first 10 characters, “…” and the last 8 characters, per musicindex ADR 0076 R-ADDRESS-1.
19. In `server.sqlite`, the server maps each app public key to its account and each pairing code hash to its waiting app. The server rebuilds the index from user collections at each start. Each user collection keeps its apps, as on the desktop.
20. The server permits 60 requests for each app public key in each minute. It permits 20 requests with unknown keys, incorrect signatures or incorrect codes for each client address in each hour. Requests above the limits give 429 `too_many_attempts`.

### Feed grants and the user interface

21. A feed grant names one feed and one app and keeps the live value origin of that app at approval. The core grant table records the feed and the app. The grant record contains no live item GUID. A feed has at most one active grant for each app. A different app or a copy of the app needs its own approval.
22. A writable album, show feed or music podcast can get a feed grant. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 36 and [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 8. A host with “My signer” cannot get a feed grant, because no person is present to sign. Studio disables approval and shows “Connected apps cannot write to a file host with My signer, because no person is present to sign.” A read-only, hidden or deleted feed cannot get a grant. A `manual` host needs an upload by a person. See [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 1 to 5.
23. A feed grant has no expiration time. It ends only when the user removes the grant, removes the app, removes the feed from the collection or retires the feed. It stays when a live item ends or leaves the feed. The user can remove an app at any time. The retire rules are in [ADR 0299](0299-feed-moves-and-retirement.md) items 108 to 112.
24. The user approves a grant in “Connected apps” on the **Live Shows** tab of the feed. The section has one row for each active grant and the button **Let an App Manage Live Shows…**. With no active app, the section directs the user to “Connected apps” in **Settings**.
25. The button opens a sheet. Its **App** select menu lists active apps with no grant on this feed. The sheet shows “Live value address” with the selected app's origin and lists the operations of item 34. Its primary button is **Allow**.

    If approval needs the locked user vault, Studio first asks for an unlock. Approval makes no feed change. Review has no grant control or approval step.
26. The grant row shows the app name, its live value origin and the destructive **Remove** button. Studio first shows `Remove the grant of “{app}”?` with **Remove** and **Cancel**. The confirm says “This app can no longer change the live shows of this feed.” The button order and focus follow [ADR 0193](0193-a-destructive-button-is-the-first-button-of-its-row.md) items 1 and 5. After removal, the app gets 404 `no_grant` for that grant.
27. The page “Connected apps” lists each app's active grants with the feed title and **Remove**. The pairing notice ends with “To allow live show changes, open the Live Shows tab of a feed.”
28. Each editor page of the feed shows a notice at the top when its draft has changes and an active grant exists. The core supplies `grant_blocked_by_draft` with the feed state. The title is “The feed grant of {app} cannot be used while this draft has changes”. The text is “Write or discard the draft to allow live show changes. Select Review to write it.”
29. “Granted writes” in “Connected apps” on **Live Shows** lists writes and refusals with the app, live item, change, cause and time. The record keeps the live item GUID. The list keeps the history of ended feed grants and earlier show grants. Refusals include changed drafts, ended grants, invalid live values and grant vault errors.

### Grant vaults

30. A feed grant on a host with a secret has one grant vault. Its file is `grants/<grant ID>.json` in the user's data folder. The file has mode 0600 on Unix. For file access on Windows, see [ADR 0362](0362-vault-and-keys.md) item 45.

    The grant vault uses the format of [ADR 0362](0362-vault-and-keys.md) items 6 to 12 and has its own random key. The grant vault holds only the secrets of the host of the feed XML. For nsite with “Key in the vault”, these include the site key.
31. Studio keeps the grant vault key only as a record in the user vault. The grant vault holds one encrypted wrapper for the app that the grant names. The core uses its existing secp256k1 and NIP-44 version 2 code to encrypt the key for that app. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 12. A new app gets no wrapper for an existing grant.
32. If the XML host needs a secret, Studio makes the grant vault before it activates the feed grant. For approval on that host, the user vault must be open. If it is locked, Studio refuses approval with 423 `vault_locked` and makes no grant.
33. A user write keeps the grant vault key. Studio replaces a complete and usable grant vault only when the XML host secret changes or the feed XML moves to a different host. The user vault must be open. Studio also repairs an incomplete grant vault at unlock.

    When a grant ends, Studio removes its vault file and wrapper. Removal of the app ends its grants immediately. Studio removes the key record when the user vault is open. The previous key opens no current grant vault.

    The grant vault holds the full XML host secret. A copy of the server disk alone does not disclose the host secret. The app private key alone gives no access to the host secret. A person with the disk copy and the app private key can read the host secret. On the desktop, a person with access to the computer can get the grant vault file and the app private key.

### Live item operations

34. A feed grant permits only these operations on the live items of the feed.

    - List the live items or make a new item with status `pending`.
    - Change the fields of item 35 on a `pending` or `live` item.
    - Change `pending` to `live`, or change `live` to `ended`.
    - Set, change or remove live values on a `pending` or `live` item.
    - Delete a `pending` or `ended` item.

35. The app can set the title, description, image address, `start`, `end`, and stream enclosure address, type and length. It can set the address and text of `podcast:contentLink`, each `podcast:liveValue`, and the item value block. The app cannot set the `guid`, `podcast:person` or any other element. Studio generates and returns a UUID v4 `guid` at creation. That `guid` is permanent. The core supplies the stream alternate enclosure under [ADR 0353](0353-a-live-item-has-an-alternate-enclosure-for-its-stream.md) items 10 and 11.
36. The core checks each `podcast:liveValue` that an app sets. The origin of its `uri` must be the same as the origin of the grant. The `uri` has at most 2048 characters. The `protocol` has 1 to 32 characters from letters, digits, `.` and `-`. A value that fails these checks gives 400 `live_value_invalid`. See [ADR 0323](0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md) items 8 to 12 for the checks and operations on each value.
37. The item value block has one `podcast:value` and its `podcast:valueRecipient` elements. The release checks apply to this block. An invalid block gives 422 `live_item_invalid` with the field `value`. With no item value block, the block of the channel applies.

    A stolen app key can send live item payments to a different wallet on each granted feed. This risk continues until the user removes the app. The key cannot change the live value origin, the channel value block, the channel or the releases.
38. Each granted write uses the live item checks of [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 39 and [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) items 1 to 9. No stream, no `start` or a status other than `pending`, `live` or `ended` gives 422 `live_item_invalid` with the field name. The stream check at start is in [ADR 0162](0162-studio-fills-and-checks-the-stream-of-a-live-show.md) item 7. At the change to `ended`, the core applies the end time rule of [ADR 0304](0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) item 13.
39. A feed has at most 20 `pending` live items from all apps. An app request to create a live item above that limit gives 409 `too_many_pending`.
40. A nonexistent, ended or different app's grant gives 404 `no_grant`. A GUID without a live item on the feed gives 404 `no_item`. Deletion of a `live` item gives 409 `item_live`. A transition outside item 34 or a change to an `ended` item gives 409 `bad_status`.

### App routes

41. The limits and signed request rules of items 12 to 20 apply to each route. Each granted write sends `grant_key` in the signed body. The app decrypts the wrapper to get this key. The live-item list reads the feed XML in the release folder without the key. See [ADR 0287](0287-library-and-file-operations.md) items 6 to 13.

    | Route | Body other than the grant key | Answer |
    | --- | --- | --- |
    | `POST /app/v1/pair` | `code`, `live_value_origin` | The identity of the paired app. |
    | `GET /app/v1/whoami` | None | The identity of the app that signed the request. |
    | `GET /app/v1/feeds` | None | Each feed grant of the app, with grant ID, feed ID, feed title, feed GUID and live value origin. |
    | `GET /app/v1/feeds/{grant_id}/wrapper` | None | The wrapper for the app that the grant names. |
    | `GET /app/v1/feeds/{grant_id}/live-items` | None | The live items, with GUID, status and the fields of item 35. |
    | `POST /app/v1/feeds/{grant_id}/live-items` | The fields of item 35 | 201, with the new `guid` and write result. |
    | `PATCH /app/v1/feeds/{grant_id}/live-items/{guid}` | The changed fields of item 35 | The write result. |
    | `POST /app/v1/feeds/{grant_id}/live-items/{guid}/status` | `status` of `live` or `ended` | The write result. |
    | `PUT /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | `uri` and `protocol` | The write result. This changes only the named protocol. |
    | `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` | Optional `protocol` | The write result. This removes the value of the named protocol. If the request omits the protocol, it removes all live values. |
    | `DELETE /app/v1/feeds/{grant_id}/live-items/{guid}` | None | The write result. |

42. The user API lists and approves grants with `GET /api/v1/feeds/{id}/grants` and `POST /api/v1/feeds/{id}/grants`. It removes a grant with `DELETE /api/v1/feeds/{id}/grants/{grant_id}`. It lists the grants of one app with `GET /api/v1/apps/{id}/grants`. Approval takes `app_id`.

    An ineligible feed gives 422 `feed_grant_not_allowed`. An inactive app gives 422 `app_required`. A duplicate active grant gives 409 `grant_exists`.
43. The write result includes the version, the live item status and each live value. The routes under `/app/v1/shows` are unavailable.
44. `PATCH` uses JSON merge patch semantics (RFC 7396). An absent field keeps its value. A `null` clears the description, image address, `end`, `podcast:contentLink` or item value block. The diff check permits each of these clears. When the item block is clear, the channel value block applies.

    A `null` for the title, `start` or stream enclosure gives 400 `field_required` with the field name. The client sends a `LiveItemPatch` with a `FieldPatch` for each field. A `FieldPatch` can keep, clear or set the value.

### Granted writes

45. In each shell, a granted write uses only the host of the feed XML. A granted write uses only secrets from the grant vault. This rule also applies when the user vault is open. The diff plans no file operation. Studio looks up no media host or host of a different feed.

    The state of the user vault does not block the write. Studio clears the keys from memory after the request. A connected app gets no secret of the vault.
46. A key that does not open the grant vault gives 409 `grant_key_stale`. The client gets the wrapper again and retries one time. If the grant vault lacks a secret that the XML host needs, Studio gives 423 `grant_vault_incomplete`. The user must open the user vault in Studio one time. Studio then makes the grant vault again. App routes omit the user vault error 423 `vault_locked`.
47. Studio reads the hosted file, applies only the granted change and makes the diff. The core checks that the diff contains only the operations and fields of items 34 and 35. For the build date and generator exceptions, see [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) item 21 and [ADR 0265](0265-a-changed-feed-names-studio-as-its-generator.md) item 11. For the move-link check, see [ADR 0299](0299-feed-moves-and-retirement.md) item 53.
48. Studio writes through `pipeline::write_draft` with the checked diff ID. The snapshot and conflict check follow [ADR 0365](0365-file-host-connectors.md) items 16 and 17. A write requires a diff that the user has seen or a change that the user's feed grant covers. For the server vault access rule, see [ADR 0362](0362-vault-and-keys.md) item 5.
49. Studio does not count a granted write as a user edit. A granted write includes no change from the user's draft. Studio gives 409 `draft_open` while that draft has changes. The app tries again after the user writes or discards the draft. [ADR 0370](0370-changes-from-outside-and-merges.md) items 31 to 37 own merges at start.
50. Each granted write announces the public feed address with an update podping and needs no check box. The queue waits 30 seconds and joins announcements of the same address as in [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 15, 23 and 28 to 30.

### Client crate and migration

51. `studio-app-client` does pairing, request signing, wrapper handling and the app operations of item 41. The app gives the crate a signer and keeps its own private key. The client operations are `whoami`, `feeds`, `live_items`, `create_live_item`, `change_live_item`, `set_status`, `set_live_value`, `remove_live_value` and `delete_live_item`.

    HitIt holds the Studio app key and uses `studio-app-client` for each Studio call. `musicindex-live-publisher` does no Studio work.
52. The client keeps the grant vault key only in memory and clears it when the grant ends. It logs no pairing text, signed event or grant vault key. Each refusal that an app can act on has its own error type. An unknown code gives `Other`. The code `draft_open` gives `DraftWithChanges`.
53. The crate accepts the full pairing text or the code alone if the app knows the Studio origin. It reads the text only from a terminal prompt with no echo or from the clipboard. It clears the clipboard if it still holds the text. The crate refuses command arguments and environment variables for pairing text. A shell history or process list can disclose the text. It shows no part of the code after the read.
54. The client accepts an `https` Studio origin or an `http` loopback address of the desktop shell. It refuses each other Studio origin. The grant vault key and the `Date` header need TLS on the network.
55. On a 401, the crate reads the Studio time in the `Date` header. For a difference of 5 minutes or less, it signs and sends one request again with corrected time. It keeps the correction for subsequent requests and checks it again on a 401. When the clock difference is more than 30 seconds, the client gives a warning with the difference. The app can tell the user to correct the clock. When the difference is more than 5 minutes, the client gives `ClockWrong` and makes no correction.
56. The Studio API tests use `studio-app-client`. A protocol change changes the crate in the same commit. The crate uses AGPL-3.0, as does `musicindex-live-publisher`. The crate documentation gives examples of each step. It requires private app keys, one pairing for each app copy, grant vault keys in memory only and no secrets in logs.
57. The token migration clears old token hashes, token-derived public keys and wrappers of token keys. It ends each grant from before the migration. The token app row shows **Connect Again**. A token on `/app/v1/` gives 401 `app_key_required`.
58. The feed grant migration at collection schema 65 ends each active show grant and keeps its write history. Studio makes no new show grants. The app gets 404 `no_grant` for an ended grant. The user approves a feed grant.
59. For the treatment of apps and grants after account import, see [ADR 0385](0385-collections-and-account-transfer.md) item 38.

## Rejected Options

- Wait for the user vault to open before a granted write. This can stop a live show at its start.
- Presign each host operation. SFTP and changes to live values on nsite or Blossom need other methods.
- Hold host secrets in server memory for the grant period. A server breach can disclose the secrets of each active grant.
- Share a vault with the connected app or include media host secrets in a grant vault. Granted writes need only the host of the feed XML.
- Use per-file host credentials for each grant. Only R2 and AWS S3 offer those credentials.
- Use a long-term token or transfer a private key at pairing. The transfer can expose a credential.
- Use NIP-46 for app requests. Each unattended write would depend on a relay.
- Use a key exchange for each grant session. Studio would keep a key between requests.
- Give a grant to all active apps or give an app access to all feeds. The user approves each app and feed pair.
- Require one grant for each show or convert old show grants automatically. The former needs repeated approvals. The latter gives wider access without approval.
- Allow an unlimited number of pending live items. The limit applies across apps on one feed.
- Approve a feed grant only on the app page or in two places. The feed is the scope of approval.
- Merge a granted write into the user's changed draft. The app can write only its granted change.
- Announce only status changes. Live values and other permitted edits also change the feed that listeners read.
- Allow an app to change the channel value block. This would give the app control over payments outside its live items.
- Let the live publisher make the Studio calls. HitIt owns those calls and the Studio app key.

## Open Points

- Operator confirmation remains open for the end of old show grants, the limit of 20 pending items and the location of grant approval.
- The operator check with HitIt on the server remains open. Pair HitIt and give it a feed grant. Lock the user vault and close the browser session. Use HitIt to make, start, end and delete a live item.
- Check “Last used” after a real app request. Confirm that the app cannot set a live value at a different origin.
- For a grant field for other streams, see [ADR 0353](0353-a-live-item-has-an-alternate-enclosure-for-its-stream.md) item 11.

## How This Decision Is Checked

- `crates/api/src/tests/apps.rs` checks pairing, app identity, credential refusal and replay after restart or a clock change. It checks the live item lifecycle, merge patch, origin refusal, draft notice, grant history and grant vault approval, use and repair. Its log check reads route source.

  The API tests verify that an app outside the grant gets no wrapper. They verify that a granted write uses no secret from the open user vault. They examine the data files for the grant vault key. They verify that the removed app's key opens no grant vault after unlock. They verify that a user write keeps the key and that a host secret change replaces it. They also check the pending limit across apps.
- `crates/server/src/tests/apps.rs` checks recent unlock, account and sign-in key checks, host and credential checks, rate limits and server index rebuild. It checks a granted write after sign-out and the treatment of apps and grants on import.
- `crates/core/src/apps.rs` checks pairing code storage, normalization, expiry, reuse, removal, short keys and replay after a clock change.
- `crates/core/src/signed_request.rs` checks the event kind, signature, time, request address, method and body hash.
- `crates/core/src/live.rs` checks the origin, address length, protocol length, permitted protocol characters and control characters of live values.
- `crates/core/src/grant_vault.rs` checks the wrapper, key, secret scope, stored form and file mode. `crates/core/src/collection.rs` checks the migration and history of previous grants. `crates/core/src/grant.rs` checks the permitted changes against the diff.
- `crates/core/tests/pipeline.rs` checks grant coverage, changed drafts, retirement, locked media hosts and podping queue entries.
- `crates/app-client/src/pairing.rs` checks code normalization, the saved Studio origin and the loopback exception.
- `crates/app-client/tests/protocol.rs` checks signed requests, clock correction, error types, key removal and the retry after a stale key. It checks the HTTPS requirement and the HTTP loopback exception.
- `cargo test --doc -p studio-app-client` runs the key storage and pairing text examples. It compiles the four `no_run` examples in `crates/app-client/src/lib.rs` without executing them.
- `crates/api/ui-tests/apps.test.mjs` and `crates/api/ui-tests/live.test.mjs` check app and pairing states, approval choices, grant notices and history.
- Examine the pairing form and notice, the waiting, active and “Connect Again” rows, and the draft notice. Examine the **Live Shows** grant section with no grant, with a grant and with write history. Examine the approval sheet with its menu open, the disabled “My signer” control, the remove confirm and the app's grant list.
- Examine these screens at 1100 px and 390 px in the light and dark themes. Use touch at 390 px.
- Examine the log calls in the API and server source for request bodies, authorization headers, signed events, pairing texts and grant vault keys.
- Do the HitIt server check in Open Points.
- Check “Last used” and the grant history. Confirm that Studio refuses a live value at another origin.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0058 | 1: 30, 32, 33. 2: 30, 45. 3: 31. 4: 1, 2, 57. 5: 31. 6: 24, 25, 32, 42. 7: 33. 8: 31. 9: 23, 33. 10: 23, 33. 11: 41, 45, 48. 12: 40, 45, 49. 13: 46. 14: 22, 24. 15: 57. 16: 12. 17: 12, 13, 57. 18: 19. 19: 20. 20: 48. Consequences and invariants: 12, 30, 31, 33, 45, 48. |
| ADR 0110 | 1: 1. 2: 1, 51. 3: 2. 4: 2. 5: 3. 6: 4. 7: 4, 6, 7. 8: 8. 9: 5. 10: 9. 11: 9, 10. 12: 13. 13: 15. 14: 14. 15: 16. 16: 12, 57. 17: 17. 18: 18. 19: 21, 24, 25. 20: 31. 21: 23, 33. 22: 30. 23: 31, 41, 45, 48. 24: 11. 25: 21, 25. 26: 36. 27: 34, 40, 41. 28: 41, 49, 51, 52. 29: 52. 30: 56. 31: 56. 32: 56. 33: 53. 34: 53. 35: 54. 36: 55. 37: 57. 38: 57. 39: 19. 40: 20. 41: 59. 42: 28. 43: 29, 46, 49. Consequences: 1, 3, 4, 8, 9, 15, 16, 21, 36, 37, 49, 51 to 56. |
| ADR 0328 | 1: 21. 2: 22. 3: 23. 4: 23. 5: 34, 40. 6: 35, 36, 37. 7: 35, 41. 8: 36. 9: 37, 44. 10: 38, 40. 11: 30, 31. 12: 32. 13: 33. 14: 46. 15: 45. 16: 40, 41, 43, 44. 17: 41, 43. 18: 43, 51, 56. 19: 24, 42. 20: 25, 32, 42. 21: 26, 40, 42. 22: 27, 42. 23: 29. 24: 44, 47, 48. 25: 49. 26: 48. 27: 45, 47. 28: 50. 29: 49. 30: 25, 28, 58. 31: 58. 32: 39. 33: 20, 41. Revision: 44. Answers and consequences: 21, 23 to 25, 34, 37, 39, 49 to 51, 58 and Open Points. |
