> Archived: superseded by [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) on 2026-12-23. ADR 0376 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0337: One File Host Dropdown In The Start Sheet And Arrow Keys In Each Menu

- Status: Superseded by ADR 0376
- Date: 2026-12-12
- Owner: operator
- Proposed: 2026-12-12 by the main agent session, from UI finding 165 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The mockups are in `.studio-dev/mockup-f165/` (not in Git).
- Operator decision: 2026-12-12, through the orchestrator session. The operator confirmed the dropdown mockup as drawn, with the menu in the page flow. The operator also asked for Up and Down arrow movement in each Studio menu.
- Changes: [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) item 4. The sentence "With a connected file host, the step also shows a select menu of the connected file hosts." is replaced by items 1 to 5 of this ADR.
- Changes: [ADR 0260](0260-the-welcome-page-and-the-first-steps.md) item 6. The sentence "They also give the select menu of the connected file hosts." is replaced by "ADR 0337 gives the dropdown of the connected file hosts."
- Uses: [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) items 1 to 3 and 9 for the type rows and the row that is selected at the start. [ADR 0365](../../adr/0365-file-host-connectors.md) for the form of each type. [ADR 0374](../../adr/0374-interface-components.md) for the menu styles.
- Bar: crosses modules (the shared menu control, the Welcome model and the start sheet). An agent can put back the select of ADR 0122 item 4 by mistake without this record.
- Changed by: [ADR 0338](../../adr/0338-the-welcome-page-and-the-first-steps.md) items 6 to 9, on 2026-12-13. Items 1 to 6: step 2 has one picker with the groups "Your file hosts" and "Add a new one". Items 7 and 8 do not change.

## Context

- Step 2 of the start sheet, "Where it lives", has two choosers for one choice. With a connected file host, it shows a select of the connected file hosts and below it the five rows of the file host types. A click on a type row opens its form, but the select continues to show the connected file host (UI finding 165).
- The other places that select a file host have one chooser only: the add forms of a feed, the file picker and Review.
- `MenuControl` in `crates/api/ui/menu.js` is the menu button of each Studio menu. It closes on Escape and on a click out of the menu. It has no arrow key movement.
- A sheet has its own scroll area. A menu that opens above the content of a sheet can go out of that area, and the scroll area then cuts it.

## Decision

### The File Host Dropdown

1. With one or more connected file hosts, step 2 shows one dropdown with the label "File host". The type rows do not show at the start.
2. The dropdown button shows the selected file host in one tall row: the icon of its type, its name, and below the name the type and the address, for example "Folder on this computer · ~/musicindex/pages". A chevron is at the right.
3. The menu has one row for each connected file host, in the same form as the button, with a check mark at the selected row. A separator and the row **Connect a New File Host** come last. Its second line is "Folder, Nostr site, S3, SFTP or upload by hand".
4. A connected file host is selected at the start, as before (ADR 0122 item 4). When the user selects a connected file host, the step shows nothing more than the dropdown and the buttons.
5. When the user selects **Connect a New File Host**, the button shows "New file host" with the second line "Select a type below". Below the dropdown come the sub-heading "Type of the new file host", the type rows of ADR 0122 items 2 and 3, and the form of the selected type. The primary button stays off until the user selects a type.
6. With no connected file host, step 2 has no dropdown. It shows the type rows and the form of the first row, as before (ADR 0122 items 1 to 3).

### The Menu Control

7. `MenuControl` is the dropdown of items 1 to 5. Studio does not make a copy of it. It has these three extensions:
   - An item can show content of more than one line, for example an icon, a name and a second line.
   - A menu can open in the page flow. It then pushes the content below it down and does not go over it. The file host dropdown uses this, because it is in a sheet.
   - Up and Down arrow keys move the focus between the items (item 8).
8. In each Studio menu, the arrow keys work as follows:
   - On the menu button, Down opens the menu and puts the focus on the checked item. With no checked item, the focus goes to the first item. Up opens the menu and puts the focus on the last item.
   - In an open menu, Down puts the focus on the next item, and Up puts it on the item before. A disabled item, a separator and a heading get no focus. After the last item, Down goes to the first item. Before the first item, Up goes to the last item.
   - Enter and Space select the item that has the focus, as a click does. Escape closes the menu and puts the focus on its button, as before.

## Acceptance Criteria

Mechanical:

- A Node test: with connected file hosts, the model of step 2 gives a dropdown with one row for each file host. **Connect a New File Host** comes last, after a separator. The model gives no type rows until **Connect a New File Host** is selected (items 1 to 5).
- A Node test: the model of step 2 with no connected file host gives no dropdown and the type rows, with the first row selected (item 6).
- A Node test: a pure function of the menu gives the next focus index for Down and Up. It skips disabled items, and it goes from the last item to the first and from the first item to the last (item 8).
- A Node test: the start index on the menu button is the checked item or the first item for Down, and the last item for Up (item 8).

Visual:

- The start sheet with one connected file host and with three: the closed dropdown, the open menu in the page flow, and **Connect a New File Host** selected with the type rows. Both themes, 1280 px and 390 px. The open menu is not cut by the scroll area of the sheet.
- A walk with the keyboard only: Tab to the dropdown, Down, Down, Enter. The second file host is selected. The same walk on one other Studio menu, for example the sort menu of People.

## Consequences

- The start sheet has one chooser for the file host. A connected file host gives a short step with two buttons.
- Each Studio menu gets arrow key movement from one change in `MenuControl`.
- A menu in the page flow makes the sheet longer while it is open. The sheet can then scroll (ADR 0214).

## Options Not Chosen

- Option 1 of finding 165: one list of rows, with the connected file hosts first and **Connect a New File Host** last. It makes the step tall with many file hosts, and it is not a dropdown as in the other places.
- Option 2 of finding 165: the select stays, and its last option is "New File Host…". A native select cannot show the type and the address of each file host on a second line.
- A menu that opens over the content of the sheet. The scroll area of the sheet cut it in the mockups.
