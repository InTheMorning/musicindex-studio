# Studio v1 Task 345: "Retire And Remove" In Settings, And The Row Menu

Source: finding 172 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0349](../adr/0349-retire-and-remove-is-the-last-section-of-settings-and-the-row-menu-opens-it.md) items 1 to 7.

Priority: after task 342, because both tasks change `crates/api/ui/app.js`. Do not run it at the same time as another task that changes `app.js` or `editor.js`.

Status: built. All checks passed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page sequence | extend | crates/api/ui/pages.js | `pageSequence` gives the sections. Remove `retire` from `album`, `podcast`, `publisher` and `playlist`, and add it to `settings` in the tier `limits`. |
| Retire section | reuse | crates/api/ui/editor.js | `RetireAndRemove` near line 3082. Do not change its content. |
| Feed Settings page | extend | crates/api/ui/editor.js | `SettingsPage` near line 3808 renders `pageSequence('settings')`. Give it the props that `RetireAndRemove` needs. Its call is near line 6567. |
| Row menu | extend | crates/api/ui/app.js | `rowMenu` near line 4458 and its `onSelect` near line 4490. |
| Menu control | reuse | crates/api/ui/menu.js | `MenuControl` items take `separatorBefore` and `destructive`. |
| Page actions | reuse | crates/api/ui/movepages.js | `pageActions`. Do not change its result. |
| Open a page and focus a field | reuse | crates/api/ui/app.js | The `open-language` action near line 3075: `go({ name: 'feed', id, page: 'settings' })` and then a retry that finds an element by its ID. |

## Rules

1. Read `AGENTS.md`, ADR 0349, ADR 0300 items 1 to 25 and ADR 0345 item 86.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. In `pages.js`, remove `{ id: 'retire', tier: 'setup' }` from the sections of `album`, `podcast`, `publisher` and `playlist`. Add `{ id: 'retire', tier: 'limits' }` as the last section of `settings`.
2. In `editor.js`, remove the `retire` entries of the feed page section maps (near lines 3929, 3951, 4065 and 5440). Add a `retire` entry to the section map of the feed `SettingsPage`, with `RetireAndRemove`. Pass `feed`, `draft`, `onRemoved` and `onListChanged` from the call near line 6567.
3. Give the heading of the section the ID `section-retire` and `tabIndex="-1"`. The code then can move the focus to it.
4. In `movepages.js`, add a model function `catalogRowMenu(page, feeds)`. It gives **Open** first, then the items of `pageActions(page, feeds)`, then **Retire or Remove…** with `id: 'retire'`, `destructive: true` and `separatorBefore: true`.
5. In `app.js`, use `catalogRowMenu` for `rowMenu`. In `onSelect`, **Open** opens the row as now. The item `retire` calls `go({ name: 'feed', id, page: 'settings' })`, then scrolls to `section-retire` and moves the focus to it. Use the retry pattern of `open-language`.
6. Change each comment that cites the old place of the section or ADR 0254 item 23 for the row menu sequence. Cite ADR 0349.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A Node test in `pages.test.mjs`: `pageSequence` of `album`, `podcast`, `publisher` and `playlist` gives no section `retire`. `pageSequence('settings')` gives `retire` as the last section, in the tier `limits`.
- A Node test in `movepages.test.mjs`: `catalogRowMenu` gives **Open** first. For an artist with no label it gives **Sign to a label…** and the publisher item next. The last item is **Retire or Remove…** with `destructive: true` and `separatorBefore: true`.
- A Node test: `catalogRowMenu` of a publisher page gives **Open** and **Retire or Remove…** only.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The Settings page of a release shows "Retire and remove" at its end. The release page ends with the section "Feed".
- The open row menu shows **Open**, the page actions, the separator and **Retire or Remove…** in the destructive style.
- **Retire or Remove…** opens the Settings page at the section, with the focus on its heading.

## Implementation Record

- The four feed pages end with Feed. Settings ends with Retire and remove in the tier `limits`.
- Settings uses `RetireAndRemove` with the existing feed, draft and callbacks. The heading has `section-retire` and accepts focus.
- `catalogRowMenu` gives Open, the existing page actions, then the destructive retirement item with a separator.
- The retirement item opens Settings. The existing retry pattern scrolls to the heading and sets its focus.
- Node tests check the section sequence, menu sequence and focus retry. All 1,360 UI tests passed.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.
- Headless Chromium checks passed in the dark and light themes at 1280 px and 390 px with `tools/drive-ui.mjs`.
- The checks covered the release sections, Settings, the row menu, scrolling and heading focus.
- Fit checks at 390 px and 761 px found no defects. Chromium reported no console errors.
- The first gate run stopped with signal 15. No test error appeared in its output. The second `bash tools/gate.sh` run passed.
- The shared STE checker found no defects in the added prose. Existing findings in unchanged task text remain.
- Open: the visual checks come only from the report of the delegate. The main session ran the gate, and it passed.

Main session check on 2026-12-16: the screenshots agree with the visual criteria. They use the dark theme at 1280 px and the light theme at 390 px. `$edges()` gave `[]`.

- The release page ends with the section "Feed". The Settings page ends with "Retire and remove".
- The row menu shows **Retire or Remove…** after a separator in the destructive style.
- After that item, the focus is on `<h2 id="section-retire" tabindex="-1">`.
