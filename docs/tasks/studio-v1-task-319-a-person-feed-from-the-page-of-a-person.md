# Studio v1 Task 319: A Person Feed From The Page Of A Person

Decision: [ADR 0335](../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md). Read it first. It owns each rule of this task. Also read musicindex ADR 0144 (`../musicindex/docs/adr/0144-person-feeds-and-the-link-grammar-of-people-in-rss.md`) R-PEOPLE-1 to R-PEOPLE-10. Then read [ADR 0386](../adr/0386-the-inbox-and-link-requests.md) items 9, 11 to 19, 21 and 42 to 44 and [ADR 0332](../adr/0332-people.md) items 6, 19, 44, 70 and 93. Then read [ADR 0386](../adr/0386-the-inbox-and-link-requests.md) item 36, [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) items 18, 20, 30 and 32, and [ADR 0369](../adr/0369-review-and-write.md).

Status: built on 2026-12-25. This file stays while the choices below are open for the operator. The section "Evidence Of The Index" gives the answers of the public node for an indexed person feed.

The task has three parts. Part a has two commits, a1 and a2. Each other part is one commit. Each commit passes `tools/gate.sh`. Part b starts after part a. Part c starts after part a, and only when the Stophammer routes of item 1 of part c are deployed.

- Part a: the core makes a person feed. It writes the two halves of each credit link and the member links. It gives the rows of "New credits to add", the People markers and the link state of each credit row (ADR 0335 items 1 to 12 and 15).
- Part b: the API and the UI give the section "Person feed", the sheet, the section "New credits to add", the People markers, the hint and the person color (ADR 0335 items 1, 3 to 5, 8, 10 to 12 and 15 to 17).
- Part c: the index reads give the Inbox row of a person feed of another person and the key of a person feed as a contact item. They also give the warning of a person feed that Music Index already has (ADR 0335 items 13, 14, 18 and 20).

The mockups are in the private artifact "Inbox claim mockups", version 3 (views `p`, `q`, `s`, `r` and `t`). They show the layout. The ADR text wins where they differ.

## Evidence Of The Index

Read from the public node `https://api.musicindex.org/v1` on 2026-12-25 at 09:29 UTC:

- `GET /node/capabilities` lists `person_feeds`, the entity type `person`, the search filters `npub` and `website`, and `credit_links` for a feed read.
- `GET /search?type=person` with a query gives two person feeds: "Betty Jones" (`1e88908f-74c3-5150-ad24-5b4b737b3ec1`) and "test" (`c64c2846-cbe5-5ed0-b25a-bb0001a507a9`).
- `GET /search?type=person&website=http://phafe.com/` with no query gives "Betty Jones". Its feed has the website `https://phafe.com`. The filter thus ignores the scheme and the last "/".
- `GET /feeds/1e88908f-74c3-5150-ad24-5b4b737b3ec1?include=credit_links,remote_items,payment_routes` gives `raw_medium` "person". Each row of `credit_links` has the two halves, `link_state` "role_from_release", `half_b_scope` "feed" and `role_agreement` "no_role".
- `GET /feeds/e88a4a67-877c-5e03-b8fd-a70cebc821af?include=credit_links` gives the rows of the two person feeds for the release "Kulture Collection".

The data does not prove two cases. No indexed person feed has an npub. No indexed person feed has a listing with only half B. Part c proves these two cases with the documentation of the routes (`../stophammer/docs/API.md`) and with local test answers.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Credit element | extend | crates/core/src/feed/elements.rs | `Person` (`podcast:person`) has no `feedGuid` and no `feedUrl`. Add the two attributes (R-PEOPLE-3 item 1). The parser and the writer then keep them. |
| Remote item element | reuse | crates/core/src/feed/elements.rs | `RemoteItem` has `feedGuid`, `feedUrl`, `itemGuid`, `medium` and `rel`. Add `role` and `group` only if half B needs them and they are not there (R-PEOPLE-5). |
| Feed writer | extend | crates/core/src/feed.rs | Writes the channel medium, `atom:link`, people, `podcast:txt`, remote items and value blocks (line 283), and the item people (line 823). |
| Collection schema | extend | crates/core/src/collection.rs | `MIGRATIONS` and `SCHEMA_VERSION`. Add a migration for the person feed record of item 2 and the declined credits of item 11. The table `declined_links` has the key of a page and a release link. Do not put a person credit in it. |
| People core | extend | crates/core/src/people.rs | `Person`, `person`, `default_address`, `linked_credits`, `person_credits` (the credit index of ADR 0332 item 6), `page_markers` and `add_member`. |
| New feed | extend | crates/core/src/pipeline.rs | `new_feed_with` checks the path, makes the GUID and keeps a draft with no hosted file (ADR 0032 items 8 and 9). Use it for the person feed with medium `person`. |
| Person change set | extend | crates/core/src/change_set.rs | `make_person_change_set` and `PersonOperation` write one change of a person to many feeds through one Review. Add the operation for half A of item 6. `RecipientOperation::CreditFeed` is an example of an operation that changes no value block. |
| Link state words | reuse | crates/core/src/link_state.rs | `LinkStateWords` gives the label of each `musicindex_publisher::LinkState` (ADR 0333 item 1). |
| Inbox core | extend | crates/core/src/inbox.rs | Part c only. `LinkKind`, `WaitingLink`, `refresh`, `accept` and `contact_read`. |
| Index client | extend | crates/core/src/musicindex.rs | Part c only. It reads `/v1/feed-problems`, `/v1/feeds/{guid}`, `/v1/feeds/by-url` and `/v1/search`. No read of person feeds exists. |
| Profile keys | extend | crates/core/src/profiles.rs | Part c only. `channel_keys` gives the receiver key of another feed. Add `podcast:txt purpose="npub"` of a person feed (item 18). |
| People API | extend | crates/api/src/people.rs | `person_json` gives each person. Add the person feed section, the rows of "New credits to add" and the markers from the core. |
| API routes | extend | crates/api/src/routes.rs | The route of `new_feed_with` (near line 2287) and the person change set routes. |
| Person page | extend | crates/api/ui/peoplepages.js | `PersonPage` (line 949) and its section `credits` (line 1291). |
| Page sections | extend | crates/api/ui/pages.js | The section sequence (line 79) and `personTabs` (line 198). |
| Review | reuse | crates/api/ui/editor.js | `ReviewSheet` shows the diff of each changed feed and of the linked pages. |
| File host select | extend | crates/api/ui/app.js | `MakeFeedForm` has the select menu of the file hosts (line 1917). `AddFeedForm` has a second one (line 2038). Move the select menu to one shared component and use it in the sheet. Do not copy it. |
| People list | extend | crates/api/ui/people.js | `personRow` shows the markers of task 317 part c. Add the person feed markers of item 15. |
| Tokens | reuse | crates/api/ui/assets/tokens.json | It has `entity.dark.person` and `entity.light.person`, and it is the same as `../musicindex-assets`. |
| Type dot | reuse | crates/api/ui/styles.css | It has `--c-person` in the two themes and the dot class `person`. |
| Type dot test | reuse | crates/api/ui-tests/type-dot.test.mjs | It checks each token color and each dot class. |
| Core tests | extend | crates/core/tests/pipeline.rs | New feed tests near line 1187. Also `crates/core/tests/edits.rs` (credit writes) and `crates/core/tests/inbox.rs` (part c). |
| People tests | extend | crates/api/ui-tests/people.test.mjs | The view model tests of People and the person page. |

## Choices Of The Main Agent

Each line is open for the operator.

- The time of a confirmation has seconds. Two confirmations of the same second have no order after an undo (ADR 0335 item 22). A person cannot make two confirmations in one second.
- The credit index gets the link fields at the update only from a copy of the recorded version. A feed with no such copy gets them at its next read or write.
- The sheet and "New credits to add" show only a release that Studio can write and that has a GUID or an address (ADR 0335 items 6 and 11).
- A credit with no `feedGuid` and with a `feedUrl` of a different feed stays unchanged, as a credit with a different `feedGuid` (ADR 0335 item 6).
- A linked feed with a different medium from outside is no person feed (ADR 0335 item 1). The person then can make a new person feed, and the old link goes.
- **Discard** does not see a written release that the user then removed from the collection (ADR 0335 item 21). Its hosted credit then names a person feed that was never written.
- The sheet shows no member page without a GUID, because the listing of a page needs the GUID (ADR 0335 item 5).
- The feed list of the API keeps each person feed, and gives `in_catalog` and `person_id`. Only the lists of the Catalog leave out a linked person feed (ADR 0335 item 1).
- A feed with the medium `person` shows the type "Person feed" (ADR 0335 item 17).
- The page of a person feed shows no edit fields. It has the toolbar of its draft and **Open the Person**.
- **Versions** opens the page of the person feed with the sheet "Earlier versions" (ADR 0335 item 3).
- The link state of ADR 0335 item 12 shows in each opened entry of "Where this person is".
- **Make a Person Feed…** first asks what to do with changes that the user did not save.
- The sheet names each release that credits the person and of which Studio has no copy (ADR 0335 item 5).
- The official name has no check box (ADR 0335 item 5).
- The People export does not have the person feed or its confirmation (ADR 0332 item 34). An addition changes the format of the export file.
- A feed whose draft has bad XML shows "Not read" on the page of a person (ADR 0335 item 12). The page still opens.
- A track with no GUID shows no link state after a change of its title or position in the draft, until the write (ADR 0335 item 12). A match on the number alone can give the state of a different track.
- The page of a person feed that no person has shows only its facts (ADR 0335 item 1). Studio has no control yet that links it to a person.

Part c, the Inbox:

- An equal name is no proof of a relation. A claim is in "From feeds you know" only for a shared host, an equal Nostr key or a wallet address of a person in People (ADR 0335 item 13).
- The name in a claim is the title of the hosted person feed. A person feed with no title gives no claim.
- A listing of one track also covers the channel credits of the release. A listing of the release covers each credit.
- A hosted file with a medium that is not `person`, or with a different GUID, gives no row and no message.
- The Inbox also has an outgoing row for a credit that links to a person feed outside the collection. The sentence is "{release} credits {name} with a link to this person feed." Without this row, the contact key of ADR 0335 item 18 has no sheet.
- A person feed confirms an outgoing row only when its listings cover each credit that links to it. A listing of one track covers only the credits of that track.
- The Accept sheet shows no roles, because the credit already has its role.
- The Inbox shows a claim only for a release of which Studio has a copy. An outgoing row needs a copy that Studio wrote.
- A row shows no **Accept** when the feed that gets the link is not on a connected file host. The row says "{title} is not on a connected file host, so Studio cannot add the link." This applies to each type of link.
- An outgoing row that waits goes when its written feed leaves the collection.
- After **Accept** of a listing of one track, a channel credit can show a new row in "Waiting for the other side". The person feed does not list the release itself.
- **Accept** refuses when the name of the person feed or the credits of the claim changed after the last read of the Inbox.

Part c, the sheet:

- When Music Index does not answer, the sheet has no warning. It shows the hint "Music Index did not answer. Studio could not look for a person feed that exists." The user can continue. The search has a limit of 8 seconds.
- With a warning, the form shows only after **Make a New Feed Anyway**. The warning then stays, and **Link This Feed** is not a primary button.
- Each person feed that Music Index has gets its own warning and its own **Link This Feed**.
- **Link This Feed** needs no confirmation of ADR 0335 item 4, because it makes no feed. Before the change set, Studio reads the hosted file. It refuses a different GUID and a different medium.
- **Link This Feed** makes no link between the person and the feed in Studio, because that link needs a feed of the collection (ADR 0335 item 2). The section "Person feed" thus still shows "No person feed", and the sheet can show the warning again.

## Rules For Each Part

1. Read `AGENTS.md`, then the ADRs above, then the code of the base components.
2. Use each base component of the table. Do not make a changed copy of a component. Extend it.
3. The UI calculates no state, no marker, no match and no count (ADR 0332 item 70). The core gives them as values and text.
4. A write goes through Review ([ADR 0369](../adr/0369-review-and-write.md)). The core writes no feed before the user approves the diff.
5. No change to a `podcast:value` block of a release, and no read of a wallet from a person feed for a split (ADR 0335 item 7, R-PEOPLE-8).
6. The core does not make a person feed when the confirmation of item 4 is not set.

## Part a: Core

Commit a1 has items 1 and 2, the credit index, the undo data and the changed addresses (ADR 0335 items 1, 2 and 22 to 24). Commit a2 has items 3 to 11 and Discard (ADR 0335 items 3 to 12, 15 and 21).

1. The element `podcast:person` gets `feedGuid` and `feedUrl`. The parser keeps them, and the writer writes them. A feed with no such attribute stays byte-identical after a read and a write.
2. The collection keeps at most one person feed for each person (item 2): the feed ID of the person feed in the table `feeds`, the confirmation text and its time. The person feed is a feed with medium `person`. The Catalog lists no feed with medium `person` (item 1).
3. A core function makes the person feed from these inputs of the sheet (item 5): the confirmation, the file host, the selected profile values, the selected member pages, the selected releases and the payment address or none. It refuses with no confirmation. It uses `new_feed_with` with medium `person`. The feed has a `podcast:guid`, no regular items (R-PEOPLE-1 item 1), the official name, the picture, the selected default website as the channel `<link>`, each other selected website as `atom:link rel="alternate"`, each selected Nostr key as `<podcast:txt purpose="npub">` in the npub form and, when selected, a `podcast:value` block with the one address at 100 %.
4. Half B (item 6): one `podcast:remoteItem` for each selected release. With a channel credit of the person, the item has no `itemGuid`. With track credits only, one `podcast:remoteItem` with `itemGuid` for each track. Half B gets `role` and `group` only when each credit of the person in that scope has the same role.
5. Half A (item 6): a new `PersonOperation` of `make_person_change_set` gives each credit of the person in each selected release the `feedGuid` and the `feedUrl` of the person feed. The credits of the person come from the credit index (ADR 0332 item 6).
6. Member links (item 5): for each selected member page that the collection can write, the person feed gets `podcast:remoteItem medium="publisher"` with `rel="member"`. The page gets a channel `podcast:person` with the role of the member, the `feedGuid` and the `feedUrl` of the person feed (R-PEOPLE-6).
7. The core gives the write list of item 8 as text lines, and the count N of **Review in N Feeds**: the new person feed plus each feed that changes.
8. "New credits to add" (items 10 and 11): the core gives a row for each release of the collection with a credit of the person that the person feed does not list. A row has the sentence "{release} credits {name} as {role}". **Add to the Person Feed** writes half A and half B for that release through Review. **Not This Person** keeps a decline in the new table of rule 2, and the row does not come back.
9. Each credit row of the person page gets the label of its link state from `LinkStateWords`, and the source of the other half, for example "Confirmed · person feed" or "Name" (item 12).
10. People markers (item 15): extend `page_markers` with `person_feed` for a person with a person feed, and `no_person_feed` for a person with no person feed, no linked artist page and no linked label page.
11. ADR 0335 open question 1 (R-PEOPLE-7 item 1): read the writer and report in the hand-back if it repeats each channel person on each item where that person takes part. Change nothing for this question.

## Part b: API And UI

1. The tab **Credits** of the person page starts with the section "Person feed" in the two states of item 3. The texts are the texts of item 3.
2. **Make a Person Feed…** opens the sheet of items 4 and 5. The confirmation box is clear when the sheet opens. The primary button stays off until the user sets the box. The groups are in the sequence of item 5, and each value is a check box that is set when the sheet opens. "File host" uses the shared select menu of the base component table.
3. The sheet shows the write list of item 8 and the primary button **Review in N Feeds** from the core values. The button opens Review with the full file of the new feed and the diff of each changed feed.
4. The section "New credits to add · N" follows "Person feed" when the core gives rows (item 10). It has the hint of item 10, **Not This Person** and **Add to the Person Feed** (primary).
5. Each credit row in the section "Credits" shows the label and the source of rule 9 of part a.
6. The People list shows the markers of item 15, with the person dot. The hint below the People list is the text of item 16.
7. The person feed uses the dot class `person` (item 17). The token and the class are in the code.

## Part c: Index Reads

1. Use only these two Stophammer routes (orchestrator message of 2026-12-12, Stophammer `ebb94ea`, Phase 2). Before the code starts, make sure that each route is in the code of Stophammer. If a route is not there, stop and report.
    - The person feeds that list a release: `GET /v1/feeds/{release_guid}?include=credit_links`. The field `credit_links` has one row for each entity feed with a half for the release: credit half A, listing half B, or both. A row gives the target and the resolved feed GUID, `target_medium`, `role_agreement`, `half_b_scope` and `link_state`. A row with only half B has `link_state` "claim".
    - A person feed for a Nostr key or a website: `GET /v1/search?type=person&npub=VALUE` and `GET /v1/search?type=person&website=URL`, with or without `q`. Each person row gives its npubs and its websites. The `npub` value must be an exact bech32 match: Studio changes a hex key to the npub form before the request. The `website` value ignores `http` against `https` and one trailing "/".
2. The Inbox gets a row for a person feed outside the collection that lists a release of the collection. The release has a credit with that name and no `feedGuid` (item 13). The row uses the relation, the groups and the facts of ADR 0386 items 9, 11 to 19 and 21. The sentence is "The person feed of {name} lists {release}", and the summary line is "Person feed → your release · credit".
3. **Accept** writes half A with the `feedGuid` and the `feedUrl` of that person feed through Review. **Decline** follows ADR 0386 item 10 (item 14).
4. A Nostr key of a person feed is a contact item for the request sheet of ADR 0386 items 25, 26 and 28 to 30 (item 18). The key is in `podcast:txt purpose="npub"` or in `podcast:person`.
5. When the sheet opens, the core asks the index for a person feed with a Nostr key or a website of the person. When the index has one, the sheet starts with the warning and **Link This Feed** of item 20. **Link This Feed** writes half A with that feed and makes no new feed. **Make a New Feed Anyway** keeps the sheet of items 4 to 9.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Use no gender words in UI text.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository. Read `../musicindex-assets` and `../musicindex-lib` only.
- Do not change an ADR. If a rule cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.
- Put large temporary files in the ignored `target/` or `.studio-dev/` folders, not in `/tmp`. Delete your temporary files at the end.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.
- Part a makes no network read. Part c adds only the two index reads of its item 1.

## Acceptance Criteria

Mechanical, part a, in `crates/core/tests/` and in the test modules of the changed core files:

- A core test refuses to make a person feed when the confirmation is not set. For a made feed, it keeps the confirmation and its time (item 4).
- A core test of the writer gives a person feed with `podcast:medium` `person`, a `podcast:guid` and no regular items. The feed has one `podcast:remoteItem` for each selected release (item 6).
- A core test gives a `remoteItem` with no `itemGuid` for a channel credit. For a person with track credits only, it gives one `remoteItem` with `itemGuid` for each track (item 6).
- A core test gives the `feedGuid` and the `feedUrl` of the person feed on each credit of the person in each selected release. The test finds no change in a `podcast:value` block of a release (items 6 and 7).
- A core test gives `rel="member"` in the person feed and a channel `podcast:person` with `feedGuid` in the artist page for each selected member page (item 5).
- A core test gives the rows of "New credits to add" for a release that the person feed does not list (item 10). It gives no row after **Not This Person** (item 11).
- A core test gives the People marker `no_person_feed` for a person with no page and no person feed. It gives no such marker for a person with a linked artist page (item 15).
- A core test reads and writes a feed with `feedGuid` and `feedUrl` on `podcast:person` with no change, and a feed with no such attribute with no change.
- A core test gives no person feed in the Catalog list (item 1).

Mechanical, part b, in `crates/api/ui-tests/`:

- A Node test of the sheet view model keeps the primary button off until the confirmation is set (item 4).
- A Node test gives the two states of the section "Person feed" from the API values (item 3).
- `type-dot.test.mjs` passes with the person token (item 17).

Mechanical, part c, in `crates/core/tests/inbox.rs`:

- A core test of the Inbox gives a claim row for a person feed that lists a release. The release has a credit with that name and no `feedGuid` (item 13).
- A core test gives the warning of item 20 when the index knows a person feed with a key of the person. **Link This Feed** writes half A with no new feed.

Visual, main session, with screenshots:

- The tab **Credits** in the two states of item 3, the sheet, and the section "New credits to add". Each at 390 px, 761 px and the desktop width, in the dark and the light theme.
- The People list with the markers of item 15, in the two themes and at 390 px.
- An Inbox row of item 13 in the two themes and at 390 px (part c).
