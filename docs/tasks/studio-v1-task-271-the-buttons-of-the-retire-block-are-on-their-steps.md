# Studio v1 Task 271: The Buttons Of The Retire Block Are On Their Steps

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), finding 41, with its operator choices of 2026-11-30 and 2026-12-01.
Decisions: [ADR 0284](../archive/adr/0284-the-buttons-of-the-retire-block-are-on-their-steps.md). It changes [ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) items 95, 98, 109 to 111, 123, 124, 127 and 140.

Status: done. Packet 271a is in the code. The human check passed on 2026-12-03.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Retire view model | extend | crates/api/ui/feeddelete.js | `retireSteps`, `retireActions`, `retireCheckedLine`, `retireBlockShown`, `deleteChoices` and `deletedNotice`. Add the step buttons and the head line. |
| Retire block | extend | crates/api/ui/editor.js | `FeedDelete` renders the head, the steps and the row of buttons. The section "Feed" renders **Delete from File Host…**. |
| Notice of a deleted feed | extend | crates/api/ui/app.js | The notice renders `deletedNotice(feed).actions`. |
| Domain line | reuse | crates/api/ui/editor.js | `DomainLine` with `deleted`. |
| Step row style | reuse | crates/api/ui/styles.css | `.delete-step` already has a button at the right of step 3. |
| Node tests | extend | crates/api/ui-tests/feeddelete.test.mjs | The tests of the retire view. |

## Packet 271a

Read ADR 0284 first. Each item number below is an item of ADR 0284.

1. `feeddelete.js`:
   - `retireSteps(state)` gives a `button` key for each step: `'stop'` on step 1 only when `state.ask` is `draft_only` or `written` (item 3), `'check'` on step 2 always, `'delete'` on step 3 after `removal_done` (as now). Keep the label of each button in the view, or keep the keys and map them in `editor.js`. Select one form and use it for the three steps.
   - Step 2 gets the line "Studio cannot check Podcast Index." at the end of its text (item 5). Step 2 also takes the checked time: `retireSteps(state, checkedAt)` puts the result of `retireCheckedLine` in a `note` field of step 2.
   - Remove the text "The file is deleted." and each other branch for a done delete from `retireSteps`. The block does not show after the delete (item 1).
   - Add `retireHeadLine(state)` with the four lines of item 4, in the sequence of item 4.
   - `retireBlockShown(state)` gives true only when `state.ask !== 'no'` and `state.delete !== 'done'` (item 1). Remove its `hostDeleted` argument, and give false for a feed with `host_deleted` in the caller.
   - Delete `retireActions`. The block has no row of buttons (item 2).
   - The third choice of `DELETE_CHOICES` gets the title "Delete the file" (item 7).
   - `deletedNotice(feed)` gives `actions: ['restore']` (item 9).
2. `editor.js`, `FeedDelete`:
   - The head row shows "Retire" and `retireHeadLine(retire)` in place of "Studio cannot check Podcast Index.".
   - Each step row shows its own button at the right: **Stop Retiring** (`stopRetire`), **Check Again** (`loadRetire`) and **Delete the File** (`openFinal`, destructive, as now). The note of step 2 is below its text, with `role="status"`.
   - Remove the row `<div class="actions">` below the steps and the separate "Checked at" paragraph.
   - For a feed with `host_deleted`, the component shows only `DomainLine` with `deleted` true, in the place of the block (item 10). It does not need the retire state for that feed. Remove `host_deleted` from the `retiring` condition when no other part needs it.
   - **Delete from File Host…** is in the section "Feed", outside `FeedDelete`. Move its render into `FeedDelete`, or pass the shown state up. The button must not show while the Retire block shows (item 6). The event `studio-open-feed-delete` does not change.
3. `editor.js` and `app.js`: delete `checkDeletedAgain` and the constant `RETIRE_STATE`. Delete each listener of `RETIRE_STATE`. The notice in `app.js` renders only **Put the File Back** (items 8 and 9). Remove the unused import.
4. `feeddelete.test.mjs`: replace the tests of `retireActions` and of ADR 0198 items 6 and 9 with tests of ADR 0284. Each failure message names ADR 0284 with its item and the fix. Add the tests of the section "How This Decision Is Checked" of ADR 0284. Keep the scan test of ADR 0283 item 140 and make it pass.
5. The user guide: search `docs/user-guide/` for "Stop Retiring", "Check Again" and "Remove the file". Change each text that the change makes false. Write the guide text in Simplified Technical English.

Constraints:

- No feed rule in the UI (ADR 0065). The UI selects a line and a button only from `ask`, `removal_done` and `delete` of the core.
- A destructive button is the first button of its row (ADR 0193). Step 3 has only one button.
- Each function works from the keyboard. Each button keeps its focus style.
- Do not change the core or the API routes.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment and each guide text in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

Mechanical acceptance criteria:

- `tools/node --test crates/api/ui-tests/` passes, with the new tests of ADR 0284.
- `rg -n "retireActions|checkDeletedAgain|RETIRE_STATE" crates/api/ui` finds nothing.
- `rg -n "Remove the file" crates/api/ui` finds nothing.
- `tools/gate.sh` passes.

Visual acceptance criteria (main session, screenshots at 1280 px and 390 px, in the two themes, and `$edges()`):

- A written retire that Music Index holds: the head says "Waiting for Music Index". **Stop Retiring** is on step 1, and **Check Again** with "Checked at …" is on step 2. **Delete from File Host…** does not show.
- After `removal_done`: the head says "Ready to delete the file", and step 3 has **Delete the File**.
- With `written_cleared`: step 1 has no button, and the head says "Write the draft to stop".
- A deleted feed: the notice has only **Put the File Back**. The section "Feed" has the domain line and no Retire block.

Human acceptance criteria:

- The operator retires a test feed on a real file host and examines the block at each step.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. The operator made the release "Retire Check" on the file host CloudFlare (`music.cancelbandcamp.com`) and wrote it with a podping. Then **Take the feed out of the apps** gave the head line "Write the draft to start", **Stop Retiring** on step 1, **Check Again** on step 2 and no button on step 3. **Delete from File Host…** did not show. After the write, the head line said "Waiting for Music Index". After Music Index removed the entry, it said "Ready to delete the file", and step 3 had **Delete the File**. After the delete, the notice below the page head had **Put the File Back**, and the section "Feed" had no Retire block and no delete button. Findings 82 to 86 of the [UI findings](../reviews/2026-11-23-ui-findings.md) record what the operator saw on the way.

## Result

- Packet 271a: the main session examined the diff and ran `tools/gate.sh`. The gate passed.
- The main session made screenshots at 1280 px and 390 px, in the two themes, of each state of the visual list. Each state was correct, and `$edges()` gave no finding.
- The fit check at 390 px of the 1280 px walk gave eight overlaps of the Role select with the top bar. The walk scrolled the page, and the select was below the fixed top bar. Task 271 does not change the Role section or the top bar.
- Open: the human check.
