> Archived: superseded by [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) on 2026-12-23. ADR 0382 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0349: "Retire And Remove" Is The Last Section Of Settings, And The Row Menu Opens It

- Status: Superseded by ADR 0382
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-13 by the operator, through the questionnaire of finding 172 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The record was written on 2026-12-15, after the consolidation of [ADR 0345](../../adr/0345-catalog-and-overview.md).
- Technical choices: items 3, 6 and 7 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0300](0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md) item 6. Items 1 to 3 of this record move the section to the Settings page of the feed.
- Changes: [ADR 0345](../../adr/0345-catalog-and-overview.md) item 86. Items 4 to 7 of this record give the sequence of the row menu and add **Retire or Remove…**.
- Uses: [ADR 0300](0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md) items 1 to 5 and 7 to 25 for the content of the section. [ADR 0345](../../adr/0345-catalog-and-overview.md) items 87 to 89 for the sheets of the page actions. musicindex ADR 0085 R-CONFIRM-1 for a destructive item.
- Bar: opposite choice by mistake. Without this record, an agent keeps the section at the end of the feed page. The agent also keeps **Open** as the last item of the row menu.

## Context

Finding 172. To retire or remove a release or a page, the user scrolls through each field of the page to the section "Retire and remove". The menu **⋯** of a Catalog row has only the page actions and **Open**. The person page puts its section Delete on its tab Settings.

## Decision

### The Section

1. The section "Retire and remove" is the last section of the Settings page of a feed. This applies to a release, a podcast, a publisher page and a playlist.
2. The feed page does not show the section. Its last section is "Feed".
3. The content and the rules of the section do not change (ADR 0300 items 1 to 5 and 7 to 25). The tier of the section is `limits`, so it comes after the section "License". The person page uses the same tier for its section Delete.

### The Row Menu

4. The menu **⋯** of a Catalog row starts with **Open**.
5. The page actions of ADR 0345 item 86 follow **Open**, in the same sequence.
6. After a separator, the last item is **Retire or Remove…** in the destructive style.
7. **Retire or Remove…** opens the Settings page of the feed and scrolls to the section "Retire and remove". The focus goes to the heading of the section. The item does not retire or remove by itself, because the section gives the choices and the domain warning.

## Alternatives Considered

- Keep the section on the feed page and add only the row menu item. Not chosen by the operator: the long page stays.
- A menu item that opens the first sheet of the retirement. Not chosen by the operator: the user does not see the choices and the domain warning before the step.

## Consequences

- A feed page is shorter. The destructive section is on the page of the settings, as for a person.
- The row menu opens the section directly from Catalog.

## How This Decision Is Checked

Mechanical:

- A Node test: `pageSequence` of each feed type gives no section `retire`. `pageSequence('settings')` gives the section `retire` as the last section.
- A Node test: the row menu model gives **Open** first. A row with page actions gives them next. The last item is **Retire or Remove…** with the destructive style and a separator before it.
- A Node test: the action of **Retire or Remove…** gives the Settings page of the feed with the section `retire` as the target.

Visual, from agent screenshots at 1280 px in the dark and the light theme, and at 390 px:

- The Settings page of a release shows "Retire and remove" at its end.
- The open row menu shows **Open**, the separator and **Retire or Remove…** in the destructive style.
