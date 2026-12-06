# Studio v1 Task 264: One Feed Check Row And A Sheet

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0275](../archive/adr/0275-a-page-has-one-feed-check-row-and-the-findings-open-in-a-sheet.md) items 1 to 21.
Source: [UI load pilot](../research/2026-11-29-ui-load-pilot/README.md), problem 1 and the section "Operator Choices Of Step 4".

Status: packets 264a and 264b are built. The visual checks passed.

- The rows have the same height at 1280 px and 390 px. `$edges()` gives no result, and the three sheets fit at 390 px and 761 px.
- `$load()` used the same data before and after. The release page has 37 controls and 104 hint words before and after. Its words went from 246 to 249.
- Artist X has 45 controls before and after. Its words went from 172 to 175.

- Technical choice (main session): before the first answer of the check, the first five rows of the release list show the mark "–" and no button. The title is then "Checking this release…". ADR 0275 item 18 gives no title for this condition. The list keeps its height.
- Technical choice (main session): the row model gives the mark as a word (`none`, `check` or `cross`) and the symbol ("–", "✓" or "×"). The CSS class of the mark is `checklist-mark {mark}`, as today.
- Technical choice (main session): one function `pressFinding` in `EditableFeed` (app.js) does the action of each finding button. The list and the sheet call it (ADR 0275 item 21).

## Goal

Build ADR 0275. No page has the tab **Issues**. A release shows its list of six rows at all times. Each other page shows one row "Feed check" above its tabs. **Show** opens the sheet "Feed Check: {title}", which holds the parts of the old tab.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Tab list | extend | crates/api/ui/shell.js | `pageTabs` (line 257) loses the tab `check` and the parameter `checkCount`. |
| Tab label | extend | crates/api/ui/feedcheck.js | `tabLabel` (line 276) and `CHECK_LEAD` (line 9) are deleted. |
| Finding rows | extend | crates/api/ui/feedcheck.js | `checkRows` (line 333) gets the option `{ release }`. With `release: true` it leaves out the kinds of the release list. |
| Finding count | extend | crates/api/ui/feedcheck.js | `checkCount` (line 281) gets the same option `{ release }`. |
| Release list | extend | crates/api/ui/feedcheck.js | `releaseChecklist` (line 291) gives six rows at all times. |
| Not read rows | extend | crates/api/ui/feedcheck.js | `unreadableRows` (line 390) gives the level "Not read". |
| Sheet texts | extend | crates/api/ui/feedcheck.js | `checkTexts` (line 408) has no `lead`. `none` reads the finding rows and the "Not read" rows. |
| Row model | new | crates/api/ui/feedcheck.js | Searched feedcheck.js, shell.js and app.js: no model for a row with a mark, a text and a button condition. Add `feedCheckRow(check, { failed, release })`. |
| Feed check hook | extend | crates/api/ui/app.js | `useFeedCheck` (line 2418) gets `failed`: true when the first load or the first read fails and no answer exists. |
| Finding actions | extend | crates/api/ui/app.js | `openFinding` (line 2648) becomes `pressFinding(row)`. It takes the actions of `press` in `CheckPage` (editor.js line 5832): repair, language, write-page and the open actions. |
| Check page | extend | crates/api/ui/editor.js | `CheckPage` (line 5780) becomes `FeedCheckSheet`, a `dialog class="sheet"`. Its two inner sheets (show-copy, show-ways) replace it. |
| Release list render | extend | crates/api/ui/app.js | The checklist render (line 2727) shows at all times and gets the sixth row. |
| List style | extend | crates/api/ui/styles.css | `.release-checklist li` (line 1708): `min-height: var(--target)` in place of 36px. |
| Sheet list | extend | tools/sheets.json | The entries "Check: A Copy Pays Other People" (line 1028) and "Check: Music Index Has Another Address" (line 1049) open through **Show**. A new entry "Feed Check" opens the sheet. |
| Check UI tests | extend | crates/api/ui-tests/feedcheck.test.mjs | Tests at lines 18 to 35, 79 to 83, 138 to 144, 318 to 322 and 326 to 336 change. |
| Shell UI tests | extend | crates/api/ui-tests/shell.test.mjs | Tests at lines 456 to 470 change. |

## Constraints

- No feed rule in the UI (ADR 0065). The rows come from the findings of the core. The mark "–" of the audio row reads only the finding `no_tracks` (ADR 0275 item 20).
- Remove, hide or combine. Add no hint.
- Do not change the People check page: `CheckPage` in peoplepages.js (line 1492), the view `check` at app.js line 4820 and shell.js lines 300 and 1430.
- Do not copy `CheckPage`, `checkRows` or `openFinding`. Extend or move them.
- The release kinds are `no_tracks`, `no_cover`, `no_audio_file`, `no_recipient` and `no_artist_page`. Keep them in one constant of feedcheck.js.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites ADR 0275.
- A test message names the owner and the fix, for example: `ADR 0275 item 1: pageTabs must give no tab check. Remove the tab from the lists in shell.js.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy. `node --check` on the `.js` file does not find template errors.
- Do not commit. Leave the change in the working tree and report it.

## Packets

### 264a: The Models And Their Tests (items 1, 4, 6, 8, 9, 15 to 18, 20)

- `pageTabs(feed, view)`: no tab `check` in the three lists. Delete `tabLabel`, `CHECK_LEAD` and their imports.
- `RELEASE_KINDS`: the five kinds.
- `checkRows(check, { release = false } = {})` and `checkCount(check, { release = false } = {})`: with `release`, leave out the findings of `RELEASE_KINDS`.
- `unreadableRows`: level `'Not read'`.
- `checkTexts(check, { grant, release })`: no `lead`. `none` is `CHECK_NONE` only when the answer exists, `checkRows(check, { release })` is empty and `unreadableRows(check)` is empty.
- `feedCheckRow(check, { failed = false, release = false } = {})` gives `{ mark, symbol, text, show }`:
  - No answer and not failed: `none`, "–", "Checking…", `show` false.
  - No answer and failed: `none`, "–", "Not checked", `show` true.
  - Count 0: `check`, "✓", "No problem", `show` true.
  - Count 1: `cross`, "×", "1 finding". Count n: "{n} findings". `show` true.
  - The count is `checkCount(check, { release })`. An unreadable address does not count.
- `releaseChecklist(check, { failed = false } = {})` gives `{ title, rows, feed }` at all times:
  - `rows`: the five rows in the sequence of ADR 0275 item 16. Each row has `label`, `mark`, `symbol` and `open` (the row of `checkRows` for its finding, or null).
  - Before the answer: each row has `none`, "–" and no `open`. The title is "Checking this release…".
  - With the finding `no_tracks`, the row "Audio file of each track" has `none`, "–" and no `open`.
  - The row "Artist page" keeps the `open` row of `checkRows`. Its `button` is **Make It the Artist Link** when the finding has that repair, else **Link a Page**.
  - The title counts the rows with `cross`: "This release needs 1 thing", "This release needs {n} things", or "This release has each thing it needs." with no cross.
  - `feed`: `feedCheckRow(check, { failed, release: true })`.
- Tests in feedcheck.test.mjs and shell.test.mjs: each item of the section "How This Decision Is Checked" of ADR 0275 that names a model. Delete the test of `tabLabel`. Keep the test "read-only index findings keep their two sheet actions".

### 264b: The Page, The Sheet And The Sheet List (items 2, 3, 5, 7, 10 to 14, 19, 21)

- `useFeedCheck`: add `failed`. `load()` and `readAgain()` set it to true on an error when `check` is null, and set it to false at each answer. Reset it at a change of `feedId`.
- `EditableFeed` in app.js:
  - `const release = !isPublisher(feed) && !isPlaylist(feed)`.
  - A release shows `releaseChecklist(check.check, { failed: check.failed })` at all times, with six `li` rows. The sixth row is "Feed check" with the text of `checklist.feed` after " · " in a muted span, and **Show** when `show` is true.
  - Each other feed shows one `section class="release-checklist"` with one `li` from `feedCheckRow(check.check, { failed: check.failed })`. It has no `h2`. It is in the `feed-head`, after the notices, before `PageTabs`.
  - The mark span has `role="img"` and an `aria-label`: "Done", "Not done" or "Not checked yet".
  - `pressFinding(row)` takes each action of `press` and `openFinding`. A repair calls `check.repair(row)` and keeps the sheet open. `open-language`, `open-pages` and each of `OPEN_ACTIONS` close the sheet first. `write-page` closes the sheet, then opens the page and Review, as `press` does.
  - State `checkOpen`. **Show** sets it. When `view.page === 'check'`, replace the view with the first tab (`page: 'album'`) and set `checkOpen`.
  - `PageTabs` gets no `checkCount`.
- `FeedCheckSheet({ feed, model, check, release, onPress, onClose })` in editor.js, from `CheckPage`:
  - A `dialog class="sheet"` that opens with `showModal()`. Header "Feed Check: {title}" and the close button ✕.
  - When it opens: `check.readAgain()` and the read of the grants, as `CheckPage` does now.
  - Body in this sequence: the read-only text or the grant notice, the error notices, the reading text or the none text, one `group host-ops` with `checkRows(answer, { release })` and then `unreadableRows(answer)`, then the index line.
  - Footer: **Close**, then **Check Again**. During a read, **Check Again** shows "Checking…" and is disabled.
  - **Show What to Do** and **Show the Ways** put their sheet in place of this sheet. That sheet has **‹ Feed Check** at the left of its footer, which shows the sheet "Feed Check" again. **Close** and ✕ close the two sheets.
  - Delete the branch `page === 'check'` in `AlbumEditor` and the props that only it used.
- styles.css: `.release-checklist li { min-height: var(--target); }`. The row has the same height with no button.
- tools/sheets.json: the two existing entries open the sheet with **Show** on the page "Album 2", then the button of the finding. Add the entry "Feed Check" with `data` `findings`. Set `source` to `editor.js FeedCheckSheet`.

## Checks

Mechanical:

- `tools/gate.sh` passes.
- The tests of packet 264a pass.

Visual (main session, `tools/drive-ui.mjs` with the walk data and the data `findings`):

- The release list at 1280 px and 390 px: with findings, with no finding, and before the answer. Each row has the same height.
- The row "Feed check" on an artist page and a playlist, at 1280 px and 390 px, in each condition that the data gives.
- The sheet "Feed Check" and the sheets of **Show What to Do** and **Show the Ways**, with the step `sheets` at 390 px and 761 px.
- `$edges()` on the release page and on an artist page.
- `$load()` on the release page and on an artist page, before and after.
