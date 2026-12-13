# Studio v1 Task 322: One File Host Dropdown And Arrow Keys In Each Menu

Decision: [ADR 0337](../adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md), from UI finding 165 of the [UI findings](../reviews/2026-11-23-ui-findings.md). ADR 0122 items 1 to 3 and 9 own the type rows of step 2.

The mockup is `.studio-dev/mockup-f165/site/index.html` (not in Git). Its `<style>` block marks each new class. The states are `n` (no file host), `a` (one file host), `c` (three file hosts, closed), `o` (three file hosts, open) and `x` (**Connect a New File Host** selected).

Status: built. The main session corrected three defects after the delegate run: the CSS rules were in the `@media (pointer: coarse)` block, Escape in a sheet also closed the sheet, and the icons `plus` and `chevron-down` were not in the icon set.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Menu control | extend | crates/api/ui/menu.js | `MenuControl` is the menu button of each Studio menu. Add content of more than one line for an item and for the button, a menu in the page flow, and the arrow keys of ADR 0337 item 8. Do not make a second menu component. |
| Menu styles | extend | crates/api/ui/styles.css | `.sort`, `.sort-menu`, `.menu-separator` and `.sort-mark` near line 2145. Add the classes of the mockup that it marks "new". |
| Host step model | extend | crates/api/ui/welcome.js | `hostStepModel` near line 88 gives `menu`, `rows` and `selected`. It gives the rows of the dropdown in place of the select options. |
| Host type rows | reuse | crates/api/ui/welcome.js | `HOST_ROWS` gives the title and the icon of each type. The second line of a dropdown row uses the title of its type. |
| Start sheet | extend | crates/api/ui/app.js | `StartSheet` near line 4740. Replace the `ChoiceSelect id="start-host"` and the type rows that always show. |
| Type row | reuse | crates/api/ui/app.js | `WelcomeRow` shows each type row, as now. |
| New host form | reuse | crates/api/ui/app.js | `AddHostForm` near line 1573 is the form of the selected type, as now. |
| Shell icons | reuse | crates/api/ui/app.js | The `Icon` component that `MenuControl` gets now. The dropdown uses the icon of each type and the check icon. |
| Menu tests | extend | crates/api/ui-tests/menu.test.mjs | Add the tests of the focus movement. |
| Welcome tests | extend | crates/api/ui-tests/welcome.test.mjs | The test near line 73 examines `hostStepModel`. Change it for the dropdown model. |

## Rules

1. Read `AGENTS.md`, ADR 0337, ADR 0122 items 1 to 4 and ADR 0260 item 6. Then read the code of the base components and the mockup.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. If the ADR and the code do not agree, stop and report.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. `menu.js`: add a pure function that gives the next focus index. Its inputs are the count of items, the indexes of the items that can get the focus, the current index and the key (`ArrowDown` or `ArrowUp`). It skips the other items, and it goes from the last item to the first and from the first item to the last. Add a pure function for the start index when the menu opens from its button: the checked item or the first item for Down, the last item for Up. Export the two functions.
2. `MenuControl` uses the functions of change 1 for each menu (ADR 0337 item 8):
    - On the closed button, Down and Up open the menu and put the focus on the start item. The key does not scroll the page.
    - In the open menu, Down and Up move the focus. A disabled item gets no focus.
    - Enter and Space on an item select it, as a click does. Escape keeps its behavior now.
    - A click on the button opens the menu as now. The focus stays on the button until the user presses an arrow key.
3. `MenuControl` gets two new options. Each existing call keeps its behavior when it does not give them.
    - An entry and the button can give content in place of a text label, for example an icon, a name and a second line. The accessible name of each item stays its text, so a screen reader reads the name and the second line.
    - An option opens the menu in the page flow. The menu then has `position: static`, and the content below it moves down. The horizontal shift of UI finding 121 does not apply to it.
4. `hostStepModel` gives a dropdown model when the user has connected file hosts. Each row has the ID, the name, the icon of its type and a second line "{type title} · {address}". The address is the public address of the file host, or the folder of a folder with no public address. The last row is **Connect a New File Host**, after a separator, with the second line "Folder, Nostr site, S3, SFTP or upload by hand" and a plus icon. With no connected file host, the model has no dropdown, and the first type row is selected, as now.
5. `StartSheet` step 2 with connected file hosts:
    - It shows the text of the step, the label "File host" and the dropdown in its closed form, with the first file host selected. It shows **Back** and **Make the Page**. The type rows and the form do not show.
    - The selected row has a check mark in the open menu.
    - When the user selects **Connect a New File Host**, the button shows "New file host" with the second line "Select a type below". Below the dropdown come the sub-heading "Type of the new file host", the type rows and the form of the selected type. No type row is selected at that time, and the form does not show until the user selects a type.
    - When the user selects a connected file host again, the type rows and the form go away.
6. `StartSheet` step 2 with no connected file host keeps its layout now: the type rows, the form of the first row and **Back**.
7. `styles.css`: add the classes that the mockup marks "new". Use the tokens of `styles.css` only. The dropdown fills the width of the form.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`. `node --check` on a `.js` file does not find template errors.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/api/ui-tests/`:

- `welcome.test.mjs`: with two connected file hosts, `hostStepModel` gives a dropdown with two file host rows. Each row has its line of type and address. **Connect a New File Host** comes last, after a separator. `selected` is null.
- `welcome.test.mjs`: with no connected file host, `hostStepModel` gives no dropdown, and `selected` is the type of the first row. On a server, it is `temporary`.
- `menu.test.mjs`: Down from the last item gives the first item. Up from the first item gives the last item. A disabled item is skipped in each direction.
- `menu.test.mjs`: the start index for Down is the checked item, or the first item that can get the focus. The start index for Up is the last item that can get the focus.

Visual, for the main session, with drive-ui:

- The start sheet with one connected file host and with three: the closed dropdown, the open menu in the page flow, and **Connect a New File Host** selected. Both themes, 1280 px and 390 px. The open menu is not cut by the scroll area of the sheet.
- Keyboard only: Tab to the dropdown, Down, Down, Enter selects the second file host. The same keys on the sort menu of People move the focus.
