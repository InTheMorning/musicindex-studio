> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0157: The Page Tabs Are A Segmented Control

- Status: Superseded by ADR 0373
- Date: 2026-11-08
- Owner: operator
- Changed by: [ADR 0197](0197-the-tabs-and-the-field-rows-follow-the-editor-column.md). The tabs are a select menu when they do not fit their column, not at a window width of 760 px.
- Changed by: [ADR 0345](../../adr/0345-catalog-and-overview.md) items 29 and 35, on 2026-12-15. It restates the change of the archived [ADR 0321](0321-catalog-and-overview.md) items 29 and 35 of 2026-12-06, which restates the archived [ADR 0295](0295-catalog-and-overview.md) items 29 and 35 of 2026-12-03, which restates the archived [ADR 0282](0282-catalog-and-overview.md) items 29 and 35 of 2026-11-30, which restates the archived [ADR 0263](0263-overview-is-the-start-page-and-each-page-keeps-the-sequence-of-its-feed.md) item 4 of 2026-11-25. Releases has no view icons now. The filters of Overview are a segmented control (item 3).
- Accepted: 2026-11-08 by the operator, through the orchestrator session. The tabs of a feed page must look like the scope control of the search page of musicindex.org.
- Uses: musicindex ADR 0051 R-SEG-1 and R-SELECT-1, and the tokens of `../musicindex-assets` that it gives.
- Changes: [ADR 0135](0135-the-panel-holds-the-content-and-the-page-has-tabs.md) item 6, the look of a selected tab.

## Context

The pages of a feed are tabs on the feed page (ADR 0135). Each tab was its own rounded button. The selected tab had the accent tint and an accent outline. musicindex ADR 0051 gives one segmented control and one selected look to the three apps, and the search page of musicindex.org uses them.

## Decision

1. The tabs of a feed page are a segmented control of R-SEG-1 items 1 to 7. A tray with the fill `fill-soft` holds the segments. Each segment has the same width, no fill of its own and the muted text color.
2. The selected tab has the selected look of R-SELECT-1: the gradient, the inner edge, the top highlight, the text color and the semibold weight. It keeps `aria-current="page"`.
3. When the page is too narrow for the segments, the tray keeps its width. A label then wraps in its segment, as on musicindex.org. At 760 px or less, the tabs of a feed page and of a track page are the row of ADR 0197 item 1. That row moves sideways (operator choice, 2026-12-22, [finding 206](../../reviews/2026-11-23-ui-findings.md)). The tabs of each other page stay one select menu (ADR 0135 item 6).
4. Each other row of Studio that selects one view of the same content gets the same look. The sort menu, the view icons of Releases and the rows of the left panel keep their own look.
5. Each segmented control of Studio is one Tab stop: the selected segment (R-SEG-1 item 7). Left and Right move the focus to the next segment and wrap, and Home and End go to the first and the last segment. A key moves only the focus, and Enter or Space selects the segment. This is the manual activation of the scope control of musicindex.org. The elements, their roles and `aria-current` or `aria-pressed` do not change.
6. Studio copies `tokens.json` from `../musicindex-assets` with the values of musicindex ADR 0051.

## How This Decision Is Checked

Mechanical: the Node tests compare `styles.css` with `tokens.json`. A Node test of `shell.js` examines the keys of item 5.

Visual, by the agent:

- The album page at 1280 px and at 800 px, in the dark and the light theme.
- The keyboard focus on a tab.
- One image of the tabs adjacent to the scope control of musicindex.org.

Visual result: passed on 2026-11-08 ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)).
