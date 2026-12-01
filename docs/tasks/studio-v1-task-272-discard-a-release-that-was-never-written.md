# Studio v1 Task 272: Discard A Release That Was Never Written

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 1 and 15, with the operator choices of 2026-12-01.
Decisions: [ADR 0285](../adr/0285-a-release-that-was-never-written-is-discarded.md). It changes [ADR 0234](../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 1. Finding 15 is an operator choice on one text, with no ADR.

Status: done. Packet 272a is in 030504f. The screenshot walk of the main session proved each visual criterion.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Review remove label | extend | crates/api/ui/writeresult.js | `reviewRemoveLabel(draftState)` gives the label of Review. It gets the feed, for the type word. |
| Remove action | extend | crates/api/ui/editor.js | `removeFeedFromCollection` asks the confirmation and removes the feed. It selects the discard confirmation for a feed that was never written. |
| Confirmation texts | extend | crates/api/ui/confirms.js | `CONFIRMS.removeFeed`. Add `CONFIRMS.discardFeed`. |
| Feed facts row | extend | crates/api/ui/editor.js | The button **Remove from Collection** below **Feed facts**. |
| Other feed page | extend | crates/api/ui/app.js | The button **Remove from Collection** of a feed that Studio does not edit. |
| Delete from File Host condition | extend | crates/api/ui/editor.js | `showDeleteAction` in `FeedDelete`. |
| Feed type word | reuse | crates/api/ui/people.js | `feedWord(feed)` gives the first role word of a publisher feed. |
| Credit fold hint | extend | crates/api/ui/people.js | `CREDIT_FOLD_HINT`, shown in `crates/api/ui/peoplepages.js`. |
| Label tests | extend | crates/api/ui-tests/writeresult.test.mjs | The test of `reviewRemoveLabel`. |
| Delete action tests | extend | crates/api/ui-tests/feeddelete.test.mjs | The scan test of `showDeleteAction`. |
| People text tests | extend | crates/api/ui-tests/people.test.mjs | The tests of the fold "Credited as". |

## Packet 272a

Read ADR 0285 first. Each item number below is an item of ADR 0285.

1. `writeresult.js` or a model module that has no Preact: add `neverWritten(feed)`, true when `feed.draft_state === 'new'` (item 1). Add `removeLabel(feed)`. It gives `Discard the {Type}…` for a feed that was never written, and `Remove from Collection` for each other feed.
   - Add `typeWord(feed)` with the words of item 3. The word is "Release" for the medium `music` and "Playlist" for `musicL`. A publisher feed gives its first role word with a capital letter. Each other feed gives "Feed".
   - Reuse `feedWord` for the publisher feed.
2. `reviewRemoveLabel` takes the feed, not only the draft state. For a feed that was never written, it gives `removeLabel(feed)`. For each other feed, it gives "Discard the Draft", as now. Change each caller. The test in `editor.js` near line 2285 must test `neverWritten(feed)`, not a label text.
3. `confirms.js`: add `CONFIRMS.discardFeed(name, type)` with the title, the text and the button of item 5. The type word in the text is lowercase. The button has the destructive role.
4. `editor.js`, `removeFeedFromCollection`: use `CONFIRMS.discardFeed` for a feed that was never written, and `CONFIRMS.removeFeed` for each other feed. The undo does not change (item 4).
5. `editor.js` and `app.js`: each button **Remove from Collection** shows `removeLabel(feed)`. The Review button shows the label of step 2.
6. `editor.js`, `FeedDelete`: `showDeleteAction` is false for a feed that was never written (item 2). Change the scan test in `feeddelete.test.mjs` near line 200 to the new condition. Its failure message names ADR 0285 item 2 and ADR 0284 item 6, and the fix.
7. Finding 15, `people.js`: replace the constant `CREDIT_FOLD_HINT` with a function `creditFoldHint(person)`. The text is the current text without "Brackets mark the usual role.".
   - The function adds that sentence only when the "Roles" line of a row of `creditNameRows(person)` has brackets. Use the same test as `roleText`: a use has the usual role of the person in its roles. Change the caller in `peoplepages.js`.
8. Node tests: add the tests of the section "How This Decision Is Checked" of ADR 0285. Change the test of `reviewRemoveLabel('new')` in `writeresult.test.mjs`. Add a test of `creditFoldHint` with brackets and with no brackets. Each failure message names the owner and the fix.
9. The user guide: search `docs/user-guide/` for "Remove from Collection". Change each text that the change makes false. Write the guide text in Simplified Technical English.

Constraints:

- No feed rule in the UI (ADR 0065). The UI reads `draft_state`, `medium` and `publisher_roles` from the API and selects words only.
- A destructive button is the first button of its row (ADR 0193).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Do not change the core or the API routes.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment and each guide text in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

Mechanical acceptance criteria:

- `tools/node --test crates/api/ui-tests/` passes, with the new tests of ADR 0285 and finding 15.
- `rg -n "CREDIT_FOLD_HINT" crates/api/ui` finds nothing.
- `tools/gate.sh` passes.

Visual acceptance criteria (main session, screenshots at 1280 px and 390 px, and `$edges()`):

- A new release that was never written: the section "Feed" shows **Discard the Release…** and no **Delete from File Host…**. Review shows **Discard the Release…**. The confirmation shows the texts of ADR 0285 item 5.
- A written release: the section "Feed" shows **Remove from Collection** and **Delete from File Host…**.
- The fold "Credited as" of a person with no usual role in a row has no sentence about brackets.

Human acceptance criteria:

- None. The screenshots of the visual list prove each change.
