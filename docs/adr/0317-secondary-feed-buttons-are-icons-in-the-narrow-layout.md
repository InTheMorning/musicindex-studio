# ADR 0317: Secondary Feed Buttons Are Icons In The Narrow Layout

- Status: Accepted
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator. The operator asked to replace long button texts with icons where possible, to save space (finding 122 of the [UI findings](../reviews/2026-11-23-ui-findings.md)). In the questionnaire with mockups, the operator selected "Secondary icons".
- Technical choices: the icons of item 2, the width limit of item 1 and the condition of item 5 are choices of the main agent session. The operator can change each of them.
- Changes: [ADR 0311](0311-the-shell-and-the-editor-pages.md) item 12. The narrow bar can omit the draft status, and **Versions** is an icon there.
- Uses: musicindex ADR 0068 R-ICON-1 and R-ICON-2, and musicindex ADR 0080 (an icon button is round and has an accessible name).
- Bar: opposite choice by mistake. Without this record, an agent puts the words back on these buttons, or gives an icon to **Review**.

## Context

At 390 px, the bar of a feed page has the undo buttons, the draft status, **Versions** and **Review** on its second row. The page head has **⋯** and **Read Again**. On a publisher page, the page head also shows the draft status, so the bar shows the same text a second time. The operator saw on a phone that these texts take much space.

## Decision

1. In the narrow layout (`max-width: 760px`), **Versions** and **Read Again** on a feed page are round icon buttons. In the wide layout, they keep their text.
2. **Versions** has the Lucide icon `history`. **Read Again** has the Lucide icon `refresh-cw`. While a read runs, **Read Again** keeps its icon and is disabled.
3. Each of these icon buttons has its text as its accessible name and as its tooltip: "Versions" and "Read Again".
4. **Review** keeps its text at each width. It is the primary action of the page.
5. In the narrow layout, the bar does not show the draft status when the page head shows the same text. A status with an error stays in the bar.

## Durable And Situational Rules

Each rule of this record is situational. It gives the present design of the feed bar and the page head.

## Mechanical Guards

- A Node test: the button of **Versions** and the button of **Read Again** each have the accessible name and the tooltip of item 3, and an icon of item 2.
- A Node test: the function that selects the bar status hides it only when the text is the same as the page head text and the status has no error.

## Visual Checks

- The main session: an artist page at 390 px shows the icons of item 2 and **Review** with its text, and no second draft status in the bar. At 1280 px, **Versions** and **Read Again** have their text. Dark and Light.

## Alternatives Considered

### Remove the repeated status only

It saves less space. The operator did not select it.

### Icons on each button, also Review

A new user must guess what the icon of **Review** does, and **Review** is the step before a write. The operator did not select it.
