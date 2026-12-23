# Studio v1 Task 299: The Podping Menu And The Narrow Tab Row

Decision: [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) items 39, 44, 50, 54 and 135 to 137. This file cites the item numbers of the archived ADR 0319. The item map of ADR 0376 gives the current numbers. UI findings 124 and 125 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done on 2026-12-05, with the screenshot visual check of the main session. The visual gate for the operator is open.

## Work

### The Notice After A Write (ADR 0319 items 1 to 4)

1. `crates/api/ui/outsidecheck.js`: add `export function writeNoticeMenu(layout)`. It returns the menu items of the notice after a write, in this sequence:
   - `{ id: 'check', label: layout.action }` when `layout.action` is set.
   - `{ id: 'podping', label }` when a line of `layout.lines` has `action`. `label` is the `action` of the first such line.
   - An empty list when `layout` is null or has no action.
2. `crates/api/ui/app.js`, `PodpingLines`: add a prop `buttons` (default `true`). When it is `false`, a line renders no button and gets no class `has-action`. The notice after a move keeps the buttons. The notice after a write passes `buttons=${false}`.
3. `crates/api/ui/app.js`, the actions row of the notice after a write: remove the button of `writeLayout.action`. After **Dismiss**, render `MenuControl` from `crates/api/ui/menu.js` with `buttonLabel="⋯"`, `accessibleName="More for the podping"`, `menuLabel="More"` and the items of `writeNoticeMenu(writeLayout)`. Render it only when the list has an item. `onSelect`: the id `check` calls `checkWriteAgain`, and the id `podping` calls `sendPodping`. Disable each item while `busy || sending`.
4. `crates/api/ui/styles.css`: at `max-width: 760px`, a podping line of the notice after a write (`.write-notice .podping-line`) does not show `.mono.podping-url`. The state tag and the time stay. The actions row keeps **Dismiss** at the left and **⋯** after it. The notice keeps its height when **⋯** comes or goes (ADR 0228 item 10).

### The Narrow Tab Row (ADR 0319 items 5 to 10)

5. `crates/api/ui/movepages.js`: add `export function tabRowMenuItems(feed, headMenu)`, after `headMenuItems`. On a publisher feed (`isPublisher` of `shell.js`), it returns `headMenu` unchanged. On each other feed, it returns `{ id: 'outline', label }` first, then each item of `headMenu`. `label` is "Sections" for a playlist (`isPlaylist` of `shell.js`) and "Tracks and Sections" for each other feed. The first item of `headMenu` gets `separatorBefore: true`.
6. `crates/api/ui/app.js`, `PageTabs`: add an optional prop `menu`, an object `{ items, onSelect, accessibleName }`. In the narrow branch for a feed page (not `settings`):
   - On a release or a playlist, remove the button "‹ Sections". The row holds the select menu, then `MenuControl` with `buttonLabel="⋯"`, `menuLabel="More"` and `menu.items`.
   - On a publisher feed, keep "‹ Catalog" at the left of the select menu. Add the `MenuControl` at the right of the select menu when `menu.items` has an item.
   - Update the comments to cite ADR 0319 items 5 to 9. Remove the citations of ADR 0228 item 11, ADR 0263 item 18 and ADR 0254 items 7 and 10 where they no longer apply. Cite ADR 0302 item 69 for "‹ Catalog".
7. `crates/api/ui/app.js`, `EditableFeed`: read `useNarrow()`. When the page is narrow and `pageTabs(feed, view)` gives one or more tabs, the page head does not render its `.head-actions` menu. Pass `menu` to `PageTabs` with `items: tabRowMenuItems(feed, headMenu)` and the same `accessibleName` as the head menu. `onSelect`: the id `outline` calls `go({ name: 'outline', id: feed.id, ...(view.from ? { from: view.from } : {}) })`. Each other id does the same step as in the head menu (`refresh()` or `onPageAction`). A wide page and a page with no tabs keep the head menu.
8. `crates/api/ui/styles.css`: the narrow `.page-tab-row` gives the select menu the free width. The menu button **⋯** keeps its round size of 44 px with touch. Nothing in the row goes past the window edge at 390 px.

### Tests And Records

9. `crates/api/ui-tests/outsidecheck.test.mjs`: tests of `writeNoticeMenu` (mechanical 1).
10. `crates/api/ui-tests/feed-buttons.test.mjs`: tests of `tabRowMenuItems` (mechanical 2).
11. `crates/api/ui-tests/narrow-root.test.mjs`: delete the test "ADR 0228 item 11: the button "‹ Sections" …". Its rule is superseded. Add the source tests of mechanical 3 and 4 in its place.
12. Each failure message names ADR 0319 and its item, and gives the fix, for example: "ADR 0319 item 6: the narrow tab row of a release has no button "‹ Sections". Put the outline item first in the menu ⋯ of the tab row (tabRowMenuItems in movepages.js)."

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Menu button | reuse | crates/api/ui/menu.js | `MenuControl` gives the menu **⋯** in the notice and in the tab row. |
| Notice model | extend | crates/api/ui/outsidecheck.js | `writeNoticeMenu` reads the layout that `writeNotice` gives. |
| Page menu model | extend | crates/api/ui/movepages.js | `tabRowMenuItems` adds the outline item to the items of `headMenuItems`. |
| Page tabs | extend | crates/api/ui/app.js | `PageTabs` gets the prop `menu` for its narrow row. |
| Podping lines | extend | crates/api/ui/app.js | `PodpingLines` gets the prop `buttons`. |
| Feed kind helpers | reuse | crates/api/ui/shell.js | `isPublisher`, `isPlaylist` and `pageTabs` select the label and the row. |
| Narrow hook | reuse | crates/api/ui/app.js | `useNarrow` gives the narrow layout to `EditableFeed`. |
| Styles | extend | crates/api/ui/styles.css | The rules of the notice lines and of `.page-tab-row` change. |

## Acceptance Criteria

Mechanical:

1. `writeNoticeMenu` gives `[check, podping]` for a "no reply" layout with a line action, `[check]` with no line action, `[podping]` for a layout with only a failed line, and `[]` for a "waiting" layout, a "confirmed" layout and `null`. The label of `podping` is the label of the line.
2. `tabRowMenuItems`: on a release with the head items `[refresh]`, the result is `[outline "Tracks and Sections", refresh with separatorBefore]`. On a playlist, the label is "Sections". On a publisher feed, the result is the head items unchanged. With no head items, a release gives only the outline item.
3. A source test of `app.js`: the narrow row of `PageTabs` has no text "‹ Sections" and has `MenuControl`. The publisher branch keeps "‹ Catalog".
4. A source test of `app.js`: the notice after a write passes `buttons=${false}` to `PodpingLines`, and its actions row has `writeNoticeMenu` after **Dismiss**. The notice after a move does not pass `buttons=${false}`.
5. The Node tests pass, and `tools/gate.sh` passes.
6. A browser walk at 390 px with touch, on a release page: the tab row has the select menu and the button "More for …". `.head-actions` is absent. The menu opens inside the window, and its first item is "Tracks and Sections". The item opens the outline page. The fit check gives no finding.
7. The same walk at 1280 px: `.head-actions` is present, and the tab row is the segmented control.

Visual, by the main session:

1. At 390 px, in Dark and in Light: a release page shows one row with the tab menu and **⋯**, and no **⋯** in the page head. **⋯** is open in one shot.
2. At 390 px: the notice after a write in the state "no reply" shows **Dismiss** and **⋯**, no button in the podping line, and no address. **⋯** is open in one shot, with **Check Again** and **Send the Podping Again**. If the harness cannot make this state, report this check as open.
3. At 390 px: a publisher page shows "‹ Catalog", the tab menu and **⋯** in one row.

Visual, by the operator. This gate is open:

1. On the iPhone, after a deployment: open a release. The tab row shows the tab menu and **⋯**. Touch **⋯**, then "Tracks and Sections". The outline page shows.
2. After a write, while Music Index has not read it: the notice shows **Dismiss** and **⋯**. Touch **⋯**. **Check Again** and **Send the Podping Again** show.

## Result

- `writeNoticeMenu` in `outsidecheck.js` and `tabRowMenuItems` in `movepages.js` give the two menus. `PageTabs` gets the prop `menu`. `PodpingLines` gets the prop `buttons`.
- Mechanical 1 to 4: the Node tests pass, 1234 tests, 0 failures.
- Mechanical 5: `tools/gate.sh` passes.
- Mechanical 6, walk `.studio-dev/task-299/steps.json` at 390 px with touch: on the release, the tab row has the select menu (16 to 322 px) and "More for Glass Rooms" (330 to 374 px). `.head-actions` is absent. The menu is inside the window (194 to 374 px) with the items "Tracks and Sections", a separator and "Refresh". "Tracks and Sections" opened the outline page. On the playlist, the first item is "Sections". On the publisher, the row has "‹ Catalog", the select menu and **⋯**, and the menu has no outline item. The fit check gave no finding at 390 px and 761 px. The console had no errors.
- Mechanical 7: at 1280 px, `.head-actions` is present, and the tab row is the segmented control.
- The notice after a write in the state "no reply": the podping line has no button. At 390 px, the address has `display: none`. The actions row has **Dismiss** and "More for the podping". The menu has **Check Again** and **Send the Podping Again**, inside the window. At 1280 px, the line shows the address.
- Visual, by the main session: met for checks 1 to 3, in Dark and in Light.

## Rules For A Delegate

- Write prose and code comments under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it.
- Syntax check of a UI file: copy it to `$TMPDIR/x.mjs`, then run `tools/node --check $TMPDIR/x.mjs`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs` and `tools/gate.sh`. Report each result.
- Do not do the browser walk or the visual checks. The main session does them.
- Do not make a decision that ADR 0319 does not give. Stop and report the question.
