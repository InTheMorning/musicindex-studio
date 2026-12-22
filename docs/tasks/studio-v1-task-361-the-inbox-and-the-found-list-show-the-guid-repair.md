# Studio v1 Task 361: The Inbox And The Found List Show The GUID Repair

Source: the operator request of 2026-12-21 for the detection and the repair of a GUID that a different address holds.

Decision: [ADR 0357](../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 6 to 8, 10, 11, 14 and 19. Read it first. It owns each text of this task. [ADR 0356](../adr/0356-the-inbox.md) owns the Inbox page.

Priority: after [task 359](studio-v1-task-359-the-core-finds-a-guid-that-a-different-address-holds.md) and [task 360](studio-v1-task-360-the-core-plans-and-guards-the-guid-repair.md). The main session reviews and commits the task.

Status: open.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0357 as written. Add no new color, dimension or marker: use the classes of the Inbox rows and of the found list. `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0357 cannot be built as written, stop and report. Do not make a design decision.

The accepted mockups are `.studio-dev/guid-repair/site/a.html` (the found list) and `.studio-dev/guid-repair/site/d.html` (the Inbox and the sheet). They are not in Git. ADR 0357 applies where a mockup and the ADR are different.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Inbox page | extend | crates/api/ui/inboxpage.js | The rows `inbox-row inbox-claim`, the group heading `inbox-group-head`, the proof line `inbox-proof` and the fold "Declined: N". Add the section "To repair" with the same parts. |
| Inbox view model | extend | crates/api/ui/inbox.js | The view model of the Inbox and the button text of the sheet. Add the rows and the sheet of the repair. |
| Accept sheet | reuse | crates/api/ui/inboxpage.js | The sheet "Accept N Links" gives the form of a sheet with counts, **Back** and **Review in N Feeds**. |
| Found list | extend | crates/api/ui/app.js | `FolderFeeds` near line 3370 has the mark "Same GUID". Add the mark "GUID held elsewhere", its line and the warning of item 7. |
| GUID change panel | extend | crates/api/ui/app.js | The panel "This write changes the GUID" of Review. With the flag of task 360 it has no field for the title, and the write button is on. |
| Inbox UI tests | extend | crates/api/ui-tests/inbox.test.mjs | The Node tests of the Inbox view model. |
| User guide | extend | docs/user-guide/add-feeds.md | The found list. Add the mark and the warning. Add the repair to the Inbox text of the guide where the guide describes the Inbox. |

## Rules

- The UI calculates nothing. Each count, each sentence part and each flag comes from the core (ADR 0357 items 5 and 15).
- One setting with a small number of values is a select menu. This task adds no radio group.
- Each button text has title case, as the other Inbox buttons have.

## Work

0. The count of the row Inbox comes from the field `count` of the Inbox answer (item 9). `app.js` near line 6037 uses the length of `to_confirm` today. The answer has the rows in `to_repair` and `not_shown_guids`, and the route `POST /api/v1/inbox/keep-guid` does **Keep the GUID** and **Show Again**.
1. The section "To repair" at the top of the Inbox page, with its heading, its hint and **Give All N a New GUID…** (item 10).
2. The row of item 11, with **Keep the GUID** and **Give a New GUID**. Below 520 px the buttons go to their own line.
3. The fold "Declined: N" with the cause "You keep the GUID" and **Show Again** (item 12).
4. The sheet of item 14, for one row and for the group. **Review in N Feeds** applies the plan and opens Review.
5. The Review panel of item 19 with no field for the title.
6. The found list: the mark, the line and the warning of items 6 and 7, with **Open the Inbox** after the add.
7. The user guide.

## Acceptance Criteria

Mechanical:

1. A Node test: the view model gives the section "To repair" before "To confirm" when it has a row, and no section when it has none.
2. A Node test: **Give All N a New GUID…** is in the view model only when the group has two rows or more.
3. A Node test: the sheet view model gives the title for one row and for N rows, the lines of "What changes" from the plan, and the button text **Review in N Feeds**.
4. A Node test: the panel view model has no title field and an enabled write button when the guard gives the flag of the repair. It keeps the title field without the flag.
5. A Node test: the warning title uses the plural type word for one type and "feeds" for different types, and it has **Open the Inbox** only after the add.
6. `tools/node --test crates/api/ui-tests/*.test.mjs` and `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` pass.

Visual (the main session, with screenshots at 1100 px and 390 px with touch, dark and light):

1. The Inbox with two rows in "To repair" and rows in "To confirm".
2. The sheet for one row and for the group.
3. The Review panel with no field for the title.
4. The found list with the mark and the warning, before and after the add.
5. No element goes past the right edge at 390 px, with each menu open.

## Report

Give each changed file, the result of each mechanical criterion, and each rule that you could not build as written. Report each visual criterion as open.
