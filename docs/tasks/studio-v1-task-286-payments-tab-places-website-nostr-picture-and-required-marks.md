# Studio v1 Task 286: The Tab Payments, The New Places, The Website And Nostr Picture Of A Credit, And The Required Marks

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: findings 77, 81, 88 and 90 of the [UI findings](../reviews/2026-11-23-ui-findings.md).
Decision: [ADR 0306](../adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md), and musicindex ADR 0111 (`../musicindex/docs/adr/0111-a-required-field-has-a-red-mark.md`) for the required marks. Each item number below is an item of ADR 0306, unless the text names a different record.

Status: done. Each packet is done. The walks of 2026-12-04 checked the tab Payments, the end of the tab Settings, the Nostr picture proposal before and after **Use**, and the form "New release" with the legend, the marks and a missing title, in Light and in Dark at 1280 px and 390 px.

- Correction (2026-12-04): a form row with a Nostr key made its grid column wider than the window. The grid item that holds a key row can now be narrower than the key text (`styles.css`).

- Main session note (2026-12-04): the track menu of item 7 already has the values "Same as the release" and "Support links of this track" (`crates/api/ui/editor.js`, the track credits). No packet changes it.

The packets change shared files. Run them in this sequence: 286a, 286b and 286c. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page tabs | extend | crates/api/ui/shell.js | `pageTabs` gives the label of each tab. |
| Section places | extend | crates/api/ui/pages.js | `pageSequence` and `FEED_TAB_FIELDS` give each section and the tab of each field. |
| Credits, Payments and Settings pages | extend | crates/api/ui/editor.js | `CreditsPage`, `RecipientsPage` and `SettingsPage` show the sections. |
| Word guard | extend | crates/api/ui-tests/words.test.mjs | The guard of the screen words. |
| Credit fields | extend | crates/api/ui/editor.js | `Persons` and the credit sheet give the credit fields. |
| Field labels | extend | crates/api/ui/people.js | `CREDIT_FIELD_LABELS` and the proposal models. |
| Review labels | extend | crates/api/ui/review.js | The label table of Review. |
| Nostr profile | reuse | crates/api/ui/app.js | The answer of `POST /nostr/resolve`, which the row "Nostr" of a credit asks for (ADR 0147). |
| Text field | extend | crates/api/ui/app.js | `Field` takes `required`. |
| Sheet list | extend | tools/sheets.json | The fit walk opens each sheet. |

## Packet 286a: The Tab Payments And The New Places (Items 1 To 9)

Files: `crates/api/ui/shell.js`, `crates/api/ui/pages.js`, `crates/api/ui/editor.js` (only `CreditsPage`, `RecipientsPage`, `SettingsPage` and the texts that name the tab), `crates/api/ui/addfeeds.js` (only the text that names the tab), `crates/api/ui/review.js` (only the comment that names the tab), `crates/api/ui-tests/shell.test.mjs`, `crates/api/ui-tests/pages.test.mjs`, `crates/api/ui-tests/words.test.mjs`.

1. The label of the tab `recipients` is "Payments" for each feed (item 1). Each text of the UI that names the tab or the page says "Payments" (item 2). The hint of the page starts "Payments tell podcast apps where to send the payments of listeners." or a shorter text with the same meaning.
2. The section "Support links" moves from `CreditsPage` to `RecipientsPage`, below the payments (item 3).
3. The sections "Recommended music" and "License" move from `CreditsPage` to the end of `SettingsPage`, in this sequence, for each feed (items 4 and 5).
4. `pageSequence` and the outline give the new places, if they list these sections (item 8).
5. `FEED_TAB_FIELDS` maps `fundings` to `recipients`, and `podroll` and `license` to `settings` (item 9).
6. The word guard finds "Value Routes" in a text of the UI. Its message names ADR 0306 item 1 and the fix. A comment and the ID3 frame name `TXXX:Podcast Value Routes` are not texts of the UI.
7. Tests: the tab label for a release, a publisher feed and a playlist; the places of item 3 and item 5; the counts of item 9; the word guard. Each failure message names ADR 0306 with its item and the fix.

## Packet 286b: The Website And The Nostr Picture Of A Credit (Items 10 To 14)

Start after packet 286a is committed.

Files: `crates/api/ui/editor.js` (only `Persons`, the credit sheet and the picture field of a credit), `crates/api/ui/people.js` (only `CREDIT_FIELD_LABELS` and a new model function of the proposal), `crates/api/ui/review.js` (only the label table), `crates/api/ui/peoplepages.js` (only the field `add-person-information`), `crates/api/ui-tests/people.test.mjs`, `crates/api/ui-tests/review.test.mjs` if it tests the label.

1. The label of the `href` of a credit is "Website" in each form, in the credit sheet, in the field `add-person-information` and in Review (item 10).
2. A new model function in `people.js` takes the picture value of the field and the answer of `POST /nostr/resolve`. It gives the proposal `{ line: 'From the Nostr profile:', picture, address }` when the field is empty and the profile has a picture, else null (items 11 and 13).
3. The picture field of a credit shows the proposal below the field with the form of ADR 0280 item 2: the small picture, the address in the muted color and **Use** (item 11). Use the answer that the row "Nostr" of the credit already gets. Do not send a second request for the same key.
4. **Use** sets the picture through the same draft change as a typed value, so it is one Undo step (item 13).
5. Tests: the model function with an empty field and a picture, a field with a value, a profile with no picture and no profile; the label "Website". Each failure message names ADR 0306 with its item and the fix.

## Packet 286c: The Required Marks (musicindex ADR 0111)

Start after packet 286b is committed.

Files: `crates/api/ui/app.js` (only `Field` and the forms with a required field), `crates/api/ui/editor.js`, `crates/api/ui/peoplepages.js`, `crates/api/ui/values.js`, `crates/api/ui/account.js`, `crates/api/ui/move.js` and `crates/api/ui/manualupload.js` (only their required fields), `crates/api/ui/styles.css` (only the mark and the missing state), a new model module `crates/api/ui/required.js` if a model is necessary, `crates/api/src/ui.rs` (only the UI module list, for a new module), `crates/api/ui-tests/required.test.mjs`.

1. Read musicindex ADR 0111 R-REQUIRED-1 to R-REQUIRED-4 and R-REQUIRED-6, with its open point 1 and its recommended time for the red.
2. Each field that a form needs before its submit button turns on has the mark of R-REQUIRED-1, the legend of R-REQUIRED-2 and the accessible state of R-REQUIRED-3. The mark uses the `--error` token (ADR 0018).
3. A missing field gets the red edge and the red error line of R-REQUIRED-6 at the recommended time of open point 1. The submit button stays off.
4. Start with the sheet "New release". Then do each other form of Studio with a required field. List each form in the report.
5. Tests: the model of the mark and of the missing state, and a source test that each `Field` with `required` gets the mark. Each failure message names musicindex ADR 0111 with its rule and the fix.

## Packet 286c, Second Pass (2026-12-04)

The first pass of 286c is in the working tree. The main session found these faults against musicindex ADR 0111, and made these choices:

1. Remove the effect in `Field` and `TextField` that sets `disabled` on the submit buttons of a `form` in the page. Preact owns each `disabled` value. Each form keeps its own expression for its submit button. Where a form does not keep its submit button off with an empty required field (R-REQUIRED-6 item 1), change that expression in the form. Report each form that you change.
2. Remove the CSS legend (`form:has([required])::before` and `::first-letter`). Add an exported component `RequiredLegend` in `app.js`: `<p class="required-legend"><span class="required-mark" aria-hidden="true">*</span> Required</p>`. The word "Required" has the secondary text color. Each form with a marked field renders it once, above its first field (R-REQUIRED-2).
3. A form with only one field has no mark and no legend (R-REQUIRED-1 item 5). `Field`, `TextField`, `SecretField` and `DateTimeField` take `mark` (default true). A form with one field passes `mark=${false}`. The field keeps the required state, the red edge and the error line.
4. `requiredError(label)` gives "Add a {label}." or "Add an {label}." before a vowel sound, with only the first letter of the label in lower case, for example "Add an access key ID." and "Add a name.". A label that is not a string gives "Add a value.".
5. A field that is a missing field and a changed field shows the red edge in place of the teal edge (R-REQUIRED-6 item 8). Check the CSS order.
6. Tests: `requiredError` for a consonant, a vowel and a label that is not a string; a source test that no style rule makes the legend with `::before`; a source test that each module that renders a field with `required` and without `mark=${false}` also renders `RequiredLegend`. Each failure message names musicindex ADR 0111 with its rule and the fix.
7. Report the list of forms: each form with its count of fields, whether it has the legend, and whether you changed its submit expression.

- Correction (2026-12-04, main session): a missing field that is also a changed field shows the red edge with no teal tint (step 5 of the second pass).

## Constraints

- No feed rule in the UI (ADR 0065). The picture proposal only shows the answer of the relays.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- A new sheet goes into `tools/sheets.json` in the same packet.
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true.
- Do not change an existing test so that it asserts new behavior unless ADR 0306 or musicindex ADR 0111 changes that behavior, and name each such assert in the report.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that the records do not give, stop and report.

## Mechanical Acceptance Criteria

- Each packet: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- Packet 286c: `cargo test -p studio-api` passes, if `ui.rs` changes.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark. They are open until that check runs.

- Packet 286a: the tab **Payments** with the support links below the payments, and the tab **Settings** with "Recommended music" and "License" at the end.
- Packet 286b: a credit with an empty picture and a Nostr profile with a picture, before and after **Use**.
- Packet 286c: the sheet "New release" with the marks, before and after a missing field turns red.

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-286-payments-tab-places-website-nostr-picture-and-required-marks.md` (this file), the packet named in the note of the run
- `docs/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md`
- For packet 286c: `../musicindex/docs/adr/0111-a-required-field-has-a-red-mark.md`
- `AGENTS.md`, section "Working Rules"
- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for code comments

Goal:
- The steps of the packet named in the note of the run.

Constraints:
- The section "Constraints" of this file.

Do not touch:
- Any file that the packet does not name. `docs/`, `tools/fit-check.mjs`, `crates/api/ui/assets/tokens.json`.

Acceptance criteria:
- The section "Mechanical Acceptance Criteria" for the packet.

Test commands:
- `tools/node --test crates/api/ui-tests/*.test.mjs`, `cargo test -p studio-api`, `tools/gate.sh`

At the end, report:
1. files changed
2. tests run
3. behavior changed
4. deviations from task
5. unresolved concerns
