> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0172: A List Is One Tab Stop

- Status: Superseded by ADR 0374
- Date: 2026-11-10
- Owner: operator
- Accepted: 2026-11-10 by the operator. The orchestrator session relayed the decision of musicindex ADR 0061.
- Technical choices: items 2, 5 and 6 are choices of the planning model.
- Applies: musicindex ADR 0061 R-LISTKEY-1 items 1 to 6 and R-LISTKEY-2 items 1 to 3, at musicindex `5123573`.
- Changed by: musicindex ADR 0078 R-GRIDKEY-1, at musicindex `574c4c4`, for the keys of item 3.
- Changed by: [ADR 0345](../../adr/0345-catalog-and-overview.md) items 29 and 35, on 2026-12-15. It restates the change of the archived [ADR 0321](0321-catalog-and-overview.md) items 29 and 35 of 2026-12-06, which restates the archived [ADR 0295](0295-catalog-and-overview.md) items 29 and 35 of 2026-12-03, which restates the archived [ADR 0282](0282-catalog-and-overview.md) items 29 and 35 of 2026-11-30, which restates the archived [ADR 0263](0263-overview-is-the-start-page-and-each-page-keeps-the-sequence-of-its-feed.md) item 3 of 2026-11-25. Overview has no tiles view (item 5).
- Uses: [ADR 0171](0171-a-closed-fold-is-a-row-and-enter-closes-the-field-list.md) for the types of row. [ADR 0157](../../adr/0157-the-page-tabs-are-a-segmented-control.md) item 5 for the keys of a segmented control.

## Context

In Studio, each row of a list is its own Tab stop, and no list has arrow keys. A keyboard user must push Tab one time for each row to go through a long list. musicindex ADR 0061 makes a list or a tree one Tab stop for the three apps.

## Decision

1. Each list and each tree of item 2 follows musicindex ADR 0061 R-LISTKEY-1 for its keys and R-LISTKEY-2 for its roles.
2. The lists and the trees of Studio:
    - **Trees:** the left panel (the levels, a release and its tracks) and the folders of the file picker.
    - **Lists with expandable rows:** the credit and value rows (`entry-row`), the recipient rows and the rows of "Where this person is".
    - **Lists of rows that open a page or select a value:**
        - the rows of `ListRow` on the People page and on the page of a person
        - the rows of each `PickFold`
        - the rows of the Add feeds page
        - the results of `SearchResults`
        - the list view of Releases
3. The tiles view of Releases is a list too. Its keys follow musicindex ADR 0078 R-GRIDKEY-1. The key module reads the lines of tiles from the layout at each key press. Up on the first line and Down on the last line do not move.
4. A fold header (ADR 0171 item 2), a segmented control (ADR 0157 item 5), a select menu and the field list of ADR 0154 keep their own keys.
5. The list remembers its current row. When Tab goes back into the list, the focus goes to that row.
6. One module gives the keys of each list and each tree. A list does not write its own key handler.

## How This Decision Is Checked

Mechanical:

- A Node test of the key module gives the next row of a list model for Up, Down, Home and End. It also gives the open condition after Right and Left.
- A Node test gives, for a tree model, the parent row after Left on a child row.
- A Node test gives the 11 vectors of musicindex ADR 0078 for the tiles of item 3. It also gives the lines from the top of each tile.
- A browser drive presses Tab into each list and each tree of item 2. One Tab stop holds the list, and the next Tab leaves it.
- A browser drive reads the roles: `tree` and `treeitem` with `aria-expanded` on each tree, and a button with `aria-expanded` on each expandable row.

Visual, by the agent: the focus ring on the current row of each list, in the light and the dark theme, at the desktop width.

Human, by the operator: the keys on the left panel and on the Credits page with a real keyboard, in the AppImage.
