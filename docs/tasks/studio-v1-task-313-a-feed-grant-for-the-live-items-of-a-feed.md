# Studio v1 Task 313: A Feed Grant For The Live Items Of A Feed

Decision: [ADR 0328](../adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md). Read it first. It owns each rule of this task. Also read [ADR 0327](../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 36 to 57, [ADR 0110](../adr/0110-a-connected-app-signs-each-request-with-its-own-key.md) and [ADR 0058](../adr/0058-grant-vaults-and-connected-apps-on-the-server.md).

Status: part a is done (`gpt-6.1-sol -e medium`; `gpt-6-astra -e high` reviewed it, and Sol made the corrections). Part b is done (`gpt-6.1-sol -e medium`). The main session corrected three layout defects and one text that disagreed with item 29. The main session examined the visual criteria in the screenshots in `.studio-dev/task-313/b/shots` and `.studio-dev/task-313/b2/shots`. The human check waits for the operator. The code search is in `.studio-dev/task-313/search-answer.md` and in the run file that it names.

The task has two parts. Each part is one commit that passes `tools/gate.sh`.

- Part a: the core, the server routes and the client crate `studio-app-client`. HitIt builds on the commit of part a. After that commit, the public API of the client crate does not change.
- Part b: the UI and the user guide.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Grant records and refusals | extend | crates/core/src/grant.rs | `ShowGrant` becomes a feed grant: one feed and one app, no item GUID, no end time. Keep the write and refusal records, with the live item GUID on each record. |
| Collection schema and migrations | extend | crates/core/src/collection.rs | One new migration (schema 65): the feed grant table, and the end of each active show grant (item 31). |
| Grant vault file | reuse | crates/core/src/grant_vault.rs | The format does not change (item 11). `make` must report a secret that the user vault does not hold. |
| Grant vault sync | extend | crates/api/src/workspace.rs | `sync_one_grant` keeps the key, and makes the vault again only for the conditions of item 13. |
| Live item model and checks | extend | crates/core/src/live.rs | Make, change, delete and the checks of item 10. The pending count of item 32 uses `LiveStatus`. |
| Value block | reuse | crates/core/src/feed/value.rs | The item value block of item 9 uses `ValueBlock` and the release checks in crates/core/src/feed_check.rs. |
| Granted write path | extend | crates/core/src/pipeline.rs | `write_granted` and `write_granted_edit` take the new operations. The granted diff plans no file operation (item 15). |
| Grant coverage check | extend | crates/core/src/grant.rs | The check of item 24 permits the fields of item 6 on the live items of item 5. |
| App routes | extend | crates/api/src/routes.rs | The `/app/v1/feeds` routes of item 16 replace `/app/v1/shows`. The router is in crates/api/src/lib.rs. |
| API error codes | extend | crates/api/src/error.rs | The new codes of items 10, 14, 16 and 32. |
| Server request limits | reuse | crates/server/src/apps.rs | Item 33: the limits apply to the new routes with no change. |
| Client crate | extend | crates/app-client/src/client.rs | The operations of item 16, the retry of item 14 and the wire types in crates/app-client/src/wire.rs. |
| Live Shows tab | extend | crates/api/ui/editor.js | The section "Connected apps" (items 19 to 23). |
| Grant state text | extend | crates/api/ui/live.js | The text of a feed grant. The 24-hour end goes away. |
| Connected apps page | extend | crates/api/ui/app.js | The list of feed grants and the line of the pairing sheet (item 22). |
| App texts and Review grant control | extend | crates/api/ui/apps.js | The Review grant control goes away (item 30). The notice text names the feed grant. |
| Confirm sheet | reuse | crates/api/ui/app.js | `askConfirm` for **Remove** (item 21). |
| Select menu | reuse | crates/api/ui/app.js | `ChoiceSelect` for the app menu of the sheet (item 20). |

The search also examined `~/build/musicindex-lib`. It has no grant or connected app code. Studio uses `musicindex-value` from it through `feed_check.rs`.

## Part a: Core, Server And Client

1. **Feed grant record (items 1 to 4).** A feed grant has an ID, the feed, the app and the live value origin of the app. It also has a start time, and an end time with a cause. A feed has at most one active feed grant for each app. A feed grant ends only for the causes of item 3. Remove the 24-hour end and each end that a user write of a live item causes (`pipeline.rs` near line 6755). Remove the code of the show grant that no route reaches after this change.
2. **Migration (item 31).** One migration ends each active show grant. The write and refusal records of a show grant stay readable for the list of item 23.
3. **Approval and removal (items 12, 19 to 22).** Add the user routes under `/api/`. They list the feed grants of a feed and of an app, approve a feed grant for a feed and an app, and remove a feed grant. An approval on a host with a secret needs an open user vault. Else it gives 423 `vault_locked`, and Studio makes no grant. An approval of a feed that item 2 does not permit gives 422 with a clear code. A second approval for the same feed and app gives 409.
4. **Grant vault (items 11 to 15).**
    - The grant vault holds the secrets of the host of the feed XML only.
    - A user write does not make a new key. Studio makes the grant vault again only when the secret of the XML host changes or the feed XML moves to a different host. Each caller of `sync_grant_vaults` keeps the key in all other cases.
    - A grant vault can lack a secret that the XML host needs. Then Studio makes it again at the next unlock of the user vault.
    - A key that does not open the grant vault gives 409 `grant_key_stale`. A grant vault without a needed secret gives 423 `grant_vault_incomplete`. An `/app/v1/` route never gives `vault_locked`.
    - The diff of a granted write plans no file operation and looks up only the XML host. Make sure that `diff_planned` and `host_operations` do not look up the host of a library file for a granted write.
5. **Routes (items 5 to 10, 16 to 18).** Build each route of the table of item 16, with the signed event check that exists. Remove the routes `/app/v1/shows`. Codes:
    - 404 `no_grant` for an unknown, removed or ended grant, or a grant of another app.
    - 404 `no_item` for a `guid` that is not a live item of the feed.
    - 409 `item_live` for a delete of a `live` item.
    - 409 `too_many_pending` for a create when the feed has 20 `pending` live items (item 32).
    - 409 `bad_status` for a status change that item 5 does not permit, and for a change of an `ended` item.
    - 409 `draft_open` while the feed has a draft with changes (item 29).
    - 422 `live_item_invalid` with the name of the field (item 10). A value block that fails the release checks gives the same code with the field `value`.
    - The live value origin check of item 8 stays (`live_value_invalid`).
6. **Granted write (items 24 to 28).** Each write reads the hosted file and applies only the change. It checks that the diff changes only the permitted fields of the live items, and writes through the pipeline. Each write announces. Each write and each refusal goes into the record of the grant, with the live item GUID. The end time of an `ended` item follows ADR 0304 item 13.
7. **Client crate (items 14, 16, 18).** Replace the show operations with these public operations of `Client`. Keep the names. HitIt uses them.
    - `feeds() -> Result<Vec<FeedGrant>>`
    - `live_items(grant_id) -> Result<Vec<LiveItem>>`
    - `create_live_item(grant_id, &LiveItemFields) -> Result<Created>`. `Created` has `guid` and the `WriteResult`.
    - `change_live_item(grant_id, guid, &LiveItemFields) -> Result<WriteResult>`. A field that is `None` does not change.
    - `set_status(grant_id, guid, ShowStatus) -> Result<WriteResult>`
    - `set_live_value(grant_id, guid, &LiveValue) -> Result<WriteResult>`
    - `remove_live_value(grant_id, guid, Option<protocol>) -> Result<WriteResult>`
    - `delete_live_item(grant_id, guid) -> Result<WriteResult>`

    `LiveItemFields` has the fields of item 6: title, description, image, start, end, the enclosure (url, type, length) and the content link (url, text). It also has the item value block: type, method, suggested, and recipients. A recipient has name, type, address, split, fee, custom key and custom value. The live values have their own operations. Give `Error` one variant for each code of change 5 and item 14.

    After 409 `grant_key_stale`, the client removes the cached key, gets the wrapper again and sends the request again one time. A 423 from a route gives `GrantVaultIncomplete`, not `VaultLocked`, with a hint that tells the user to open the vault in Studio one time.
8. **Docs of part a.** Change `docs/runbooks/studio-server.md` near the grant vault text, and the route list of the server runbook if it names `/app/v1/shows`.

## Part b: UI And Guide

1. **Section "Connected apps" (items 19 to 23).** The tab **Live Shows** of a feed has the section "Connected apps". It has one row for each active feed grant. A row has the app name, its live value origin and the destructive button **Remove** (ADR 0193). **Remove** opens `askConfirm` with the title `Remove the grant of “{app}”?`. The section has the button **Let an App Manage Live Shows…**. With no active app, the section tells the user to add an app on the page of connected apps.
2. **Sheet (item 20).** The button opens a sheet. The sheet has a `ChoiceSelect` of the active apps with no grant on this feed. It also shows the live value origin of the selected app and the list of item 5 in words. The primary button is **Allow**. A locked user vault opens the unlock sheet first, as for other writes that need the vault.
3. **Granted writes (item 23).** The list of granted writes moves into the section. Each row has the app, the live item title, the change, the cause of a refusal and the time.
4. **Connected apps page (item 22).** Each app lists its feed grants with the feed title and **Remove**. The pairing sheet ends with a line that tells the user to open the tab **Live Shows** of a feed.
5. **Review (item 30).** The grant control of Review goes away. The notice of ADR 0110 item 42 names the feed grant.
6. **Guide.** Change `docs/user-guide/connected-apps.md`, `live-shows.md`, `podcasts.md`, `feed-check.md`, `announcements.md` and the title in `docs/user-guide/README.md`. Describe the feed grant, its approval and its removal, and what an app can do.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository.
- Do not change an ADR. If a rule of ADR 0328 cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.

## Acceptance Criteria

Mechanical, part a. The tests go in `crates/api/src/tests/apps.rs`, `crates/core/tests/pipeline.rs`, `crates/core/src/grant.rs` and `crates/app-client/tests/protocol.rs`. The API tests use the client crate.

- An app makes a live item, sets its live value, starts it, ends it and deletes it under one feed grant. The hosted file has each step. A second live item of the same feed needs no new grant (items 5 to 7).
- A delete of a `live` item gives 409 `item_live` (item 5).
- A change of the title of the channel or of the channel value block under a feed grant is refused (items 6 and 24).
- An app sets the item value block of a live item, and the hosted file has it. A live item with no item value block has no item `podcast:value` (item 9).
- A live item with no stream gives 422 `live_item_invalid` with the field name (item 10).
- A write of the feed by the user does not change the grant vault key, and the next granted write with the same key passes (item 13).
- A change of the host secret makes the grant vault again. The next granted write with the old key gives 409 `grant_key_stale`, and the client crate gets the wrapper again and passes (items 13 and 14).
- A granted write on a feed whose media files are on a different host with a secret passes (item 15).
- The approval of a feed grant on a host with a secret, while the user vault is locked, gives 423 `vault_locked` and makes no grant (item 12).
- A granted write while the user vault is locked passes (item 14).
- A granted write while the feed has a draft with changes gives 409 `draft_open` (item 29).
- Each granted write puts one announcement in the queue (item 28).
- The removal of a feed grant gives 404 `no_grant` to the app (item 21).
- The 21st pending live item gives 409 `too_many_pending` (item 32).
- The migration ends an active show grant (item 31).
- A route of `/app/v1/shows` gives 404.

Mechanical, part b, in `crates/api/ui-tests/`:

- The view model of the section "Connected apps" gives one row for each active feed grant, with the app name, the origin and **Remove**.
- The app menu of the sheet lists only the active apps with no grant on the feed.
- The view model of the Review sheet has no grant control.
- The pairing sheet text has the line of item 22.

Visual, by the main session with screenshots at 1100 px and 390 px:

- The section "Connected apps" of the tab **Live Shows**, with no grant, with one grant and with a list of granted writes.
- The sheet of item 20, with the app menu open.
- The confirm of item 21.
- The list of feed grants on the page of connected apps, and the end of the pairing sheet.

Human, by the operator: HitIt pairs with Studio on the server, the user allows HitIt on a feed, and HitIt makes a show, starts it, ends it and deletes it, with the user vault locked.
