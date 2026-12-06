# Studio v1 Task 297: Secondary Feed Buttons Are Icons In The Narrow Layout

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0317](../adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md). Source: finding 122 of [the UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done. The ChatGPT run built changes 1, 2 and 4 to 6. The main session built change 3 and the tests of change 7 after the amendment of ADR 0317, and did the visual checks in the harness (`.studio-dev/task-297/`).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Icon set | extend | crates/api/ui/app.js | `ICONS` gets the Lucide icon `history`. `Icon` draws it. |
| Page menu | extend | crates/api/ui/movepages.js | `pageActions` stays. A new function `headMenuItems` adds "Refresh" after the page actions. `MenuControl` in crates/api/ui/menu.js shows it. |
| Two forms of one button | extend | crates/api/ui/styles.css | The pattern of `.row-menu-icon` and `.row-menu-text`: the narrow media query shows the icon and hides the text. |
| Feed bar | extend | crates/api/ui/editor.js | `DraftToolbar` gives **Versions** its two forms and the status class of item 5. |
| Toolbar status | extend | crates/api/ui/shell.js | `toolbarStatus` stays. A new small function selects if the narrow bar hides the status. |

## Changes

1. `app.js`, `ICONS`: add `history` with the Lucide paths of the 24 px grid: `<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" /><path d="M12 7v5l4 2" />`
2. `editor.js`, `DraftToolbar`: the button **Versions** gets `aria-label="Versions"`, `title="Versions"`, the class `icon-text-button`, a span `.button-icon` with the icon `history`, and a span `.button-text` with "Versions". Give `editor.js` the `Icon` component with the procedure that its other icons use. Do not import the shell into a module that must not import it.
3. `movepages.js`: export `headMenuItems(actions, { canRefresh, busy })`. When `canRefresh` is true, it adds the item `refresh` ("Refresh", or "Refreshing…" and disabled while `busy`) as the last item, after a separator when `actions` is not empty. `app.js`, `EditableFeed`: remove the button **Read Again** of the page head. Build the menu with `headMenuItems` for each feed, with `canRefresh` from the old condition of **Read Again**. Show **⋯** when the menu has items. The item `refresh` calls `refresh()`. `menu.js`: an item with `disabled: true` gives a disabled button. Do not change the button **Read Again** of a page that is not an editable feed.
4. `styles.css`: `.button-icon { display: none; }`. In the narrow media query (`@media (max-width: 760px)`, the block with `.bar { flex-wrap: wrap; … }`): `.icon-text-button` is a round icon button of `var(--target)` with no padding (the same values as `.row-menu` in the narrow block); `.icon-text-button .button-icon { display: block; }`; `.icon-text-button .button-text { display: none; }`; `.bar .draft-status.in-head:not(.error) { display: none; }`.
5. `shell.js`: export `statusInHead(status, headText)`. It gives true when `headText` is a string, `status.error` is not true, and `status.text === headText`.
6. `editor.js`, `DraftToolbar`: a new prop `headStatus` (string or null). Add the class `in-head` to the draft status when `statusInHead(status, headStatus)`. `app.js`, `EditableFeed`: pass `headStatus=${publisher ? draftLabel(feed) : null}` to `DraftToolbar`.
7. Tests in `crates/api/ui-tests/`: the guards of ADR 0317 "Mechanical Guards". A source test finds `aria-label="Versions"`, `title="Versions"` and `name="history"` in `DraftToolbar`. A unit test of `headMenuItems` for the items of change 3. A source test finds no **Read Again** in the page head of `EditableFeed`. A unit test of `statusInHead`: true for the same text with no error; false for an error, for a different text and for `null`. Name ADR 0317 in each failure message.

Do not change **Review**, the undo buttons or the wide layout of **Versions**.

## Acceptance Criteria

Mechanical:

1. `tools/node --test crates/api/ui-tests/*.test.mjs` passes.
2. `statusInHead` gives the results of change 5, and `headMenuItems` gives the items of change 3.
3. The source tests of change 7 pass.

Visual (the main session does these with the harness):

1. An artist page at 390 px: **Versions** is a round icon button, **Review** has its text, the bar has no draft status, and the page head has no **Read Again**. **⋯** opens inside the window and ends with "Refresh". Dark and Light.
2. The same page at 1280 px: **Versions** has its text.

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.
