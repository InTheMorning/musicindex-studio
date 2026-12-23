> Archived: superseded by [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) on 2026-12-23. ADR 0376 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0317: Secondary Feed Buttons Are Icons In The Narrow Layout

- Status: Superseded by ADR 0376
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator. The operator asked to replace long button texts with icons where possible, to save space (finding 122 of the [UI findings](../../reviews/2026-11-23-ui-findings.md)). In the questionnaire with mockups, the operator selected "Secondary icons". Amended on 2026-12-05 by the operator, before the build: **Read Again** goes into the menu **⋯** with the name "Refresh" (items 2, 3 and 6).
- Technical choices: the icons of item 2, the width limit of item 1 and the condition of item 5 are choices of the main agent session. The operator can change each of them.
- Changed by: [ADR 0319](0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 5 and 7, on 2026-12-05. Items 3 and 6: at narrow width, the menu **⋯** is in the tab row when the page has one. On a release or a playlist, its first item opens the outline page.
- Changes: [ADR 0311](0311-the-shell-and-the-editor-pages.md) item 12. The narrow bar can omit the draft status, and **Versions** is an icon there.
- Uses: musicindex ADR 0068 R-ICON-1 and R-ICON-2, and musicindex ADR 0080 (an icon button is round and has an accessible name).
- Bar: opposite choice by mistake. Without this record, an agent puts the word back on **Versions**, gives an icon to **Review**, or puts **Read Again** back in the page head.

## Context

At 390 px, the bar of a feed page has the undo buttons, the draft status, **Versions** and **Review** on its second row. The page head has **⋯** and **Read Again**. A release page has no **⋯**. On a publisher page, the page head also shows the draft status, so the bar shows the same text a second time. The operator saw on a phone that these texts take much space.

## Decision

1. In the narrow layout (`max-width: 760px`), **Versions** on a feed page is a round icon button. In the wide layout, it keeps its text. With the trial of [ADR 0305](0305-shell-and-navigation.md) item 37 on, the bar has no **Versions** button.
2. **Versions** has the Lucide icon `history`, with "Versions" as its accessible name and as its tooltip.
3. The page head has no button **Read Again**. The menu **⋯** of the page head has the item "Refresh" in its place, at each width. The item shows where **Read Again** showed before: on a feed with a hosted version, and not while the feed has a change from outside that waits for a choice. "Refresh" does the read of **Read Again**. While the read runs, the item says "Refreshing…" and is disabled.
4. **Review** keeps its text at each width. It is the primary action of the page.
5. In the narrow layout, the bar does not show the draft status when the page head shows the same text. A status with an error stays in the bar.
6. Each feed page with "Refresh" has the menu **⋯**, also a release page and a playlist page. "Refresh" is the last item, after a separator when the menu has other items. With the trial of [ADR 0305](0305-shell-and-navigation.md) item 37 on, "Versions" is directly before "Refresh", and the separator is before "Versions".

## Durable And Situational Rules

Each rule of this record is situational. It gives the present design of the feed bar and the page head.

## Mechanical Guards

- A Node test: the button of **Versions** has the accessible name, the tooltip and the icon of item 2.
- A Node test: the menu items of the page head end with "Refresh" when the feed has a hosted version, and the page head has no button **Read Again**.
- A Node test: the function that selects the bar status hides it only when the text is the same as the page head text and the status has no error.

## Visual Checks

- The main session: an artist page at 390 px shows the icon of **Versions**, **Review** with its text, no second draft status in the bar, and no **Read Again**. **⋯** opens with "Refresh" inside the window. At 1280 px, **Versions** has its text. Dark and Light.

## Alternatives Considered

### Remove the repeated status only

It saves less space. The operator did not select it.

### Icons on each button, also Review

A new user must guess what the icon of **Review** does, and **Review** is the step before a write. The operator did not select it.
