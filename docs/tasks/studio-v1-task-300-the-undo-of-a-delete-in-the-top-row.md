# Studio v1 Task 300: The Undo Of A Delete In The Top Row

Decision: [ADR 0320](../adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md), The Undo Of A Delete Is In The Top Row Of The Bar. UI finding 126 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done on 2026-12-05, with the screenshot visual check of the main session. The visual gate for the operator is open.

## Work

### The Model (ADR 0320 items 2, 7 and 9)

1. `crates/api/ui/undonotice.js`, `makeDeleteUndo`: add a flag `lineSeen`. `record` sets it to `false`. Add the action `leaveLine()`. It sets `lineSeen` to `true` and calls `changed()`.
2. The model gets the field `line`. It is the error text when `error` is true. Else it is `''` when `lineSeen` is true, and `text` when `lineSeen` is false. The field `text` does not change, because the wide bar uses it (item 11).
3. Add `leaveLine` to `DELETE_UNDO_ACTIONS`. Update the comments to cite ADR 0320 in place of ADR 0228 items 3 to 5.

### The Bar And The Line (ADR 0320 items 1 to 9)

4. `crates/api/ui/editor.js`, `UndoButtons`: add a prop `hideRedo` (default `false`). When it is `true` and `canRedo` is false, the button **Redo** does not render.
5. `crates/api/ui/editor.js`, `DeleteUndoBar`: the wrapper gets the class `bar-undo`, not `draft-toolbar`. It passes `hideRedo=${true}` to `UndoButtons`. The status span keeps its text from `model.text`, and it gets the class `bar-undo-status`.
6. `crates/api/ui/editor.js`: add `export function DeleteUndoLine()`. It reads `useDeleteUndo()`. When `model.line` is not empty, it renders `<p class="delete-undo-line" role="status">` with the text, and the class `error` when `model.error` is true. When the component unmounts after it showed a text, it calls `leaveLine()`. Use a `useEffect` with an empty dependency list and a ref for the shown state.
7. Put `DeleteUndoLine` as the first child of the content, below the `Bar`:
   - `crates/api/ui/peoplepages.js`, the People page (line 271): first in `<section class="section">`.
   - `crates/api/ui/app.js`, `GroupPage`: first in `<section class="releases">`, before `.releases-head`.
   - `crates/api/ui/app.js`, `OverviewPage`: first in `<section class="releases overview">`.
8. `crates/api/ui/app.js`, the Catalog undo buttons in `GroupPage`, `OverviewPage` and `ChangeSetPage`: pass `hideRedo=${true}` (ADR 0320 item 4).
9. `crates/api/ui/styles.css`:
   - `.bar > .bar-undo` is a flex row with the gap of `.draft-toolbar`, with `flex: none`, at each width. At 760 px or less, it stays in the top row of the bar. It does not get `flex-basis: 100%`.
   - At 760 px or less, `.bar-undo-status` has `display: none`.
   - At a width larger than 760 px, `.delete-undo-line` has `display: none`.
   - `.delete-undo-line` uses the tokens of the other status lines of the page, with the error colour for `.error`. Find a status line style in `styles.css` and reuse its tokens. Do not add a new colour.
   - At 390 px, the top row of the bar fits: Back, the home button, the title button and **Undo**. The title gets the free width and cuts with "…".

### Tests And Records

10. `crates/api/ui-tests/undonotice.test.mjs`: tests of mechanical 1 and 2.
11. `crates/api/ui-tests/undohistory.test.mjs` or a source test: mechanical 3.
12. A source test file of your choice in `crates/api/ui-tests/`: mechanical 4.
13. Each failure message names ADR 0320 and its item, and gives the fix, for example: "ADR 0320 item 6: the People page puts DeleteUndoLine first in its content. Add it before the first row of the section."

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Delete undo model | extend | crates/api/ui/undonotice.js | `makeDeleteUndo` gets `line` and `leaveLine`. |
| Undo buttons | extend | crates/api/ui/editor.js | `UndoButtons` gets the prop `hideRedo`. |
| Delete undo bar | extend | crates/api/ui/editor.js | `DeleteUndoBar` stays in the top row. |
| Delete undo line | extend | crates/api/ui/editor.js | `DeleteUndoLine` reads the same model as `DeleteUndoBar`, next to it. |
| Catalog undo model | reuse | crates/api/ui/undohistory.js | `catalogUndoButtons` already gives `canRedo: false`. |
| Bar | reuse | crates/api/ui/app.js | `Bar` keeps its children in one place at each width. |
| Styles | extend | crates/api/ui/styles.css | New rules for `.bar-undo`, `.bar-undo-status` and `.delete-undo-line`. |

## Acceptance Criteria

Mechanical:

1. `makeDeleteUndo`: after `record`, `model().line` is the status text. After `leaveLine()`, `line` is `''`, and `text` and `canUndo` do not change. After a second `record`, `line` is the new text again.
2. `makeDeleteUndo`: after an undo that fails, `line` is the error text, and it stays after `leaveLine()`. After a successful undo, `canRedo` is true.
3. A source test of `editor.js`: `DeleteUndoBar` passes `hideRedo` to `UndoButtons` and has no class `draft-toolbar`. Each Catalog `UndoButtons` in `app.js` passes `hideRedo`.
4. A source test: the People page, `GroupPage` and `OverviewPage` each render `DeleteUndoLine` before their first content row.
5. The Node tests pass, and `tools/gate.sh` passes.
6. A browser walk at 390 px with touch: after **Discard the Release…** or Remove from Collection, the list page has one bar row with **Undo** and no **Redo**. The first line of the content is "{title} is removed from your collection." After the walk opens a different page and goes back, the line is absent, and **Undo** is present. After **Undo**, **Redo** shows in the top row. The fit check gives no finding.
7. The same walk at 1280 px: the bar has **Undo** and the status text, and no **Redo** before an **Undo**. `.delete-undo-line` is not visible.

Visual, by the main session:

1. At 390 px, in Dark and in Light: the list page after the delete has one bar row, and the status line is the first line of the content.
2. At 390 px: after **Undo**, the top row has **Undo** and **Redo**, and the title cuts with "…" when it is long.

Visual, by the operator. This gate is open:

1. On the iPhone, after a deployment: discard a release that was never written. The list page shows **Undo** in the top row and the status line on the page. Open a different page and go back. Only **Undo** shows. Touch **Undo**. The release comes back.

## Result

- `makeDeleteUndo` gives `line` and `leaveLine`. `DeleteUndoBar` has the class `bar-undo` and hides **Redo** until an undo. `DeleteUndoLine` is first in the content of People, Overview and each list page of the Catalog. The Catalog undo buttons hide **Redo**.
- Mechanical 1 to 4: the Node tests pass, 1238 tests, 0 failures.
- Mechanical 5: `tools/gate.sh` passes.
- Mechanical 6, walk `.studio-dev/task-300/steps.json` at 390 px with touch, after Remove from Collection of the playlist: the bar has one row (0 to 57 px), and **Undo** is in it (330 to 374 px, 6 to 50 px). **Redo** is absent. The first line of the content is "Night Picks is removed from your collection." After the walk opened a release and went back, the line was absent, and **Undo** was present. After **Undo**, **Redo** shows in the top row (330 to 374 px). The fit check gave no finding at 390 px and 761 px. The console had no errors.
- Mechanical 7: at 1280 px, the bar has **Undo** and the status text, and no **Redo** before the undo. `.delete-undo-line` has `display: none`.
- Visual, by the main session: met for checks 1 and 2, in Dark and in Light. A second walk set a long text on the title button at 390 px. The title button cuts with "…" (128 to 251 px), and **Undo** (263 to 307 px) and **Redo** stay in the top row. The scroll width of the page is 390 px, and the fit check gave no finding.

## Rules For A Delegate

- Write prose and code comments under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it.
- Syntax check of a UI file: copy it to `$TMPDIR/x.mjs`, then run `tools/node --check $TMPDIR/x.mjs`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs` and `tools/gate.sh`. Report each result.
- Do not do the browser walk or the visual checks. The main session does them.
- Do not make a decision that ADR 0320 does not give. Stop and report the question.
