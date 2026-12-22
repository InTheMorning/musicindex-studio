# Studio v1 Task 368: The Page Head At Phone Width

Source: [finding 206](../reviews/2026-11-23-ui-findings.md), parts 206a to 206d, with the operator choice of 2026-12-22 (drawings A, T1, F1 and C1). Read the finding first.

Decision:

- [ADR 0305](../adr/0305-shell-and-navigation.md) item 50.
- [ADR 0157](../adr/0157-the-page-tabs-are-a-segmented-control.md) item 3.
- [ADR 0197](../adr/0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) items 1 to 4.
- [ADR 0319](../adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 5 to 9.
- [ADR 0326](../adr/0326-feed-check.md) items 47, 69 and 79.
- [ADR 0345](../adr/0345-catalog-and-overview.md) items 66, 68 and 77.
- [ADR 0220](../adr/0220-a-release-page-links-its-page-on-music-index.md) item 1.

The main session changes their text in place and commits it with this task. The shared rule is musicindex ADR 0051 R-SEG-1 item 9, with the row form of musicindex ADR 0149 R-PODSEARCH-1 items 7 and 8.

Status: built. The section "Result" gives the checks.

Rules for the run:

- Do not commit.
- Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end.
- Build with CARGO_BUILD_JOBS=4.
- Change no file in a different repository. Do not change `tools/fit-check.mjs` or `tools/vendor/`.
- Change no file in `docs/`. The main session changes the ADR text, the findings file and the user guide.
- Write UI text and comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md).
- Add no new color and no new marker. The only new dimensions are the 12 px and the 32 px of the shared rule. No feed rule in the UI (ADR 0065).
- `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR.
- Run the Node tests with `tools/node --test crates/api/ui-tests/*.test.mjs`.
- If a rule of this task cannot be built as written, stop and report. Do not make a design decision.

Scope: each change applies only at the narrow width (760 px or less, `useNarrow`). The wide window, the sheet of the feed check and each word that the wide window shows do not change.

Choices of the main session, which the operator can change:

- The row of tabs that moves sideways is for the tabs of a feed page and for the tabs of a track page. The person page and Studio Settings keep the select menu, because the shared rule names only a feed page.
- At the narrow width, the path above the head is text in the small line, not a row of buttons.
- A release page has no line with the draft state in its head, because the top bar shows that state.
- The link to Music Index is an item of the menu **⋯**.
- The closed line of a release page also gives the text of the row "Feed check" when that row has **Show**.
- The closed line of a release page starts closed at each open of a page.
- The fold "Feed facts" of the tab **Settings** gets the row "Feed address" at each width. The first run of this task found that the tab did not show the address.
- The state line of the head is below the picture, at the full width. It wraps when the names are long.
- The menu **⋯** is at the end of the name row. A page with no menu item has no button.
- The part "Feed check: …" of the closed line of a release page is a second part in the muted color. It moves to a second line when the two parts do not fit.
- The mark of the closed line of a release page is the worst mark of its six rows.
- The line "Feed check" of drawing F1 with no finding is "✓ Feed check" in the muted color, with no button.
- Each menu of Studio has the width of its longest item, and each list item of a menu has the role `none`. These two corrections apply at each width, because the menu of the head showed the two defects of each menu.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page tabs | extend | crates/api/ui/app.js | `PageTabs` near line 3032 gives the segmented control or the select menu. `useTabsFit` near line 3002 measures the labels. |
| Segment keys | reuse | crates/api/ui/app.js | `onSegmentKey` moves the focus with the arrow keys (musicindex ADR 0051 R-SEG-1 items 6 and 7). |
| Segment styles | extend | crates/api/ui/styles.css | `.segmented` and `.segment` near line 1859, `.page-tabs` and `.page-tab-row` near line 1893. |
| Scroll row with edge fades | new | crates/api/ui/app.js | Searched `crates/api/ui` for `overflow-x`, `scrollLeft`, `scrollIntoView`, `mask-image` and `fade`, and searched `~/build/musicindex-lib` for a browser component. No row that scrolls sideways with a fade exists. The lib has no Preact code. |
| Edge fade model | new | crates/api/ui/shell.js | Searched `crates/api/ui/*.js` for `scrollWidth` and `clientWidth`. Only `FeedAddress` reads them, for a tooltip. |
| Page head | extend | crates/api/ui/app.js | `EditableFeed` near line 3098. The head is near lines 3282 to 3300, and the checklist block is near line 3311. |
| Path and place text | reuse | crates/api/ui/shell.js | `pagePath` near line 538, `placeText` near line 613, `draftLabel` near line 556 and `pageStateView` near line 215. |
| Page menu model | extend | crates/api/ui/movepages.js | `headMenuItems` near line 103 and `tabRowMenuItems` near line 109. |
| Copy of an address | reuse | crates/api/ui/app.js | `CopyButton`, which `FeedAddress` near line 2738 uses. Use its copy function for the menu item. |
| Menu control | reuse | crates/api/ui/app.js | `MenuControl`, as the head and the tab row use it. |
| Checklist model | extend | crates/api/ui/feedcheck.js | `feedCheckRow` near line 307 and `releaseChecklist` near line 324. |
| Page group | extend | crates/api/ui/editor.js | `PageGroup` near line 5458, and the row `.page-tools` of `PublisherPage` near line 5788. |
| Feed facts | extend | crates/api/ui/editor.js | `FeedFacts` near line 3300 shows the facts of a feed in a fold of the section "Feed". |
| Track tabs | extend | crates/api/ui/editor.js | The `PageTabs` call of `TrackPage` near line 4932. |
| Walk helper | extend | tools/drive-ui.mjs | `$tab` near line 180 changes the select menu `select.page-tab-menu`. |
| Node tests | extend | crates/api/ui-tests/narrow-root.test.mjs | The test near line 42 requires the select menu, "‹ Catalog" and the menu in the tab row. Also `feed-buttons.test.mjs`, `shell.test.mjs`, `feedcheck.test.mjs`. |

## Rules

- A function that a test examines is in a model module with no Preact and no browser state (ADR 0042).
- Each control works from the keyboard and has a name. Each control has the target height of the token `--target`.
- The row of tabs keeps the look of `.segmented` and `.segment`. It adds no second tab style.
- A text does not change where this task does not name it.
- The failure message of each changed or new test names the owning ADR item and the fix.

## Work

### The tabs (drawing T1)

1. `PageTabs` gets the narrow form "scroll row" for the tabs of a feed page, and for a caller that asks for it with a new property. `TrackPage` asks for it. The person page and Studio Settings keep the select menu.
2. The scroll row is one `nav` with the class `segmented` in a tray. Each segment has the width of its label with 12 px at each side. The row scrolls sideways and shows no scroll bar.
3. The row moves the selected segment into view when the page opens and when the selection changes.
4. An edge with a segment out of view shows a fade of 32 px. A row that fits shows no fade. A model function in `crates/api/ui/shell.js` gives the two fades from `scrollLeft`, `clientWidth` and `scrollWidth`. Use a mask for the fade, not a color.
5. The change count of a tab and the arrow keys stay as in the wide segmented control. With Reduce Motion, the row moves with no animation.
6. The narrow tab row has no button "‹ Catalog" and no menu **⋯**. At the wide width, tabs that do not fit keep the select menu (ADR 0197).
7. `$tab` of `tools/drive-ui.mjs` selects a tab of the scroll row, and still changes a select menu where one shows.

### The head (drawing A)

8. At the narrow width, the head of a feed page is one block: the picture, one small line, the name and at most one state line.
9. A page with a role (an artist, a label or a publisher): the small line is the type, then the state "read-only" or "deleted from its file host" when the page has one, then the path, with " · " between them. The path is "top level" with no page above, else the names with " › " between them. The state line is the place text (when the page has one), then " · ", then the draft state, then the outside mark as today. The row `PublisherPath` does not show.
10. Each other feed page: the small line is the type and, as today, the state "read-only" or "deleted from its file host". The head has no state line.
11. A model function in `crates/api/ui/shell.js` gives the text of the small line and of the state line from the values of items 9 and 10.
12. The narrow head does not show the address line, the line "This feed has no public address yet." or the link to Music Index.
13. The menu **⋯** is at the end of the name row on each narrow feed page. A page with no menu item has no button. A model function in `crates/api/ui/movepages.js` gives its items. The first items are the items of `tabRowMenuItems`. "Copy the Feed Address" follows when the feed has a public address. The link to Music Index follows, with its text of today, when the head of the wide window shows that link. A separator is before the first of the two new items.
14. "Copy the Feed Address" copies the public address with the copy function of `CopyButton`, and the person gets the same confirmation as from that button. The fold "Feed facts" (`FeedFacts` near line 3300 of `crates/api/ui/editor.js`) gets the row "Feed address" as its first row, at each width. The row shows the public address in the `mono` class with `data-fit-allow-break`, or "—" with no public address.
15. At the narrow width, a page with a role has the menu **Add** on the heading row of its first group. The menu is at the end of the row. The row `.page-tools` does not show. A page with no group keeps the row `.page-tools`.

### The row "Feed check" (drawing F1)

16. At the narrow width, a page that is not a release shows the row "Feed check" as one line of the target height. The line has no box around it.
17. When the row has **Show** today, the full line is one button that opens the same sheet. The line shows the mark, "Feed check", the text of the row and "›". Its name gives "Feed check" and the text.
18. When the row has no **Show**, the line is text in the muted color: "✓ Feed check" with no finding, and "– Feed check · Checking…" during the read.
19. A model function in `crates/api/ui/feedcheck.js` gives the mark, the text and the button state of the line from the answer of `feedCheckRow`.

### The list of a release page (drawing C1)

20. At the narrow width, a release page shows the list as one line of the target height. The line is a button with `aria-expanded`. It shows a mark, the title of the list of today and a chevron.
21. When the row "Feed check" of the list has **Show**, the line also shows "Feed check: " and the text of that row, in the muted color. This part moves to a second line when the two parts do not fit in one line. A screen reader gets " · " between the two parts.
22. The mark of the line is the worst mark of the six rows. It is the cross when a row has a cross. Else it is "–" when a row has "–", for example during the read and for a deleted file. Else it is the check mark.
23. The button opens and closes the six rows of today in place, with their buttons. The list is closed when a page opens.
24. A model function in `crates/api/ui/feedcheck.js` gives the mark and the text of the line from the answer of `releaseChecklist`.

### Tests and data

25. Replace the test near line 42 of `narrow-root.test.mjs` with tests of the new form. Correct each other Node test that this task makes false.
26. Examine `tools/sheets.json`, `tools/pages.json` and `tools/ui-baseline.json` for a step or an entry that names `select.page-tab-menu`, "‹ Catalog" or the block `.release-checklist`. Correct each one, and report them.

## Acceptance Criteria

Mechanical:

1. A Node test of the edge fade function:
    - A row that fits gives no fade.
    - The start position gives only the end fade.
    - A middle position gives the two fades.
    - The end position gives only the start fade.
2. A Node test of the head text function:
    - An artist page with no page above gives "Artist · top level" and "Independent, self-published · Saved, not written".
    - A page below two pages gives the path with " › ".
    - A release gives no state line.
3. A Node test of the narrow menu function:
    - A release gives the outline item first.
    - "Copy the Feed Address" shows only with a public address.
    - The Music Index item shows only when its link is given.
4. A Node test: the line of "Feed check" is a button for "1 finding" and for "Not checked", and text with no button for "No problem" and for "Checking…".
5. A Node test of the line of a release list:
    - Three rows with a cross give "This release needs 3 things" with the cross.
    - The line has the part "Feed check: 2 findings" when that row has **Show**, and its name has " · " before that part.
    - A check that failed gives "–", not the check mark.
    - A release that has each thing, with no finding of the feed check, gives the check mark.
6. A Node test of the source:
    - `PageTabs` gives no select menu, no "‹ Catalog" and no `MenuControl` for a narrow feed page.
    - `EditableFeed` gives the menu **⋯** in the head at the narrow width.
7. `tools/node --test crates/api/ui-tests/*.test.mjs` passes.
8. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual (the main session does these with `tools/drive-ui.mjs`):

1. An artist page at 390 px by 655 px: the head is one block, the tabs are a row with the selected tab in view, and the first release starts above 360 px.
2. A release page at 390 px by 655 px: the list is one closed line, the row of six tabs has a fade at its end, and the first field starts above 360 px. The open line shows the six rows with their buttons.
3. The last tab of a release page, selected: the row shows it in full, with a fade at the start.
4. The menu **⋯** of the head, open at 390 px, on an artist page and on a release page.
5. The row "Feed check" with a finding, with no finding and during the read, on an artist page at 390 px.
6. A track page at 390 px: the tabs are the scroll row.
7. The person page and Studio Settings at 390 px, and each feed page at 761 px and at 1280 px, show no change.
8. Light and Dark, the keyboard (Tab and the arrow keys on the row), `$edges()` and the fit check at 390 px and 761 px.

## Report

Give each changed file and the result of each mechanical criterion. Give each entry of item 26. Give each rule that you could not build as written.

## Result

The first ChatGPT run built a part of the work. The second run stopped with the error "429 Too Many Requests", and the main session completed the work.

Changed files:

- `crates/api/ui/app.js`, `editor.js`, `feedcheck.js`, `menu.js`, `movepages.js`, `shell.js` and `styles.css`.
- `crates/api/ui-tests/feed-buttons.test.mjs`, `feedcheck.test.mjs`, `narrow-root.test.mjs` and `shell.test.mjs`.
- `tools/drive-ui.mjs`, `tools/sheets.json` and `tools/ui-baseline.json`.

Mechanical criteria: criteria 1 to 6 have Node tests, and the Node tests and the gate pass.

Entries of item 26:

- `tools/sheets.json`: the steps of "Check: A Copy Pays Other People", "Check: Music Index Has Another Address" and "Feed Check" open the closed line first. The new entry "Page menu" opens the menu **⋯** of the head.
- `tools/pages.json`: no entry names the changed parts.
- `tools/ui-baseline.json`: the role `none` of a menu list item removes seven entries of the menus (three `aria-required-children`, two `aria-required-parent` and two `listitem`).
- `tools/drive-ui.mjs`: `$tab` selects a segment of the scroll row, and the key step has the keys End, Home, ArrowLeft and ArrowRight. The log line of a failed request gives the address of the request.

Walked screens, at 390 px and 761 px, in Dark and Light:

- The artist page "Artist X" and the release page "Album 1", with the closed line, the open line, the last tab and the menu **⋯**.
- A track page, a page with a long name, a read-only podcast and a read-only artist page.
- The person page, the People list and Studio Settings, which show no change.
- The row of tabs with real key presses (the arrow keys, Home, Enter) and a real pointer press on a tab that the edge cuts.

Results at 390 px by 655 px:

- Visual criterion 1 is not met. The first release of the artist page starts at 377 px. It started at 575 px before this task.
- Visual criterion 2 is met. The first field of the release page starts at 333 px. It started at 715 px before this task.
- The other visual criteria are met. `$edges()` gives no finding, and the fit check gives no finding at the two widths.

Full sheet walk on the last build, 16 data cases:

- 15 cases pass. The cases `locked` and `walk` passed only in a second run, because other sessions put a high load on the computer.
- The case `collections` does not pass. The request `GET /api/v1/collections` gives the status 500 with the text "database is locked", and a sheet of the collections does not open. This task does not change that server code. [Finding 216](../reviews/2026-11-23-ui-findings.md) records the defect.
- The gate compare of the sheet walk and the six walks of this task gives no new gate finding.

The page walk did not run for this task. A candidate needs it.

Defects that the walks found, all corrected:

- The menu **⋯** of the head and each row menu divided a long item into two lines at 390 px. Each menu now has the width of its longest item.
- A list item of a menu had the role `listitem` in a list with the role `menu`.
- The focus handler of the row moved a tab below the pointer before the click. Only keyboard focus moves the row now.

Places of the search for the same defects: each `MenuControl` of `crates/api/ui/*.js` (the menu width and the role), each text button with the class `button quiet`, and each focus handler. No other place had them.

Review by a different model (`gpt-6.3-astra`, effort high): 12 points, none of high severity. Eight points gave a correction, and the other four points gave no change. The corrections:

- The focus handler, and the tab with keyboard focus after a resize.
- The mark of a failed check.
- The state of a role page in the small line.
- The separator for a screen reader, and the class of the line button.
- The model value of the button state.
- The record text of the two forms with two lines.

Not built as written: none. The track page head is still high at 390 px (observation 206e of the finding).

Open for a person: Server item 21 of the [operator human checks](../runbooks/operator-human-checks.md).
