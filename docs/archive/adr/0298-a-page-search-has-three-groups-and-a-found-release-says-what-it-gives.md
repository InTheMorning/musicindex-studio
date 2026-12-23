> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0298: A Page Search Has Three Groups, And A Found Release Says What It Gives

- Status: Superseded by ADR 0381
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, through the questionnaire. The operator selected the recommended drawings of findings 93 and 95 (three groups) and finding 94 (a line, a card and one button). The operator then selected the split of finding 96: this record gives one result row, and the button names wait for a subsequent record.
- Source: findings 93 to 96, 100 and 101 of the [UI findings](../../reviews/2026-11-23-ui-findings.md), with their operator choices.
- Technical choices: items 4, 9, 13 and 15 are choices of the main session.
- Bar: crosses modules (the search model, the add forms, the Add sheet of a page and the core search rows). It also prevents an opposite choice by mistake: without this record, an agent keeps one list of results with "Feed · {artist}", and a row that makes a page with no name.
- Changes: [ADR 0297](0297-find-on-music-index-in-an-add-form.md) items 2, 17, 18, 20 and 25. A page form shows three groups, a found release opens a step with a line and a card, and the open point of the Publisher form closes (items 1 to 14).
- Changes: [ADR 0295](0295-catalog-and-overview.md) item 80. The group "On Music Index" of the Add sheet of a page has the groups of items 5 and 6 (item 15).
- Changed by: [ADR 0350](0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 5 to 11, on 2026-12-15. Group 2 has the name "In your collection" and holds a publisher feed of the collection with no file host. Such a row shows its state and **Make It a {Role} Page…**.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0374](../../adr/0374-interface-components.md) and the guard of finding 89 for the result row, musicindex ADR 0080 R-WORD-1 for the kind words, musicindex ADR 0102 R-WORD-3 for the role words, musicindex ADR 0111 R-REQUIRED-6 for a required field, and musicindex ADR 0085 R-CASE-1.

## Context

The operator check of rc.33 and of rc.35 on 2026-12-03 found these problems in "Find on Music Index" of a page form:

- The results are one list "Feeds" of releases, each with "Feed · {artist}". No publisher feed shows first, and "Feed" does not say that a row is a release (finding 93).
- After a release, the sheet shows an address row and "Make a new label page from {release}" with no words that say what each row does (finding 94).
- "Make a new label page from {release}" comes back to the form with an empty field "Name". The release names no label, so the row gives nothing (finding 95). The operator added that the person uses only a label page that Studio can write.
- Four sheets start from the button "Find on Music Index" (finding 96). Task 279 gave each of them the result row `SearchResults` (finding 89).
- Two texts of the add forms say "hosting" (finding 100).
- The Add sheet of a page makes a page from a found release, but ADR 0295 item 80 names the copy (finding 101).

## Decision

### The Groups Of A Page Search (Findings 93 And 95)

1. In a page form (Artist, Label and Publisher), the results of **Find an Artist Page**, **Find a Label Page** and **Find a Publisher Page** have three groups, in this sequence. A group with no row does not show.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
2. "Your {role} pages": each page of the collection that Studio can write, with the role of the form or with no role, whose title has the typed text. The row shows the title and the type: "Nathan Abbott · Label". A selection opens that page. A page of the collection that Studio cannot write does not show in any group.
3. "Publisher feeds on Music Index": each publisher feed of the results that is not in the collection. The row shows the title and the role words of the feed, for example "Nathan Abbott · Label". A feed with the mark "Yours" is added as ADR 0297 item 6 gives. Each other feed has the line "Makes a new {role} page from it", and a selection follows ADR 0297 item 18.
4. A publisher feed of the results that is in the collection shows in group 2 when Studio can write it, and it does not show when Studio cannot write it.
5. "Releases on Music Index": each release of the results. The row is the result row of item 16, with the type label and the artist: "Album · Nathan Abbott". The type label follows musicindex ADR 0080 R-WORD-1. The second line is the title. A result with no stated kind and no track count has no type label, and its first line shows only the artist. When the artist is also missing, the title takes the first line and the row has no second line. No row says "Feed" or "Release".
6. A selection of a release opens the step of items 7 to 12.

This closes ADR 0297 open point 25: the Publisher form shows publisher feeds as each page form does. It changes ADR 0297 item 2 for the page forms.

### The Step After A Release (Findings 94 And 95)

7. The step starts with the back row **‹ Results**. The two rows "Add from …" of ADR 0297 item 3 do not show in this step.
8. When the release names a publisher feed (ADR 0297 item 17), the step says "{release} names this publisher feed. Use it as the {role} page, or make a new {role} page." Below it, a card shows the art, the title, the role words and the host of that feed. A selection of the card follows items 2 to 4 for that feed.
9. The card does not show when that feed is in the collection and Studio cannot write it. Then the line is "{release} names a publisher feed that Studio cannot write. Make a new {role} page." This is a choice of the main session.
10. **Make a New {Role} Page** makes the page as ADR 0297 items 19 to 21 give. It shows only when the release gives a start value for the field "Name" of the form: the artist name for the Artist form, or the title of the publisher feed of item 8. This changes ADR 0297 item 17, which had the row "Make a new {role} page from {title}" in each case.
11. When the release gives no start value for the name, the step says "{release} names no publisher feed and no {role}. Go back and select a different result, or type the name." Its button is **Type the Name**.
12. **Type the Name** opens the form with the link of ADR 0297 item 21 and the focus in the field "Name". The line of ADR 0297 item 20 that asks for the name shows next to the field "Name", with the required mark of musicindex ADR 0111 R-REQUIRED-6. This changes ADR 0297 item 20, which put the line at the bottom of the form.

### The Words Of The Role Hosting (Finding 100)

13. Each text of a page form uses the screen word of the role, "publisher", for the role `hosting` (ADR 0345 items 14 and 111). Examples are "Takes the publisher of {title}." and "Make a New Publisher Page". The word guard of `words.test.mjs` also examines the texts of the add forms.

### The Add Sheet Of A Page (Finding 101)

14. The group "On Music Index" of the Add sheet of a page (ADR 0345 item 80) holds the groups of items 3 and 5. The group "In your collection" of ADR 0345 item 80 takes the place of group 2.
15. A selection in that group follows items 3 to 12, and the new page goes below the page of the sheet (ADR 0345 item 104). This changes ADR 0295 item 80, which named ADR 0297 items 6 to 14. The code makes a page from a found release already, and this record keeps that.

### The Result Row (Finding 96)

16. Each sheet that shows results of Music Index uses the result row `SearchResults`, with the cover and the artist. The guard of finding 89 (`searchresults.test.mjs`) examines each module that sends a search.
17. The names of the buttons and of the sheets of finding 96 are not in this record. A subsequent record gives them, after the restatement of the three records at their limit: ADR 0228, ADR 0256 and ADR 0278.

## Invariants

- No feed rule in the UI (ADR 0065). The core gives the kind, the track count, the host, the role and the writable state of each row. The UI makes the groups and the words.
- Studio offers no page that it cannot write.

## Mechanical Guards

- A Node test of the groups of items 1 to 6: a writable page of the collection in group 2, a read-only page in no group, a "Yours" feed and a feed that is not in the collection in group 3, a release with a track count and a release with none in group 5, and no word "Feed".
- A Node test of the step of items 7 to 12: the line and the card, the card of item 9, the button of item 10 only with a start value, and the line and the button of item 11.
- The guard of `words.test.mjs` finds "hosting" in a text of the add forms (item 13).
- A Node test that the Add sheet of a page gives the groups of item 14.

## Visual Checks

- The Label form with the three groups, the step after a release with a card, and the step of item 11, in Light and in Dark, at 1280 px and at 390 px. The sheet check at 390 px and at 761 px.
- The form after **Type the Name** with the line next to the field "Name".

## Alternatives Considered

- Only pages, no releases (finding 93). Not chosen: a release can name the page that the person looks for.
- Only the card after a release (finding 94). Not chosen: the person can also want a new page.
- One record for each part of finding 96 now. Not chosen by the operator: three records are at their limit.

## Consequences

- A page search shows fewer rows that do nothing.
- The search rows of the core can need the track count and the role of a feed of Music Index.

## Non-Goals

- No change of the Release, Show and Playlist forms (ADR 0297 items 2 and 24).
- No change of the copy (ADR 0297 items 8 to 12).
