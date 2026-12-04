> Archived: superseded by [ADR 0302](../../adr/0302-feed-check.md) on 2026-12-04. ADR 0302 restates each live rule of this ADR. Its item map gives the new item of each item.

# ADR 0275: A Page Has One Feed Check Row, And The Findings Open In A Sheet

- Status: Superseded by ADR 0302
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29 by the operator, from the mockups `.studio-dev/mockup-ui-load/site/index.html` (problem 1) and `.studio-dev/mockup-ui-load/site/step4.html` (Step 4). The operator selected one list of fixed rows above the tabs, with no tab "Issues" and no section that moves. The page of an artist, a label or a playlist has only the last row, and **Show** opens a sheet.
- Technical choices: the main session selected items 4, 7, 10, 11, 13, 16 and 17. The operator did not receive them as questions.
- Bar: crosses modules (the shell, the release page, the publisher pages, the feed check model and the sheets), and an agent can make the opposite choice by mistake. Without this record, an agent can add the tab back, or add a row that shows only when a finding exists.
- Changes: [ADR 0273](0273-feed-check-and-issues.md) items 9, 18 to 24, 31, 34 and 47 to 51. The tab **Issues** is removed. The findings show in one row and in the sheet "Feed Check".
- Changes: [ADR 0239](0239-the-panel-holds-the-content-and-the-page-has-tabs.md) item 2. The tab sequences have no tab Check (item 1).
- Changes: [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) item 18. The finding of a release shows in the row "Artist page", and the finding of each other feed shows in the sheet "Feed Check" (items 8 and 16).
- Changes: [ADR 0228](../../adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) item 13. The tab label "Issues ({n})" is deleted (item 1).
- Changes: [ADR 0234](../../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 5 and [ADR 0249](../../adr/0249-studio-strongly-discourages-a-feed-guid-change.md) item 6. Each of these findings shows in the sheet "Feed Check", not on the tab **Issues** (item 8).
- Changes: [ADR 0271](../../adr/0271-a-page-link-in-review.md) item 8. On a release, the row "Artist page" gives the finding with one button (item 16). On each other feed, the sheet "Feed Check" gives the finding with its lines and its buttons.
- Uses: [ADR 0277](../../adr/0277-shell-and-navigation.md) items 55 to 60 for the three levels. [ADR 0037](../../adr/0037-button-roles.md) for the button roles. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) for the feed rules in the core. [ADR 0214](../../adr/0214-each-sheet-fits-the-window-and-the-walk-opens-it.md) for the fit of a sheet. [ADR 0258](../../adr/0258-the-shell-and-the-editor-pages.md) for the shell and the tabs.
- Source: [UI load pilot](../../research/2026-11-29-ui-load-pilot/README.md), problem 1 and the sections "Operator Choices Of 2026-11-29" and "Operator Choices Of Step 4".

## Context

- The page of a release showed two counts of problems: "This release needs 3 things" above the tabs, and "Issues (4)" in the tabs. The tab listed the same three findings again, with one more.
- The checklist showed a check mark for "Audio file of each track" when the release had no track.
- The checklist showed only when a finding existed. Each change of the count moved each section below it up or down.
- The tab **Issues** also held the lead text of ADR 0273 item 21, the line of the index, **Check Again** and the section "Not read". It also opened the sheets of **Show What to Do** and **Show the Ways**. The pilot measured 42 to 46 % hint words on the person and release pages. The rule for the fixes of the pilot is to remove, hide or combine, and to add no hint.
- The page of an artist, a label or a playlist has no checklist. Its only place for findings was the tab **Issues**.

## Decision

### No Tab Issues

1. The page of each feed that the editor opens has no tab **Issues**. The tab label "Issues ({n})" is deleted. The other tabs and their sequence do not change.
2. No finding gives a mark outside the rows of items 3 and 16 and the sheet of item 7. The left panel, Overview and the other two apps of the suite need no change. This replaces ADR 0273 item 31. The warning mark of a recipient row (ADR 0273 item 52) stays.

### The Row Feed Check

3. The page of each feed that the editor opens, other than a release, shows one row "Feed check" under its header and above its tabs. These are a publisher feed of each role (an artist, a label, a publisher or a curator) and a playlist. The row shows at all times. At a narrow width, it is above the button "‹ Catalog" and the menu of the tabs.
4. The row has four conditions:
   - Before the first answer of the check: the mark "–" and the text "Checking…". The row has no button.
   - When the first check fails: the mark "–" and the text "Not checked". The row has the button **Show**, and the sheet shows the error and **Check Again**.
   - With no finding: the mark "✓" and the text "No problem". The row has the button **Show**.
   - With one finding or more: the mark "×" and the text "1 finding" or "{n} findings". The row has the button **Show**.
5. The row has the same height in each condition, also with no button. A change of the count moves no section.
6. The count of the row is the count of ADR 0273 item 20. An address that a read did not reach does not count. On a release page, item 17 gives the count.

### The Sheet Feed Check

7. **Show** opens the sheet "Feed Check: {title}". The reads of ADR 0273 items 18 and 24 run when the sheet opens and when the user selects **Check Again**. They do not run when the page opens. Thus "the check opens" in ADR 0273 means that this sheet opens.
8. The sheet shows these parts in this sequence:
   - The text of a read-only feed or of a show grant (ADR 0273 item 22).
   - The findings, in the sequence of ADR 0273 item 9, with the level, the title, the reason and the buttons of each finding.
   - Each address that a read did not reach, as one row with the level label "Not read". The reason of the row is "Studio could not read this address." These rows come after the findings. The section "Not read" is removed.
   - The line of the index (ADR 0273 item 34), under the rows.
   - With no row: "Studio found no problem in this feed." Before the first answer: "Studio is reading the addresses of this feed."
9. The lead text of ADR 0273 item 21 is deleted.
10. The footer of the sheet has **Close** and **Check Again**. During a read, **Check Again** shows "Checking…" and is disabled.
11. A repair keeps the sheet open, and the rows change with the answer. A button that opens a field, a tab or a sheet of the page closes the sheet first: **Open the Track**, **Add Tracks**, **Add a Cover**, **Add a Recipient**, **Link a Page** and **Select a Language**. **Write {page}…** of ADR 0234 item 5 closes the sheet, and then opens the page and Review.
12. **Show What to Do** and **Show the Ways** open their sheets in place of the sheet "Feed Check". The texts of ADR 0273 items 29, 32 and 33 do not change.
13. The sheet of item 12 has the button **‹ Feed Check** at the left of its footer. It opens the sheet "Feed Check" again. **Close** closes the two sheets.
14. Each sheet of items 7 and 12 fits the window at 390 px and at 761 px, and it is in `tools/sheets.json` (ADR 0214).

### The Release List

15. The page of a release shows its list under its header and above its tabs at all times. This replaces the rule of ADR 0273 item 47 that the checklist does not show with no finding.
16. The list has six rows in this sequence: "Tracks", "Cover image", "Audio file of each track", "Payment recipient", "Artist page" and "Feed check". The first five rows keep the marks and the buttons of ADR 0273 item 48, with two changes:
   - While the draft has the finding `no_tracks`, the row "Audio file of each track" shows the mark "–" and has no button.
   - When the finding `no_artist_page` has a link with no role (ADR 0271 item 8), the button of the row "Artist page" is **Make It the Artist Link**. Else it is **Link a Page**. The lines of ADR 0271 item 8 do not show in the row. The refusal panel of Review gives them before a write (ADR 0271 items 1 to 6).
17. The row "Feed check" of a release has the conditions of item 4. Its count and its sheet give only the findings that the first five rows do not give. A finding of `no_tracks`, `no_cover`, `no_audio_file`, `no_recipient` or `no_artist_page` shows only in its row. This replaces ADR 0273 item 51.
18. The title counts the first five rows with the mark "×": "This release needs {n} things" or "This release needs 1 thing". With no such row, the title is "This release has each thing it needs." The row "Feed check" does not count in the title.
19. Each row of the list has the same height, also with no button. The list keeps its height in each condition.
20. The rows come from the findings of the check, as ADR 0273 item 49 gives. The mark "–" of item 16 reads only the finding `no_tracks`. The UI calculates no feed condition.
21. **Link a Page** in the list and in the sheet do the same action through one function. This replaces ADR 0273 item 50.

## Alternatives Considered

- Keep the tab **Issues** with no count (problem 1, option B). Not chosen: the page keeps two places for one finding.
- A list that shows only when a finding exists, with a fold "{n} more" after five rows (problem 1, option A of the first mockup). Not chosen: each change of the count moves the sections below the list.
- Two buttons in the row "Artist page", as on the tab **Issues**. Not chosen: at 390 px the row then has two lines, and the list changes its height.
- A fixed list for each kind of page, for example "Feed address", "Music Index" and "Feed check" on an artist page (Step 4, option B). Not chosen: three or four rows on each page at all times add more to read than the tab removes.
- The old page of the tab, opened by **Show**, with the button "‹ {title}" (Step 4, option B). Not chosen: a sheet keeps the user on the page.
- Reads of the network when the page opens. Not chosen: each visit of a page then sends requests to the index and to each file host. ADR 0273 item 36 limits the requests to the index.

## Consequences

- `pageTabs` in `crates/api/ui/shell.js` gives no tab `check`. `tabLabel` and its test are deleted. A route to the page `check` opens the first tab of the page with the sheet "Feed Check" open.
- `CheckPage` in `crates/api/ui/editor.js` becomes the body of the sheet. `releaseChecklist` in `crates/api/ui/feedcheck.js` gives six rows at all times.
- AGENTS.md names this ADR for the release list, with ADR 0273.
- The human gates of ADR 0273 stay open. **Copy the Report** is now in the sheet of item 12.

## How This Decision Is Checked

Mechanical. The task of this ADR adds these UI tests in `crates/api/ui-tests/`:

- `pageTabs` gives no tab `check` for a release, an artist page, a label page or a playlist (item 1).
- The model of the row gives the four conditions of item 4. An address that a read did not reach does not change the count (item 6).
- `releaseChecklist` gives six rows with no finding, gives "–" for the audio row with `no_tracks`, gives the two titles of item 18, and keeps each finding of the five kinds out of the row "Feed check" (items 15 to 18).
- `releaseChecklist` gives **Make It the Artist Link** for `no_artist_page` with a link with no role, and **Link a Page** without one (item 16).
- The model of the sheet gives the parts of item 8 in their sequence, with no lead text (items 8 and 9).
- The existing test "read-only index findings keep their two sheet actions" stays (item 12).

Visual. These checks need a screenshot, because CI has no browser:

- The row and the list at 1280 px and at 390 px, in each condition of item 4. The height of the row is the same in each condition (items 5 and 19).
- The sheet "Feed Check" and the sheet of **Show What to Do**, with the sheet check of `tools/drive-ui.mjs` at 390 px and at 761 px (item 14).
- `$edges()` on each changed page, and `$load()` on the release page and on an artist page before and after the change.

Human: no new human check.
