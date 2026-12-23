> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0155: The Sort Menu Names Both Directions

- Status: Superseded by ADR 0374
- Date: 2026-11-08
- Owner: operator
- Accepted: 2026-11-08 by the operator, through the orchestrator session, with musicindex ADR 0054.
- Uses: musicindex ADR 0054 R-LIST-13 and R-LIST-14, musicindex ADR 0043 R-LIST-6.
- Changes: [ADR 0153](0153-the-people-list-has-a-sort-and-names-sort-with-numbers.md) item 1, and the reverse icon of task 094 on Releases.
- Changed by: [ADR 0287](../../adr/0287-library-and-file-operations.md) item 100, on 2026-12-01. It restates the change of the archived [ADR 0231](0231-a-new-release-writes-its-artist-page-and-the-files-of-a-restored-release.md) items 4 and 5 of 2026-11-20. Item 1: "Page Order" replaces "Feed Order", as in musicindex ADR 0054.
- Changed by: [ADR 0345](../../adr/0345-catalog-and-overview.md) items 35, 72 and 78, on 2026-12-15. It restates the change of the archived [ADR 0321](0321-catalog-and-overview.md) items 35, 72 and 78 of 2026-12-06, which restates the archived [ADR 0295](0295-catalog-and-overview.md) items 35, 72 and 78 of 2026-12-03, which restates the archived [ADR 0282](0282-catalog-and-overview.md) items 35, 72 and 78 of 2026-11-30, which restates the archived [ADR 0263](0263-overview-is-the-start-page-and-each-page-keeps-the-sequence-of-its-feed.md) items 1, 3, 4 and 5 of 2026-11-25. Overview and the group Releases of a page have no sort menu, no reversed sequence and no view icons (items 5 and 17). The sort "Feed Order" is not in a menu.

## Context

Releases, the page of an artist or a label, "Not linked", "Other feeds" and the People list had a sort menu and a reverse icon. musicindex ADR 0054 replaces the reverse icon with a menu that names both directions of each sort.

## Decision

1. The sort menu of each list of Studio lists each sort in its usual direction, then in its reversed direction, as words: "Newest", "Oldest", "A to Z", "Z to A", "Feed Order", "Feed Order, Reversed" (R-LIST-13 item 2).
2. No list of Studio has a reverse icon. The trigger names the current entry, and only that entry has the check mark.
3. Each list of Studio with a control has two or more sorts. Thus no list of Studio has the "Reverse" toggle of R-LIST-14.
4. The state of a list does not change: it is a sort and a direction. Releases keeps a reversed direction in the address as `reversed=1`. A feed group and the People list keep it in the navigation record (ADR 0254 item 13a, ADR 0153 item 3). A letter bar of "Z to A" shows its letters from Z to A.
5. The view icons of Releases do not change.

## How This Decision Is Checked

Mechanical: `crates/api/ui-tests/shell.test.mjs` examines the entries of the menu and their sequence. The tests of ADR 0153 and task 094 examine the reversed order of the rows and of the letters.

Visual, by the agent: the menu of Releases and of the People list at 1280 px and at 390 px with touch. No list shows a reverse icon.

Visual result: passed on 2026-11-08 after a correction of the Releases menu at 390 px ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)).
