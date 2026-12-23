> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0153: The People List Has A Sort, And Names Sort With Numbers

- Status: Superseded by ADR 0374
- Date: 2026-11-07
- Owner: operator
- Accepted: 2026-11-07 by the operator, through the orchestrator session, with musicindex ADR 0053.
- Uses: musicindex ADR 0053 R-LIST-8 to R-LIST-12, musicindex ADR 0080 R-LIST-1 and musicindex ADR 0043 R-LIST-6 and R-LIST-7.
- Changed by: [ADR 0155](0155-the-sort-menu-names-both-directions.md). The sort menu names both directions, and the list has no reverse icon.
- Changed by: [ADR 0287](../../adr/0287-library-and-file-operations.md) item 100, on 2026-12-01. It restates the change of the archived [ADR 0231](0231-a-new-release-writes-its-artist-page-and-the-files-of-a-restored-release.md) items 4 and 5 of 2026-11-20. Item 7: "Page Order" replaces "Feed Order", as in musicindex ADR 0054.
- Changed by: [ADR 0345](../../adr/0345-catalog-and-overview.md) items 35, 72 and 78, on 2026-12-15. It restates the change of the archived [ADR 0321](0321-catalog-and-overview.md) items 35, 72 and 78 of 2026-12-06, which restates the archived [ADR 0295](0295-catalog-and-overview.md) items 35, 72 and 78 of 2026-12-03, which restates the archived [ADR 0282](0282-catalog-and-overview.md) items 35, 72 and 78 of 2026-11-30, which restates the archived [ADR 0263](0263-overview-is-the-start-page-and-each-page-keeps-the-sequence-of-its-feed.md) items 3 and 7 of 2026-11-25. The page of an artist or a label has no sort. Its one sequence is the sequence of the feed (items 12 and 17).

## Context

musicindex ADR 0053 gives the lists of the three apps that have a sort, a reverse icon and view icons. Before this record, only Releases and the page of an artist or a label had these controls in Studio. The People list was always A to Z. The payees with no person came in the order of their addresses. The library files of a feed came in the order of their paths as text, so "15.mp3" came before "2.mp3".

## Decision

1. The People list has the sorts "A to Z", the default, and "Newest", with the reverse icon (R-LIST-9). It has no view icons, because its rows have no art (R-LIST-10). "Newest" gives the person that the user added last first. The core gives the time when the user added each person.
2. The sort control of the People list is at the right end of the row of "Add a Person" and "Export People" (R-LIST-11 item 1). "A to Z" shows the letter bar of R-LIST-1 item 2 in the fold "People".
3. The People list keeps its sort and its reversed state in the navigation record of the session. The page of an artist or a label does the same (ADR 0254 item 13a). The address does not keep them.
4. Each sort by name in the UI and in the core uses the order key of musicindex-lib (Stophammer ADR 0090, musicindex ADR 0117 R-CORE-1). The key ignores the marks of a letter, and it reads a number in a name as a number (R-LIST-12 item 1). A name that starts with no letter from A to Z is in the group "#". That group is first in "A to Z" and last in "Z to A" (musicindex ADR 0156 item 102). This applies to these lists:
   - Releases and the left panel.
   - The menus of people and feeds, and the album menu of a new album.
   - The file picker and the file lists of the Files page.
5. The payees with no person sort by name. A payee with no name comes after the names, by the address that its row shows (R-LIST-12 item 2). The same order applies in the sheet "Add a Wallet".
6. Each other list of Studio keeps its order and has no control (R-LIST-8):
   - The tracks and the releases that a position menu orders (ADR 0081).
   - The recipients (ADR 0144) and the credits.
   - The suggestions, and the results of each picker (ADR 0151 item 8).
   - The lists of the page of a person.
   - The file hosts, the collections, the change sets and the versions.
7. The page of an artist or a label keeps "Feed Order" as its default (ADR 0254 item 13a). The user edits this sequence of releases in the publisher feed. The row "The releases of an artist, a label or a name" of R-LIST-9 has no "Feed Order". This difference stays open until a musicindex record decides it.

## How This Decision Is Checked

Mechanical:

- `crates/api/ui-tests/people.test.mjs`: the People model gives "A to Z" first and as the default, "Newest" by the time of addition, the reversed orders and the letters. The payees sort by name, with a payee with no name last.
- `crates/api/ui-tests/shell.test.mjs`: the name order reads numbers as numbers, and Releases "A to Z" puts "Volume 9" before "Volume 10".
- `studio-core` test `a_person_gives_the_time_when_the_user_added_it`.

Visual: the People list at 1280 px in "A to Z", "Newest" and "Oldest", and at 390 px with touch. The Files page shows "2.mp3" before "15.mp3".

Visual result: passed on 2026-11-08 ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)).
