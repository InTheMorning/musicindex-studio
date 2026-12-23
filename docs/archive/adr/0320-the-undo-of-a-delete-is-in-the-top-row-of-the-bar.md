> Archived: superseded by [ADR 0375](../../adr/0375-undo-and-changed-fields.md) on 2026-12-23. ADR 0375 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0320: The Undo Of A Delete Is In The Top Row Of The Bar

- Status: Superseded by ADR 0375
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator. The operator examined the page "Not written (1)" on an iPhone after a delete, and asked for less clutter (UI finding 126 of the [UI findings](../../reviews/2026-11-23-ui-findings.md)). In the questionnaire with drawings, the operator selected "Undo icon in top row". In that drawing, the status text went after 4 seconds. That breaks musicindex ADR 0026 R-NOTICE-1 item 3, so the operator then selected "Line on the page" for the status text.
- Technical choices: items 4, 8, 9 and 11 are choices of the main agent session. The operator did not receive them as a question. The operator can change each of them.
- Restates: [ADR 0228](0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) items 3 to 5, with the change of items 1 to 6 of this record. ADR 0228 has three "Changed by" lines, so this record takes the ownership of those items. A change of the bar controls of a delete changes this record.
- Changes: [ADR 0290](../../adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) item 8. A Catalog step has no **Redo**, so the bar shows no **Redo** for it (item 4).
- Uses: [ADR 0227](0227-undo-and-redo.md) items 3, 16 and 19 (the keys, the undo of a delete and its error), [ADR 0228](0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) items 1, 2, 6 and 7, musicindex ADR 0026 R-NOTICE-1 (no toast), musicindex ADR 0080 (an icon button has an accessible name).
- Bar: opposite choice by mistake. Without this record, an agent puts the undo controls of a delete back in a second bar row, or shows a **Redo** that cannot do a step.

## Context

After Delete Person or Remove from Collection, the page that opens shows **Undo**, **Redo** and a status text such as "Prosperous Soul is deleted." in its bar (ADR 0228 item 3). At 760 px or less, the bar puts these controls in a second row. The row stays while the app is open (ADR 0228 item 4). **Redo** shows also when it cannot do a step. On an iPhone, the second row takes space on each list page.

Undo and redo arrows that stay in the toolbar are the usual pattern for an editor. Studio keeps the undo of a delete while the app is open, so the arrows stay. A message that goes away by itself is not permitted in the three apps (musicindex ADR 0026 R-NOTICE-1 item 3). Thus the status text goes when the user leaves the page, not after a time.

## Decision

### The Bar Controls Of A Delete

1. After Delete Person or Remove from Collection, the page that opens shows **Undo** in its bar (ADR 0228 item 5). **Undo** puts back the rows with their IDs (ADR 0227 item 16).
2. **Redo** shows only when it can do a step, that is after an **Undo**. **Redo** does the delete again with no confirmation sheet, because the user confirmed it one time.
3. The undo of a delete stays while the app is open. The next delete replaces it. When the core deleted the record, **Undo** shows the error of ADR 0227 item 19.
4. A Catalog step on Overview, on a list page of the Catalog and on "Review the changes" shows **Undo** in the bar (ADR 0290 item 8). It shows no **Redo**, because a Catalog step has no redo.

### At 760 px Or Less

5. The bar of a page with no draft toolbar has one row. **Undo** and, when item 2 gives it, **Redo** are at the right of the title button, in the top row. Examples are People, Overview and each list page of the Catalog.
6. The status text, such as "{name} is deleted." or "{title} is removed from your collection.", is the first line of the content of the page that opens after the delete. It is not in the bar.
7. The status text goes when the user leaves that page. It does not go after a time. When the user comes back to the page, the bar shows **Undo**, and the page has no status text. **Undo** stays (item 3).
8. The line has `role="status"`, so a screen reader reads it. It scrolls with the page.
9. An error of item 3 shows in the same line. It stays until the next **Undo**, **Redo** or delete, also after the user leaves the page.
10. A feed page keeps its draft toolbar in the second row, with **Review** (ADR 0318). This record does not change it.

### At A Width Larger Than 760 px

11. The bar has one row, as before. **Undo**, **Redo** of item 2 and the status text are at the right of the title. The status text stays while the step exists (ADR 0228 item 3).

## Durable And Situational Rules

Each rule of this record is situational. It gives the present design of the bar controls of a delete.

## Mechanical Guards

- A Node test of the bar model of a delete: **Redo** is not given before an **Undo**, and it is given after an **Undo** (item 2).
- A Node test of the Catalog undo buttons: they give no **Redo** (item 4).
- A Node test of the bar model of a delete: the status text goes after the page that showed it closes, and an error text stays (items 7 and 9).
- A Node test of `app.js` and `peoplepages.js`: People, Overview and each list page of the Catalog put the status line first in their content (item 6).

## Visual Checks

- The main session, at 390 px with touch, in Dark and in Light: after Remove from Collection, the list page has one bar row with **Undo** at the right of the title, and no **Redo**. The status text is the first line of the content. After the user opens a different page and comes back, the status text is gone, and **Undo** stays. After **Undo**, **Redo** shows in the top row.
- The main session, at 1280 px: the bar has **Undo** and the status text in one row, and no **Redo** before an **Undo**.
- The operator, on the iPhone, after a deployment: delete a release that was never written, then touch **Undo**.

## Alternatives Considered

### A message at the bottom with Undo

This is the usual pattern on a phone, but the undo is gone when the message goes. Studio keeps the undo while the app is open (item 3), so the message would hide an action that is still available. The operator did not select it.

### A status text that goes after 4 seconds

The first drawing that the operator selected had this. It breaks musicindex ADR 0026 R-NOTICE-1 item 3, which applies to the three apps.

### Undo in the menu ⋯

This gives the least clutter, but the user must touch two times and must know where to look. The operator did not select it.

### A smaller second row

The row still takes space on each list page. The operator did not select it.
