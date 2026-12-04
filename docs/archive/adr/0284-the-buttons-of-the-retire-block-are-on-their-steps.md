> Archived: superseded by [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) on 2026-12-03. ADR 0299 restates each live rule of this ADR in the items that it changed. Its item map gives the new item of each item.

# ADR 0284: The Buttons Of The Retire Block Are On Their Steps

- Status: Superseded by ADR 0299
- Date: 2026-11-30
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-11-30 by the operator, through the questionnaire, from mockups.
- Operator choice (finding 41 items 1 and 2): "On their steps". **Stop Retiring** is on step 1, and **Check Again** is on step 2.
- Operator choice (finding 41 item 3): "State in words". The head line gives the state of the retire.
- Operator choice (finding 41 item 4): "Hide it, one name". During a retire, **Delete from File Host…** does not show.
- Operator choice (finding 41 item 6, 2026-12-01): the Retire block shows only from the start of the retire until the delete. After the delete, only the notice below the page head shows.
- Technical choices: items 4, 5, 9 and 10 are choices of the main session.
- Changes: [ADR 0283](0283-feed-moves-and-retirement.md) items 95 and 98 (the action and the third row), items 109 to 111 (the steps, the head and **Stop Retiring**), items 123, 124 and 127 (a feed with a done delete) and item 140 (the places of the domain line).
- Changes: [ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 27 (a feed with a done delete shows the Retire block).
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), finding 41.
- Bar: opposite choice by mistake. Without this record, an agent keeps the row of buttons below the steps. It also keeps the Retire block of a deleted feed, as ADR 0283 gives it.

## Context

In the retire of TestLabel on 2026-11-30 and 2026-12-01, the operator found these problems in the Retire block (finding 41):

- **Check Again** and **Stop Retiring** are in one row below the three steps. **Check Again** changes only step 2.
- **Stop Retiring** shows also when it cannot change the draft.
- The head line "Studio cannot check Podcast Index." does not give the state of the retire.
- During a retire, **Delete from File Host…** opens a sheet that offers the retire again. The delete has four names.
- After the delete, the Retire block and the notice below the page head show the same two buttons.

## Decision

### The Retire Block

1. The Retire block shows when `ask` of the retire state is not `no` and the feed has no done delete. A feed with a done delete does not show the Retire block.
2. Each button of the Retire block is on the row of its step, at the right. No row of buttons is below the steps.
   - Step 1 has **Stop Retiring** (item 3).
   - Step 2 has **Check Again**. The line "Checked at {time}" is below the text of step 2.
   - Step 3 has **Delete the File** after `removal_done` is true, as ADR 0283 item 112 gives.
3. **Stop Retiring** shows only when `ask` is `draft_only` or `written`. With `written_cleared`, the draft already shows the feed, so the button does not show. The UI reads `ask` from the core and adds no feed rule (ADR 0065).
4. The head row has the label "Retire" and one state line. The UI selects the line from the retire state, in this sequence:
   1. `ask` is `written_cleared`: "Write the draft to stop".
   2. `ask` is `draft_only`: "Write the draft to start".
   3. `removal_done` is true: "Ready to delete the file".
   4. Each other state: "Waiting for Music Index".
5. The text of step 2 ends with the line "Studio cannot check Podcast Index." The domain line of ADR 0283 item 136 stays below the head row.

### The Delete Action

6. While the Retire block shows, the page does not show **Delete from File Host…**. Step 3 is the only way to the delete during a retire. **Move This Release…** does not change.
7. The third row of the sheet "What do you want to do?" has the title "Delete the file". Its text does not change. The last sheet keeps the title "Delete the Feed File".

### A Feed With A Done Delete

8. The notice below the page head (ADR 0283 item 124) is the only place of **Put the File Back** (ADR 0283 items 127 to 129).
9. The notice has no **Check Again**. No step shows the answer of the check after the delete, so the button has no visible result.
10. A feed with a done delete shows the domain line in the section "Feed", in the place of the Retire block. The line has the words of ADR 0283 item 137. The domain line thus shows in four places: the first sheet, the last sheet, the section "Feed" and the move sheet. In the section "Feed", it is in the Retire block, or in the place of the Retire block after a done delete.
11. ADR 0283 items 122, 125 and 126 do not change.

## Alternatives Considered

- **Stop Retiring** in the head row. Not chosen: the button undoes step 1, so it is on step 1.
- The row of buttons below the steps, with only the change of item 3. Not chosen: the buttons stay far from their steps.
- The head line "Step 2 of 3". Not chosen: it does not tell the user what to do.
- During a retire, **Delete from File Host…** with no retire row in its sheet. Not chosen: two ways to the delete stay.
- After the delete, the notice keeps **Check Again**. Not chosen: the button shows no result.

## Consequences

- Each button of the retire is on the row of the step that it changes.
- A retire has one way to the delete, and the delete has two names: "Delete the file" for the row and the step, and "Delete the Feed File" for the last sheet and its write.
- A deleted feed has one place for **Put the File Back**.
- The event `RETIRE_STATE` and the function `checkDeletedAgain` have no caller, and the task deletes them.

## How This Decision Is Checked

Mechanical (Node tests in `crates/api/ui-tests/feeddelete.test.mjs`):

- The view of the steps gives **Stop Retiring** on step 1 for `draft_only` and `written`, and no button on step 1 for `written_cleared` (items 2 and 3).
- The view of the steps gives **Check Again** on step 2 and the line "Checked at {time}" below its text. The text of step 2 ends with "Studio cannot check Podcast Index." (items 2 and 5).
- The head line function gives each of the four lines of item 4.
- `retireBlockShown` gives false for a done delete and for `ask: 'no'`, and true for each other `ask` with no done delete (item 1).
- The first row of `deleteChoices` with `removal_done: true` has the title "Delete the file" for its third row (item 7).
- `deletedNotice` gives only the action `restore` (items 8 and 9).
- A scan test: `editor.js` shows **Delete from File Host…** only when the Retire block does not show (item 6).

The scan test of ADR 0283 item 140 stays: each place of the domain line uses the domain line function.

Visual (the main session with screenshots at 1280 px and at 390 px, in the two themes):

- The Retire block of a written retire that Music Index holds. The head says "Waiting for Music Index". Each button is on its step. **Delete from File Host…** does not show.
- The Retire block after `removal_done`. The head says "Ready to delete the file", and step 3 has **Delete the File**.
- The Retire block with `written_cleared`. Step 1 has no button, and the head says "Write the draft to stop".
- The page of a deleted feed. The notice has only **Put the File Back**. The section "Feed" has the domain line and no Retire block.

Human: the operator retires a test feed on a real file host, and examines the block at each step.
