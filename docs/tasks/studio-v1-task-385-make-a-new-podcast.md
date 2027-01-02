# Studio v1 Task 385: Make A New Podcast

Decision: [ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md) items 17 to 21.

The user can make a podcast in Studio and set the fields that a podcast directory needs.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Add menu and form | extend | crates/api/ui/addfeeds.js | `addMenuEntries`, `makeTypes`, `makeFields`, `makeTitle` and `findLabel` have one entry for each type. |
| Make route | extend | crates/api/src/routes.rs | `new_album_feed` accepts `music`, `publisher` and `musicL`. |
| New feed | reuse | crates/core/src/pipeline.rs | `new_feed_with` takes the medium. |
| Feed model | extend | crates/core/src/feed.rs | `Feed` has the author, language and explicit value. It gets the categories and the show type. |
| Channel fields | extend | crates/api/ui/editor.js | `ChannelFields` has the author and explicit fields. It gets the two new fields. |
| Entry list | reuse | crates/api/ui/editor.js | `EntryRow` and `EntryActions` show one entry as one row. |

## Work

1. Core: model `itunes:category` with its nested subcategory as a list, and `itunes:type`. Keep unknown attributes, other children and the source sequence. Add them to the channel sequence, Review, merge, undo and changed fields.
2. Core and API: hold the category list of Apple in the core. Give it to the UI as the other fixed lists. Use the source `https://podcasters.apple.com/support/1691-apple-podcasts-categories`. Do not guess a name that you cannot verify.
3. API: the make route accepts `podcast`. A podcast takes no role, no artist page and no page below it. A copy of a feed is not available for a podcast.
4. UI: add "Podcast" to the Add menu and to the type menu. The form has "Podcast name", "Author", "File host" and "Feed file", with no find row. The new podcast opens its page.
5. UI: the first tab has the sequence title, author, artwork, description, website, categories, show type and explicit value.
6. UI: each text of an empty list names the next step. An empty podcast shows "No episodes yet" and **Add an Episode**.
7. Examine each guard that needs a page link before the first write. It must not stop a podcast.
8. Update `docs/user-guide/podcasts.md`, ADR 0381 items 31 and 55, ADR 0373 item 21 and `tools/pages.json` or `tools/sheets.json` if a new sheet exists.

Constraint: No feed rule in the UI (ADR 0367).

## Acceptance Criteria

Mechanical:

- The make route with `podcast` gives a draft with `podcast:medium` `podcast`, a title, an author, a language and a GUID.
- A new podcast with one episode passes the write to a test host, with no page link.
- A feed with two categories and one subcategory survives a read and a write with no edit. A changed subcategory changes only its element.
- A category that is not in the list stays in the model.
- `itunes:type` with no element reads as no value, and a save with no edit writes no element.

Visual:

- The Add menu, the form and the first tab fit at 1280 px and at 390 px, in both themes.

## Operator Gate

- Make a podcast on a real host, and examine it with the validator of a podcast directory. Open.

## Status

Built on 2027-01-02. Only the operator gate is open. [Operator human checks](../runbooks/operator-human-checks.md), item 25 of the desktop list, gives its steps.

- Operator choice: Welcome opens the Podcast form when the collection is empty.
- Operator choice: the file host picker uses the visible host details as its accessible name.
- Operator choice: a category keeps its subcategory only while its own value stays. Undo of the category also restores the subcategory.
- Operator choice: a feed value with the same text as a shown name of the list gets the addition "(from the feed)".
- Finding 268 of [the UI findings](../reviews/2026-11-23-ui-findings.md) gives the limits of Undo and merge.
