> Archived: superseded by [ADR 0379](../../adr/0379-the-page-of-a-person.md) on 2026-12-23. ADR 0379 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0146: Link Words, The Mark Of A Value That Is Already There, Edits Of A Person And Credits Of A Feed

- Status: Superseded by ADR 0379
- Date: 2026-11-06
- Owner: operator
- Accepted: 2026-11-06 by the operator, from screenshots of the local build. The operator gave the words "link to Artist or Label page", and asked that a row that is already there keeps its content with a mark.
- Technical choices: item 5 is a choice of the planning model.
- Changed by: [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 20, on 2026-11-24. Item 1: the section "Linked artist and label pages" is for a playlist, a show feed and a person only.
- Changed by: [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) item 40, on 2026-12-23. It restates the change of the archived [ADR 0276](0276-a-person-has-one-list-of-nostr-keys.md) item 5, on 2026-11-29. Item 6: a change of a credit name removes no key.
- Changes: the words of [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md), "Part of" and "Add an artist or label".
- Changes: [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md) item 10, the look of a row that the list has already.
- Source: [findings of local use, findings 33 to 37](../../reviews/2026-11-06-local-use-findings.md)

## Context

The section "Artists and labels" did not tell what it does. A row that a list had already lost its line, and only a text told its state. A Nostr result that came from the feeds of the user could also have no picture, when a person holds that key and has one.

## Decision

### The Words

1. A control that adds this link has the label "Link to an artist or label page". The section has the heading "Linked artist and label pages". This applies to an album, a playlist and a person.
2. A line of a person that names its links starts with "Linked to".

### A Value That Is Already There

3. A row that is already there shows the same content as each other row. It is gray, and it has a tag in the accent tint with a check mark and its state, for example "Already in this list". It cannot be selected.
4. This applies to the rows of each sheet of ADR 0145, to the fill of "Find a Page for {name}" of a person, and to the check of a suggestion.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
5. A result of "Find a Nostr profile" that is in the feeds of the user is also gray, with the tag "In your feeds". It can be selected, because a selection is the only way to use a key that no person holds. When a person holds the key, the row takes a missing name or picture from that person.

### Edit

6. A credit name and a support link of a person have the button "Edit", which opens the sheet that adds them, with the saved values. A save replaces the values and changes no feed. A Nostr key that the person holds with the old value of the credit name goes with that value.
7. A Nostr key with no credit name has no "Edit", because it has one value. The user removes it and adds a different key.

### Credits Of A Feed

8. In "Add a Credit" and "Add a Credit Name", a selected feed lists its credits and the credits of its first 25 tracks, each name and role one time, after the row of the feed. One selection fills the form with the name, the role, the group, the picture, the information address and the Nostr key. A feed with no credit has only its own row.
9. The search still finds a feed, not a person. A search for the name of a contributor finds that person only when the search of musicindex does.

### The People Page

10. On the People page, "Suggestions from your feeds", "People" and "Payees with no person" fold, with a count. "People" starts open. Each other list starts open with fewer than 6 rows. The page keeps the state of a fold during a visit. A search keeps open each list that it filters.

## Alternatives Considered

- A Nostr result in the feeds that cannot be selected. Not chosen by the planning model: the user could then not use that key.

## Consequences

- A selected feed sends up to 26 requests to musicindex, because the API gives the credits of each track in its own response. The sheet shows no progress during those requests.
- A gray row that can be selected is a different meaning from a gray row that cannot. The tag and the pointer show the difference.

## How This Decision Is Checked

Mechanical: `crates/api/ui-tests/people.test.mjs` examines the words, the merge of a result with a person and the start of an edit sheet. `crates/core/src/people.rs` examines each change. `crates/core/src/musicindex.rs` examines the credits of a feed and its tracks.

Visual: the planning model looks at each sheet at 1280 px, and at 390 px with touch, with `$edges()`, `$fieldText()` and `$overflow()`.
