> Archived: superseded by [ADR 0338](../../adr/0338-the-welcome-page-and-the-first-steps.md) on 2026-12-13. ADR 0338 restates each live rule of this ADR, with the changes of ADR 0321, ADR 0274 and ADR 0337, and adds the decisions of UI findings 178 and 179. The Item Map of ADR 0338 gives the new number of each item.

# ADR 0260: The Welcome Page And The First Steps

- Status: Superseded by ADR 0338
- Date: 2026-11-25
- Owner: operator
- Accepted: 2026-11-25. The global decision on ADR overuse (musicindex-research `df7b823`) sets one current ADR for an area after three changes. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes, with each subsequent change.
- Supersedes: [ADR 0221](0221-the-welcome-page-and-the-first-steps.md), The Welcome Page And The First Steps.
- Changed by: [ADR 0321](../../adr/0321-catalog-and-overview.md) item 27, on 2026-12-06. It restates the change of the archived [ADR 0295](0295-catalog-and-overview.md) item 27 of 2026-12-03, which restates the archived [ADR 0282](0282-catalog-and-overview.md) item 27 of 2026-11-30, which restates the archived [ADR 0263](0263-overview-is-the-start-page-and-each-page-keeps-the-sequence-of-its-feed.md) item 1 of 2026-11-25. The Welcome page shows in the place of an empty Overview (item 1).
- Changed by: [ADR 0274](../../adr/0274-a-text-names-a-music-feed-a-release.md) item 7, on 2026-11-29. Items 2 and 8: "release" replaces "album" in the Welcome rows and in "Add your first release".
- Changed by: [ADR 0337](../../adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) items 1 to 6, on 2026-12-12. Item 6: ADR 0337 gives the dropdown of the connected file hosts. This is the third "Changed by" line, the limit.
- Uses: these current ADRs own a part of this area. This ADR names each one at its item. [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) items 1 to 4 (the rows of step 2), [ADR 0164](../../adr/0164-the-releases-of-a-publisher-feed-have-an-add-row.md) item 3 (the link of the new release to its artist), [ADR 0212](../../adr/0212-the-add-pages.md) (the form "Add tracks" and the search), [ADR 0020](../../adr/0020-first-run-asks-one-question.md) items 3 to 15 (the search of "My music is online already").
- Uses: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) for the first write. [ADR 0045](../../adr/0045-phase-9-crates-test-servers-and-host-forms.md) for the file host forms. [ADR 0321](../../adr/0321-catalog-and-overview.md) for the roles. [ADR 0262](../../adr/0262-a-user-can-export-and-import-an-account.md) for the import.

## Context

- ADR 0221 consolidated the Welcome page and the first steps of ADR 0119.
- ADR 0222 changed the sheet to two stages. ADR 0240 added the publisher path, with the words of ADR 0253. ADR 0321 now holds these words.
- ADR 0321 items 109 and 110 give the publisher row and the first rows of a new publisher or label page.
- This ADR keeps these changes and the recorded checks. It makes no new screen.

## Decision

1. A user with no feed in the collection sees the page "Welcome to Studio" in the place of the empty Releases page. A user with one feed or more sees Releases.
2. The Welcome page has the text "Studio publishes your music so that every music app can play it. What do you want to start with?" It has two groups of large rows, each with an icon, a title, one line and `›`:
    - "I make music": "Start with your artist page. Your albums go on it." It is the primary row.
    - "I run a label": "Start with your label page. Your artists and releases go on it."
    - "I publish music for other artists": "Start with your publisher page. The artists and labels that you publish go on it."
    - In a second group, "My music is online already": "Find your artist or albums, and bring them into Studio." It opens the search of ADR 0297 items 2 to 4.

    ADR 0321 item 109 gives the third row. ADR 0297 replaces the earlier page "By address or name".

3. Below the groups, the line "Moving from a different server? Import an Account" opens the import of ADR 0262, where the shell permits it.
4. The musician and label sheets have two stages, with a step line at the top (ADR 0222 item 8):
    - Musician: "Your name", "Where it lives".
    - Label: "Label name", "Where it lives".
    - Publisher: "Your name", "Where it lives" and "Your first artist" (ADR 0321 item 109).

    For musician and label, the first-step row of item 8 is the next step after the sheet. It is not a stage of the sheet.

5. Step 1 asks for the name ("Artist name", "Label name" or the name of the publisher) and an optional picture. The musician sheet has the hint "A band is one artist. Add the members later, in People."

6. Step 2, "Where it lives", has the text "Studio does not keep your music. It puts your {artist page, label page or publisher page} and your songs on a file host that you choose. You can move them later." Step 2 always shows, also with a connected file host. ADR 0122 items 1 to 4 give its rows and the row that is selected at the start. They also give the select menu of the connected file hosts. A Blossom host holds media only (ADR 0048 item 2), so it is not a row. A row opens the form of that file host (ADR 0045).
7. After step 2, the core makes the publisher feed as a draft, with the role `artist`, `label` or `hosting`. The sheet uses the route of the form that makes a feed. Studio writes nothing. The feed file gets its start value from the name (ADR 0212 item 10, ADR 0321 item 109).

8. Then the page of the new feed opens. The toolbar shows the draft status and "Review", as on each editor page. The page has one large first-step row at its top. The rows of each path are:
    - Musician: "Add your first album", with "Drop the songs in. Studio reads their names and order, and makes the album page." and the button "Add a Release".
    - Label: "Add an artist" and "Add a release" (ADR 0321 item 110).
    - Publisher: "Add an artist" and "Add a label" (ADR 0321 item 109).

9. "Add a Release" opens "Add tracks" of ADR 0212 for a new album of this artist. Studio links the new album or playlist to the publisher feed, and the page of the new release opens (ADR 0164 item 3). The first write of the artist page and the album goes through Review (ADR 0007).
10. The first steps use the words "artist page", "label page", "publisher page", "album", "release" and "file host". They do not use the word "feed". The Add feeds page, the settings and the details keep the word "feed".
11. The Welcome page replaces the question of the first-run wizard, "Do you already have a feed?", and its page "Welcome" (ADR 0020 items 1 and 2). A new user goes from the library folder, or from the sign-up on a server, to the Welcome page. "My music is online already" uses the same search as the answer "Yes" of ADR 0020, and ADR 0020 items 3 to 15 apply to it. Below the groups, the line "Moving from MSP 2.0? Import the Backups" opens the MSP 2.0 import.

## Consequences

- The empty Releases page of a user with no feed is the Welcome page. The Add feeds page does not change for a user with feeds.
- The page of a new publisher feed has the row of item 8 while the feed has no release.

## Non-goals

- A write with no review.
- A new connector or a new file host form.

## How This Decision Is Checked

Mechanical. The tests of the superseded ADR enforce these items, and this ADR adds no test:

- `crates/api/ui-tests/welcome.test.mjs` examines these items:
    - The Welcome page for an empty feed list, and Releases for a list with one feed (item 1).
    - The steps of each path (item 4).
    - The model of step 2 with no connected file host and with two connected file hosts (item 6, ADR 0122 items 1 to 4).
    - The texts of items 2, 5, 6 and 8, with no word "feed" (item 10).
    - The role in the body of the form that makes the feed (item 7).
- `bash tools/gate.sh` passes.

Visual: the visual check of ADR 0119 is closed (task 083). This ADR changes no screen.

Human: the operator does these steps on the server:

1. Sign up as a new user and select "I make music".
2. Give a name and connect a file host.
3. Add an album, and write the two feeds through Review.

The visual pass above belongs to ADR 0119 only. This consolidation records no new visual pass.

## Open Points

- ADR 0222 item 8 gives two stages. ADR 0321 item 109 lists three steps for the publisher path.
- Item 4 keeps the publisher steps of ADR 0321 unchanged. This consolidation does not resolve that difference.

## Item Map

| Superseded item | New item | Source of the change |
| --- | --- | --- |
| ADR 0221 item 1 | 1 | None. |
| ADR 0221 item 2 | 2 | ADR 0240 item 2, ADR 0253 item 12 and ADR 0254 item 45. ADR 0233 replaces the search page. |
| ADR 0221 item 3 | 3 | None. |
| ADR 0221 item 4 | 4 | ADR 0222 item 8: two stages. ADR 0240 item 3 adds the publisher path. |
| ADR 0221 item 5 | 5 | The publisher path of ADR 0240 item 3. |
| ADR 0221 item 6 | 6 | The publisher words of ADR 0253 item 12. |
| ADR 0221 item 7 | 7 | ADR 0240 item 3 and ADR 0254 item 45: role `hosting`. |
| ADR 0221 item 8 | 8 | ADR 0240 item 3 and ADR 0254 items 45 and 46. No online-artist row remains. |
| ADR 0221 items 9 to 11 | 9 to 11 | Item 10 includes the publisher words of ADR 0253 item 12. |
| ADR 0221 "How This Decision Is Checked" | "How This Decision Is Checked" | The recorded visual pass belongs to ADR 0119. |
