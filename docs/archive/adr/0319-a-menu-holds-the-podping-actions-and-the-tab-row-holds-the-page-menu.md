> Archived: superseded by [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) on 2026-12-23. ADR 0376 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0319: A Menu Holds The Podping Actions, And The Tab Row Holds The Page Menu

- Status: Superseded by ADR 0376
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator. The operator examined a release page on an iPhone and asked for less clutter (UI findings 124 and 125 of the [UI findings](../../reviews/2026-11-23-ui-findings.md)). In the questionnaire with drawings, the operator selected "⋯ beside Dismiss" for finding 124 and "Tab menu + ⋯ in one row" for finding 125.
- Technical choices: items 4, 9 and 10 and the label "Sections" of item 7 are choices of the main agent session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0318](../../adr/0318-the-shell-and-the-editor-pages.md) item 14. At narrow width, the tab row of a release or a playlist has no button "‹ Sections". The menu **⋯** of the page opens the outline page (items 5 to 8).
- Changes: [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 145 and 147, for the notice after a write. **Send the Podping Again** is an item of the menu **⋯** of the notice, not a button in the podping line (items 1 to 3).
- Changes: [ADR 0317](0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md) items 3 and 6. At narrow width, the menu **⋯** with "Refresh" is beside the name in the page head (item 5).
- Changes: [ADR 0295](0295-catalog-and-overview.md) item 112. The button "‹ Sections" goes. The menu item "Tracks and Sections" or "Sections" opens the outline page (item 7).
- Uses: [ADR 0388](../../adr/0388-feed-check.md) items 24 and 25 (**Check Again** of the notice after a write), [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 45 (the notice keeps its height), musicindex ADR 0080 (an icon button has an accessible name).
- Bar: crosses modules (the notice model, the page tabs and the page head). Without this record, an agent puts the button back in the podping line, or puts "‹ Sections" back at the left of the tab menu.

## Context

The notice after a write shows a podping line for each announcement. In the state "no reply", the actions row has **Check Again** and **Dismiss**, and the podping line has **Send the Podping Again** at its right. On an iPhone, the three buttons take much space, and the line hides its address to make space for the button.

At 760 px or less, a release page has a row with the button "‹ Sections" and the select menu of the tabs. The menu **⋯** with "Refresh" (ADR 0317) is in the page head, on its own row. The operator saw that the two rows and the button "‹ Sections" give clutter.

## Decision

### The Notice After A Write

1. A podping line of the notice after a write has no button.
2. The actions row of the notice has **Dismiss**, then a menu button **⋯** at its right. The menu holds **Check Again** when the notice gives it (ADR 0326 item 25). Then it holds **Send the Podping Again** or **Send the Podping** when a podping line gives that action (ADR 0299 items 144 and 145). The items keep this sequence.
3. The menu button **⋯** shows only when the menu has an item. Its accessible name is "More for the podping". The actions row stays when the button comes or goes, so the notice keeps its height (ADR 0228 item 10).
4. At 760 px or less, a podping line of the notice after a write does not show the address of the feed. It shows the state and the time. At a larger width, the line shows the address as before.

### The Tab Row At Narrow Width

5. At 760 px or less, the menu **⋯** of each feed page is in the page head, beside the name. The tab row holds only the tabs (ADR 0197 item 1). A page with no menu item has no button **⋯**. Operator choice, 2026-12-22 ([finding 206](../../reviews/2026-11-23-ui-findings.md)).
6. On a release and on a playlist, the tab row has no button "‹ Sections".
7. The first item of that menu opens the outline page (ADR 0318 item 14). It replaces "‹ Sections". On a release, its label is "Tracks and Sections". On a playlist, its label is "Sections", because the outline of a playlist has no tracks (ADR 0318 item 7). A separator follows it. Then the menu holds the actions of the page and "Refresh", as ADR 0317 items 3 and 6 give them. At 760 px or less, a separator and these items follow: "Copy the Feed Address" when the feed has a public address, and the link to Music Index when ADR 0220 gives it.
8. The stack of ADR 0318 item 14 does not change: Overview, the feed page, the outline page and a part.
9. A narrow publisher page has no button "‹ Catalog". The mark and the title of the bar open the root page (musicindex ADR 0080 R-TITLE-1 and R-TITLE-2). The menu has no item for the outline, because a publisher feed has no outline. Operator choice, 2026-12-22 ([finding 206](../../reviews/2026-11-23-ui-findings.md)).
10. A page with no tab row keeps the menu **⋯** in its page head. An example is a track page. A layout wider than 760 px keeps the menu **⋯** in the page head, and it does not change.

## Durable And Situational Rules

Each rule of this record is situational. It gives the present design of the notice after a write and of the narrow tab row.

## Mechanical Guards

- A Node test of the notice model: the menu items of the notice after a write are **Check Again**, then the podping action, each only when the notice gives it. A notice with no action gives no item (items 2 and 3).
- A Node test of `app.js`: the podping lines of the notice after a write get no button, and the actions row has the menu after **Dismiss** (items 1 and 2).
- A Node test of the menu model of the tab row: on a release, the first item opens the outline page with the label "Tracks and Sections", and a separator follows it. On a playlist, the label is "Sections". On a publisher page, the menu has no item for the outline (items 7 and 9).
- A Node test of `app.js`: the narrow tab row has no button "‹ Sections", and a publisher page keeps "‹ Catalog" (items 6 and 9).

## Visual Checks

- The main session, at 390 px with touch, in Dark and in Light: a release page shows one row with the tab menu and **⋯**. **⋯** opens inside the window with "Tracks and Sections" first. The page head has no **⋯**. "Tracks and Sections" opens the outline page.
- The main session, at 390 px: the notice after a write in the state "no reply" shows **Dismiss** and **⋯**, and no button in the podping line. **⋯** opens inside the window with **Check Again** and **Send the Podping Again**.
- The main session, at 1280 px: the page head keeps **⋯**, and the notice shows the address in the podping line.
- The operator, on the iPhone, after a deployment: open a release, then open the menu **⋯** of the tab row and the menu **⋯** of the notice after a write.

## Alternatives Considered

### Icons in the podping line

A round icon in the line saves space, but the user must guess the meaning of a "send again" icon. The operator did not select it.

### A segmented control with icons for the tabs

Six tabs do not fit in 390 px as icons with clear meanings. The operator did not select it.

### "Sections" as a tab of the menu

The outline page is not a tab of the feed. A select menu item that opens a different page in the stack surprises the user. The operator did not select it.
