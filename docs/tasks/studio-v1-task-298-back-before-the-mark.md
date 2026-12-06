# Studio v1 Task 298: Back Before The Mark In The Narrow Shell

Decision: musicindex ADR 0080, "The Interface Rules And The Shell Of The Three Apps, With Back Before The Mark" (musicindex `026782b`), R-SHELL-2 item 6, R-NAV-1 item 1, R-TOOLBAR-1 item 1, R-TITLE-1 items 1, 2 and 6, and R-TITLE-2 item 1. The revision of 2026-12-05 keeps each rule ID. Studio adds no rule, so this task has no Studio ADR.

Status: done on 2026-12-05, with the screenshot visual check of the main session. The visual gate for the operator is open. The orchestrator session sent this task on 2026-12-05.

Operator choice of 2026-12-05, relayed by the orchestrator session: in a narrow window, Back comes before the home button (the mark). This reverses the order of [task 160](studio-v1-task-160-the-mark-before-back.md). The position of Forward is a choice of the orchestrator session and an open point in musicindex ADR 0080.

## Work

1. `Bar` in `crates/api/ui/app.js`: put the home button `.bar-home` after the back control and Forward, and before the title button `.bar-title-button`. With touch, the order is Back, the home button, the title button. With a mouse, the order is Back, Forward, the home button, the title button.
2. `crates/api/ui/styles.css`: remove the negative start margin of `.bar-home` (task 160, Technical Choices). Back starts at the bar padding. The bar gap separates Back or Forward, the home button and the title button (R-TITLE-1 item 2).
3. Change each current Studio reference to the old order or to the old ADR title. Do not change the archived records, the dated reviews or the complete task files.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Bar | extend | crates/api/ui/app.js | `Bar` moves the home button after the back control and Forward. |
| Styles | extend | crates/api/ui/styles.css | The rule `.bar-home` loses its negative start margin. |
| Order guard | extend | crates/api/ui-tests/rootbuttons.test.mjs | The source test of the order gets the new order. |

## Acceptance Criteria

Mechanical:

1. `rootbuttons.test.mjs`: the template of `Bar` has the order Back, Forward, home button, title button. Each failure message names musicindex ADR 0080 R-SHELL-2 item 6 and gives the fix.
2. A browser drive at 390 px with touch: the first three controls of the bar are Back, the home button "Destinations" and the title button. Back starts at the bar padding. The home button starts after Back, with the bar gap. The home button and the title button each show the root page.
3. The same drive at 390 px with a mouse: the order is Back, Forward, the home button, then the title button.
4. The same drive at 761 px: no home button and no title button. Back is the first control.
5. The fit walk gives no finding at 390 px and 761 px.
6. `tools/gate.sh` passes.

Visual, by the main session:

1. At 390 px, in Light and in Dark: Back is at the left, then the mark, then the title.
2. The left edge of Back is on the same line as the left edge of the page content.

Visual, by the operator. This gate is open:

1. On the iPhone, open a release and a part of it. Back shows at the top left, then the mark. Touch the mark. The root page "Studio" shows in one action.
2. Open a part again. Touch Back. The release shows.

## Result

- `Bar` puts `.bar-home` after the back control and Forward, before `.bar-title-button`. `.bar-home` has no negative start margin.
- Mechanical 1: the Node tests pass, 1231 tests, 0 failures.
- Mechanical 2, walk `.studio-dev/task-298/steps.json` at 390 px with touch: the controls are Back (16 to 60 px), `bar-home` "Destinations" (72 to 116 px) and `bar-title-button` (from 128 px), each 44 px high. The bar padding is 16 px. The home button and the title button each showed the root page "Studio", as a new entry at index 3.
- Mechanical 3: at 390 px with a mouse, the controls are Back, Forward, `bar-home` and `bar-title-button`, each 28 px high.
- Mechanical 4: at 761 px, no `.bar-home` and no `.bar-title-button`. The first control is Back.
- Mechanical 5: the fit check gave no finding at 390 px and 761 px, and the console had no errors.
- Visual, by the main session: met. The shots show Back at the left edge of the content, then the mark, then the title, in Light and in Dark.

## Rules For A Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it.
