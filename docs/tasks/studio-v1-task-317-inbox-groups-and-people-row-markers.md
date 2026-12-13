# Studio v1 Task 317: Inbox Groups And People Row Markers

Decision: [ADR 0334](../adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md). Read it first. It owns each rule of this task. Also read [ADR 0330](../adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md), [ADR 0333](../adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md) item 7 and [ADR 0332](../adr/0332-people.md) items 19, 37, 44 and 70. [ADR 0335](../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) changes ADR 0334 items 11, 13 and 14, but this task builds no person feed marker (ADR 0334 item 13).

Status: parts a and c are built. Part b is next.

The task has three parts. Each part is one commit that passes `tools/gate.sh`. Parts a and c use different files and can run at the same time. Part b starts after part a.

- Part a: the core gives each Inbox row its relation, its facts, its proof line and the two fold texts (ADR 0334 items 1 to 3, 7 and 8).
- Part b: the Inbox UI shows the three groups and the new row parts (ADR 0334 items 4 to 7, 9 and 10).
- Part c: the People list shows the page markers and **Link It** (ADR 0334 items 11, 12, 14 and 15).

The mockups are in `.studio-dev/mockup-inbox-claims/site/index.html` (views `b` and `p`) and its shots in `.studio-dev/mockup-inbox-claims/shots/`. They show the layout. The ADR text wins where they differ.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Inbox row and refresh | extend | crates/core/src/inbox.rs | `WaitingLink`, `refresh` and `verify_candidate`. `verify_side` already reads and parses the hosted file of the other feed. Add the relation, the facts, the proof line and the fold texts from that parsed `Feed`. |
| Collection feeds | reuse | crates/core/src/inbox.rs | `collection_feeds` and `link_feed` give each feed of the collection with its `public_url`. |
| People of the collection | reuse | crates/core/src/people.rs | `people::people` gives each person with the credit names, the keys, the wallets and `members`. `normal_name` gives the normal form of a name. |
| Feed model | reuse | crates/core/src/feed.rs | `Feed.persons` (credits) and `Feed.values` (value blocks) of the parsed feed. |
| Inbox view model | extend | crates/api/ui/inbox.js | `inboxView` gives `rows` and **Accept All**. Group the rows and move **Accept All**. |
| Inbox page | extend | crates/api/ui/inboxpage.js | `InboxPage` renders "To confirm". |
| Fold | reuse | crates/api/ui/pickers.js | `PickFold`, with `startOpen` for the group of ADR 0334 item 9. |
| People list API | extend | crates/api/src/people.rs | `person_json` gives each person row. Add the markers from the core. |
| People row | extend | crates/api/ui/people.js | `personRow` renders "Linked to {feed}". Replace it with the markers. |
| Person link to a page | reuse | crates/core/src/people.rs | `add_member` and the link call of `people.js` near line 290 (the add of ADR 0332 item 44). |
| Type dot | reuse | crates/api/ui/styles.css | The dot classes of ADR 0321 item 11. |
| Inbox core tests | extend | crates/core/tests/inbox.rs | The test server fixtures of task 316. |

## Rules For Each Part

1. Read `AGENTS.md`, then the ADRs above, then the code of the base components.
2. Use each base component of the table. Do not make a changed copy of a component. Extend it.
3. The UI calculates no relation, no fact, no marker and no name match (ADR 0332 item 70). The core gives them as values and text.
4. The core makes no new network read (ADR 0334 item 2). It uses the hosted file that `verify_side` already reads.

## Part a: Core Relation, Facts, Proof And Fold Texts

1. `WaitingLink` gets these serialized fields:
    - `relation`: `"own"`, `"known"` or `"stranger"` (ADR 0334 item 1). A typed enum in Rust.
    - `facts`: a list of text lines (item 3). Empty for `own`.
    - `proof`: the text of the proof line (item 7), without the time. For the kind `ReleaseNamesPage`, "Its hosted file names your page." For `PageListsRelease`, "Its hosted file lists your release." The UI adds "Studio read it at {time}" from `checked_at`.
    - `accept_text` and `decline_text`: the two texts of the fold (item 8), from the role and the kind of the link.
2. Relation `own`: the other feed is a feed of the collection (`LinkFeed.id` is set).
3. Relation `known`: not `own`, and one of these is true for the parsed other feed:
    - The host of its feed URL is the host of the `public_url` of a feed of the collection.
    - A `podcast:person` of its channel or of an item has a normal name or a Nostr key of a person of the collection.
    - A recipient address of a value block is a wallet address of a person of the collection.
4. Relation `stranger`: each other row. A row with a read error or with no parsed feed is `stranger`.
5. The fact lines (item 3), in this sequence:
    - Host: "Feed on {host}, the host of N of your feeds", or "Feed on {host}. You have no feed on that host."
    - People: "Credits {name} from your People list" for each matched person, or "No website, no Nostr key, no person in common with you" when no person matches.
    - Payees: "Its value block pays {names}" with the People names of the matched addresses, or "Its value block pays N addresses that are not yours" when no address matches. No line when the feed has no value block.
6. The fold texts (item 8). Use the example of item 8 as the form for the artist claim on a release. Give one text pair for each kind and each role of ADR 0321 item 7 (artist, label, publisher, curator). Each Accept text ends with "No payment changes." Each Decline text starts with "Studio writes nothing."
7. The snapshot keeps the new fields, as it keeps the other fields of `WaitingLink`. `view` copies them to the rows of "To confirm" and "Not shown".

## Part b: Inbox UI

1. `inboxView` gives `groups` in the sequence of ADR 0334 item 4: `stranger`, `known`, `own`. Each group has its heading with the count, its lead text, its rows and `foldOpen` (true only for `stranger`, item 9). An empty group is not in the list (item 5).
2. `inboxView` gives **Accept All N…** only on the `own` group with two rows or more (item 6). It opens the sheet "Accept N Links" with the rows of that group only.
3. `InboxPage` renders each group as a section with its heading and its lead text. The lead text of the stranger group has the bold sentence of item 4.
4. Each row has the parts of item 7 in this sequence: the sentence and the summary line, **Decline** and **Accept**, the proof line with **Open Their Feed** and its icon, the facts as a list, the blocked line, and the fold "What Accept and Decline do". The icon of the proof line is a check in the success color for `own` and `known`. It is a warning in the warning color for `stranger`.
5. The fold shows the two texts side by side, under the headings "Accept" and "Decline". Below 760 px they are in one column.
6. Below 520 px, **Decline** and **Accept** go to their own line below the summary line, at the right (item 10).
7. **Open Their Feed** opens the feed URL in the browser, as each other external link of the UI does.

## Part c: People Row Markers

1. The core gives each person of the People list a list of markers (ADR 0334 item 11). `person_json` adds them. Each marker has a typed kind, its text and, for a page, the feed ID and the role for the dot:
    - `page`: "Artist page: {title}" or "Label page: {title}" for each linked publisher feed (`members`). The role comes from the role of the feed in the Catalog (ADR 0321 item 11).
    - `link_it`: "{title} has an artist page. Link It" (or "a label page") for a publisher feed of the collection with no link to the person, whose normal title is the normal nickname or the normal name of the person.
    - `no_page`: "No page", when the person has no `page` marker and no `link_it` marker.
2. This part gives no marker "Person feed" and no marker "No person feed" (ADR 0334 item 13).
3. `personRow` renders the markers on one line below the role line. The line "Linked to {feed}, {feed}" goes. A `page` marker has the dot of its role. `no_page` is an outline marker. `link_it` is a button.
4. **Link It** opens the person page on the tab **Profile**, with the page added to "Linked artist and label pages" as a pending change. The change is the same change that `FindForm` gives to `onLink` in `peoplepages.js` (`members` plus `linkName`). The user saves on the person page. **Save** then gives the credit offers of `offerCredits`, as for each other link. Do not make a second save path, and do not call `/people/{id}/save` from the list.
    - Main session reading, 2026-12-13, of ADR 0334 item 12 ("It makes the same pending changes"): the People list has no **Save**, and the add of ADR 0332 item 44 is a pending change of the person page (`peoplepages.js` lines 819, 1099 and 1347). Thus **Link It** opens that page with the pending change.
    - Give the feed ID to the person page in the view state, as the other `go({ name: ... })` calls give their values. The page applies the change once, when it opens.
5. Below the list, the hint of item 14 shows its first sentence only: "An artist or label page is a feed of releases."

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository.
- Do not change an ADR. If a rule cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.
- Put large temporary files in the ignored `target/` or `.studio-dev/` folders, not in `/tmp`. Delete your temporary files at the end.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.
- Part a changes no file of part c, and part c changes no file of part a. Part a adds no API test to `crates/api/src/tests.rs`.

## Acceptance Criteria

Mechanical, part a, in `crates/core/tests/inbox.rs`:

- A core test gives the relation `own` for a row whose other feed is in the collection, and no facts (items 1 and 3).
- A core test gives `known` for each of the three causes of item 1: the same host, a person of the collection in the credits, and an address of a person in the value block.
- A core test gives `stranger` and the fact lines of item 3 for a feed on another host with no person and no address in common.
- A core test gives the fact lines of a known row.
- A core test gives the proof text and the two fold texts for an artist claim on a release (item 8).

Mechanical, part b, in `crates/api/ui-tests/inbox.test.mjs`:

- The view model gives the three groups in the sequence of item 4, and hides an empty group (item 5).
- The view model gives **Accept All** only on the `own` group with two rows or more (item 6).
- The view model gives `foldOpen` only for the `stranger` group (item 9).

Mechanical, part c, in `crates/core/src/people.rs` and `crates/api/ui-tests/people.test.mjs`:

- A core test gives the marker `link_it` for a person with no link to a publisher feed of the same normal name. After `add_member`, it gives a `page` marker and no `link_it` (item 11).
- A core test gives `no_page` only for a person with no linked page and no `link_it`.
- A Node test of `personRow` gives no person feed marker (item 13) and no line "Linked to".
- A Node test gives the pending `members` change of a person page that opens from **Link It**, and no save call.

Visual, main session, with screenshots:

- The Inbox with rows in the three groups, at 390 px, 761 px and 1280 px, in the dark and the light theme. **Decline** and **Accept** are not cut at 390 px.
- The People list with each marker of item 11 that applies, in the two themes and at 390 px.
