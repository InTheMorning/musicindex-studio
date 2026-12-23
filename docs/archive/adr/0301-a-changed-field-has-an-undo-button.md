> Archived: superseded by [ADR 0375](../../adr/0375-undo-and-changed-fields.md) on 2026-12-23. ADR 0375 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0301: A Changed Field Has An Undo Button

- Status: Superseded by ADR 0375
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03. The operator selected the drawing B, the return arrow, for finding 71. The shared record is musicindex ADR 0113 (musicindex commit `4088199`). This record gives the places of Studio and the saved value of each place.
- Source: finding 71 of the [UI findings](../../reviews/2026-11-23-ui-findings.md).
- Technical choices: items 4 to 6, 9 and 10 are choices of the main session. The operator can change each of them.
- Bar: crosses modules: the core draft, the API, the editor, the person page and Settings. It also prevents an opposite choice by mistake. Without this record, an agent can put an Undo button on a list or an entry. There it removes a new entry or brings back a removed entry with no confirmation.
- Changes: [ADR 0280](0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) items 12, 13 and 15. The pencil of a changed field, entry, list and tab goes (items 1 to 8).
- Changes: [ADR 0277](0277-shell-and-navigation.md) item 80. A changed tab gives a count, not a pencil (item 7).
- Changes: [ADR 0116](../../adr/0116-the-page-of-a-person-has-save-and-discard.md) item 4. A control with a pending change also has the Undo button (item 9).
- Uses: musicindex ADR 0113 R-UNDO-1 to R-UNDO-3, musicindex ADR 0105 R-CHANGED-2 and R-CHANGED-3, [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md), [ADR 0227](0227-undo-and-redo.md) and [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) item 15.

## Context

A pencil after the name of a field marked a change that is not saved (ADR 0280 item 12). The head of a person also has a pencil that edits the nickname. One icon had two meanings (finding 71). The operator selected a return arrow, and musicindex ADR 0113 makes it the shared mark of a changed field: a round button that puts back the saved value.

Studio marks more places than a field: a new entry, a list with a removed entry, a closed entry with a changed field, and a tab. Studio also has three kinds of saved value: the hosted file of a feed draft, the saved person, and the saved settings.

## Decision

### A Field Of A Feed Draft

1. A field of the editor with a changed place (ADR 0280 item 12) shows the Undo button of musicindex ADR 0113 R-UNDO-1 after the field, in place of the pencil. The field keeps its tint and its edge (R-UNDO-3).
2. The saved value of a field of a feed draft is the value of the same place in the source of the draft (ADR 0280 item 12). The button puts that value back into the draft.
3. The core puts the value back (ADR 0065). The UI sends the place that `changed_places` gave, and the core changes only that place of the draft. A place that the source does not have is removed. The UI does not copy a value from one model to the other.
4. The put back is one edit of the draft, through the draft save. **Undo** of the bar removes it, and **Redo** gives it again (ADR 0227).
5. A field that holds a list of values, such as the roles of a credit, is one place.

### An Entry, A List And A Tab

6. A new entry, a list with a removed entry, and a closed entry with a changed field show the count of musicindex ADR 0113 R-UNDO-2 after the summary line or the heading, for example "Credits (2)". The accessible name is "Credits, 2 changes not saved". They have no Undo button. **Discard** and **Undo** of the bar stay the ways to put back an entry.
7. A tab of a page and of Settings with a changed field shows the count of R-UNDO-2, for example "General (2)". This changes ADR 0277 item 80.
8. The UI counts the changed places that the core gives (ADR 0280 item 14) for each tab, entry and list. It does not compare two models.

### The Person Page And Settings

9. A control of the person page with a pending change (ADR 0116 item 4) shows the Undo button. The saved value is the saved value of the person. The button puts back that value in the page, as **Discard** does for each control, and it sends no request.
10. A field of Settings with a pending change shows the Undo button. The saved value is the saved setting. The button sends no request.

### Other Marks

11. The pencil that edits a value, for example the nickname of a person, stays. A pencil now always means an edit.
12. The Catalog mark "Changes not written" of ADR 0259 item 15 marks the state of a feed, not a field. It does not change in this record. See open point 1.

## Invariants

- No feed rule in the UI (ADR 0065). The core puts back the value of a place and gives the changed places.
- No confirmation for the Undo button (R-UNDO-1 item 3). Each put back is an edit that **Undo** of the bar can remove.

## Mechanical Guards

- A Rust test and an API test: the put back of a changed field of a channel, of an item and of a live item gives the value of the source, changes no other place, and removes the place from `changed_places`. A place that the source does not have is removed.
- A Node test of the button model: the accessible name "Not saved. Undo", the description with the field label, and the focus target after the put back.
- A Node test of the counts of a tab, an entry and a list, with the accessible names of R-UNDO-2.
- A source test that no module renders the pencil as the mark of a change that is not saved.

## Visual Checks

- A release page with two changed fields in one tab: the tab "(2)", the two buttons, then one put back and the tab "(1)". In Light and in Dark, at 1280 px and at 390 px.
- A credit list with a new credit, and the count in its heading.
- The person page and Settings with a pending change and its button.

## Open Points

1. The Catalog mark "Changes not written" uses a pencil in the left panel (ADR 0259 item 15). A subsequent decision can give it a different icon, so that no pencil marks a state.

## Alternatives Considered

- An Undo button on an entry and on a list (item 6). Not chosen: it would delete a new entry or bring back a removed entry with one click and no confirmation.
- A put back in the UI from the source model (item 3). Not chosen: the UI has no copy of a feed rule (ADR 0065), and a place of the lossless tree can hold more than the value of the field.

## Consequences

- Each changed field has a second control in the Tab order.
- The core has a new draft operation and a new route.
