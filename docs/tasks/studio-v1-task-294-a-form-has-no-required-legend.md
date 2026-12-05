# Studio v1 Task 294: A Form Has No Required Legend

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: musicindex ADR 0120 (`../musicindex/docs/adr/0120-a-form-has-no-required-legend.md`), R-REQUIRED-7 and R-REQUIRED-8. Source: UI finding 114 in [the UI findings](../reviews/2026-11-23-ui-findings.md).

Status: built. The main session added `SubmitButton`, `showMissing` and the `invalid` handler of `Field` and `SecretField` in `crates/api/ui/app.js`. It also added the style of an off button and the tests in `crates/api/ui-tests/required.test.mjs`. Packet 294a does the changes in each form.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Submit button | reuse | crates/api/ui/app.js | `SubmitButton` gives the off state of R-REQUIRED-8. Each form uses it. |
| Required field | reuse | crates/api/ui/app.js | `Field` and `SecretField` show the red when the browser sends the `invalid` event. |
| Button styles | reuse | crates/api/ui/styles.css | `.button[aria-disabled="true"]` gives the look of an off button. |

## Packet 294a: Each Form

Files: `crates/api/ui/app.js`, `crates/api/ui/editor.js`, `crates/api/ui/peoplepages.js`, `crates/api/ui/values.js`, `crates/api/ui/signer.js`, `crates/api/ui/styles.css`.

1. Remove each use of `RequiredLegend`, and remove it from each import list. Remove the function `RequiredLegend` in `app.js`. Where a condition only controls the legend (for example `${requiredFieldCount > 1 && html\`<${RequiredLegend} />\`}`), remove the full expression. Remove a variable that is then not used.
2. In `styles.css`, remove the rules `.required-legend` and `.required-legend .required-mark`, and remove `.group > .required-legend` from the selector list of `.group > .field, …`. Keep the other selectors of that list.
3. Change each `<button … type="submit" …>` into `SubmitButton`. Import `SubmitButton` from `./app.js` where the module needs it.
   - Put a running action (`busy`, `add.busy`, `search.busy`, `action.busy`, `paste.busy`, `temporary.busy`) in `busy=${…}`.
   - Put each other part of the old `disabled` condition in `off=${…}`. Example: `disabled=${busy || !ready}` becomes `busy=${busy} off=${!ready}`. `disabled=${paste.busy || phase === 'signing' || !isBunkerAddress(bunker)}` becomes `busy=${paste.busy || phase === 'signing'} off=${!isBunkerAddress(bunker)}`.
   - A button with only a busy condition gets no `off`.
   - Keep the class: give `className=${…}` when the class is not `button primary`. Keep each other attribute (for example `form=`, `id=`, `aria-label=`), and keep the children.
   - Example: `<button class="button primary" type="submit" disabled=${busy || !ready}>${busy ? 'Making…' : 'Make'}</button>` becomes `<${SubmitButton} busy=${busy} off=${!ready}>${busy ? 'Making…' : 'Make'}<//>`.
4. Do not change `SubmitButton`, `showMissing`, `Field` or `SecretField`.
5. Do not change a submit handler. Do not change a `ready` condition.

## Acceptance Criteria

Mechanical:

1. `tools/node --test crates/api/ui-tests/*.test.mjs` passes. The tests of R-REQUIRED-7 and R-REQUIRED-8 in `required.test.mjs` pass.
2. `grep -n 'type="submit"' crates/api/ui/*.js` finds only the line of `SubmitButton` in `app.js`.

Visual (the main session does these with the harness, and the operator judges the screenshots):

1. The sheet "New release" in Dark and in Light: no line "* Required" is above the first field.
2. A press on "Make the Release" with an empty title: the title gets a red edge and the red line "Add a title." below it, and the focus is on the title.

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.

## Verification Record

- The ChatGPT run of packet 294a (gpt-6-luna, low) changed unrelated end tags to `</>`. The main session removed that change and converted the 39 submit buttons with a script.
- The label search of `casing.test.mjs` also finds the labels of `SubmitButton`.
- Main session: 1224 Node tests, the workspace tests, Clippy, the format check and the ADR link check pass.
- Agent walk of the sheet "New release" at 1280 px in Dark and Light, screenshots in `.studio-dev/pages-1205/shots-114/`: no "* Required". The button has `aria-disabled="true"` and not `disabled`. A press gives `aria-invalid="true"`, the line "Add a title." and the focus on the title. Enter in the empty form does not close the sheet. `$edges()` and the fit checks show no finding.
- Artist page card (operator choice in finding 114): a press with no page gives the card the red edge, `aria-invalid` on its button, the line "Select an artist page." and the focus on the button. After a page is selected, the red goes away and the button has no `aria-disabled`. Screenshots `card-pressed-dark.png` and `card-picked-dark.png`.
- Operator visual check passed on 2026-12-05, from the screenshots `sheet.png` and `card.png` in `.studio-dev/pages-1205/shots-114/`: visual criteria 1 and 2, and the artist page card.
