# Studio v1 Task 354b: The Files Sheet

Source: [UI finding 200](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 13 to 24 and 28, in the UI. [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) for the Files sheet and **Show in Folder**, [ADR 0207](../adr/0207-recipients-change-sets-and-wallets.md) items 24 to 33 for a change set, [ADR 0065](../adr/0065-the-core-applies-each-feed-rule.md), [ADR 0109](../adr/0109-images-and-audio-load-from-their-hosts.md) item 5 for a media ticket, musicindex ADR 0085 R-CONFIRM-1 and musicindex ADR 0065 for the fit.

Priority: after task 354a (be49038). The main session reviews, walks and commits the task.

Status: implemented. The visual checks and the inspection are open. The full gate has a walk harness error.

Main session choice, 2026-12-18: **Download** uses a media ticket, as each other download of Studio does. Task 321 showed that a page link to a blob does not save in the desktop app. A ticket download saves in the desktop app and gives **Show in Folder** (ADR 0339). Thus the route `GET /connectors/{id}/files/download` of task 354a changes to `POST /connectors/{id}/files/download` with `{ "path": ... }`, and it gives `{ "ticket": ... }`. The route `GET /media/download?ticket=` gives the bytes. The ticket holds the connector ID and the path, and no address (ADR 0109 item 5).

Main session choice, 2026-12-18: **New Folder…** makes a folder in the sheet only, on each file host (task 354a). The folder shows in the tree until the sheet closes. It stays when it gets a file.

Main session choice, 2026-12-18: a folder delete sends each file path of the folder to `POST /connectors/{id}/files/delete`. The confirmation sheet lists each file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Files sheet | extend | crates/api/ui/app.js | `HostFilesSheet` near line 3653. It reads `GET /connectors/{id}/files`, and it has the filter "Show" and the columns. `HostCard` opens it near line 3773. |
| File groups model | extend | crates/api/ui/hostcard.js | `hostFileGroups` near line 42 filters the files. Its tests are in crates/api/ui-tests/hostcard.test.mjs. Put each new model function of the sheet here. |
| Folder tree of paths | reuse | crates/api/ui/picker.js | `hostTree(files)` near line 90 builds a tree of folders from a flat list of paths. Extend it only if a new folder of the sheet needs it. |
| Picker tree view | reuse | crates/api/ui/editor.js | `PickerTree` and `pickerTreeRows` near lines 1196 to 1249 show a folder tree. Use the same view or its rows for the tree of the sheet and the folder sheet of "Move to Folder…". Do not make a second tree view. |
| Menu | reuse | crates/api/ui/menu.js | `MenuControl` near line 37. A separator is `{ separator: true }`, and a destructive item is `{ id, label, destructive: true }`. |
| Confirmation | extend | crates/api/ui/confirms.js | `CONFIRMS` and `askConfirm` (app.js near line 7588). The entry `deleteOldFilesNow` near line 19 has a list. Add one entry for the delete of files. |
| Part upload | reuse | crates/api/ui/app.js | `sendParts` near line 7323 sends each part. `POST /connectors/{id}/uploads` with `{ path, size }` starts an upload to a file host path (crates/api/src/uploads.rs `start_host_upload` near line 163). |
| Ticket download | extend | crates/api/src/media.rs | `Target` near line 43, the tickets and `GET /media/download`. Add one target for a file of a file host. `saveTicket` in app.js near line 231 saves it. |
| Download route | extend | crates/api/src/host_files.rs | `download` near line 57. Change it to give a ticket. |
| Refusal view | extend | crates/api/ui/editor.js | `MoveRefusal` near line 3524 shows `read_only` and `in_change_set` with a button. Extend it, or its pattern in one shared component, for `file_in_use` and `feed_file_move_refused` with **Open** for each feed. |
| Drag and drop | reuse | crates/api/ui/app.js | `catalogDropHandlers` near line 4542 and `useRowDrag` in editor.js near line 4206. Follow their pattern for a drag of a file row to a folder of the tree. |
| Narrow layout | reuse | crates/api/ui/styles.css | The existing sheet styles and the 390 px rules of musicindex ADR 0065. |

## Rules

1. Read `AGENTS.md` and ADR 0352 items 13 to 24 and 28. Read the API of task 354a in crates/api/src/host_files.rs and docs/tasks/studio-v1-task-354a-the-file-actions-of-a-file-host.md.
2. Use each base component of the table. Do not make a changed copy of a component.
3. No feed rule in the UI (ADR 0065). The API gives each action, each use of a file and each refusal. The UI shows them.
4. UI logic that a test examines goes into a model module with no Preact and no browser state (ADR 0042), in crates/api/ui/hostcard.js.
5. Each new UI file goes into the served file list in crates/api/src/ui.rs. Prefer no new UI file.
6. Each function works from the keyboard (ADR 0010). A button label uses title case. Each other text uses sentence case. Each control size and text size is a token.
7. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
8. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
9. Do not edit crates/api/src/tests/feed_check.rs or `.studio-dev/t354/`. A different agent makes the walk harness there.

## Work

1. **Download** (item 16): change the route of task 354a as the main session choice gives. The UI calls it and then `saveTicket`. Change the API tests of the download in crates/api/src/tests/host_layout.rs to the new form.
2. The sheet layout (items 13 and 14): the sheet keeps its name "Files · {host}", its filter "Show" and its columns. A folder tree is at the left, and the files of the selected folder are at the right. The tree starts with the folder of the public address of the file host. The current sheet shows all folders as sections. Replace that with the tree and one file list.
3. The narrow layout (item 18): at 390 px, a path line with a menu of the subfolders is above the file list. The tree does not show.
4. **Add Files…** and **New Folder…** (item 15): **Add Files…** opens the file selection of the system, with many files. Each file goes to the selected folder through the part upload. The API refuses a file with the name of an existing file. Show the error with its file name. **New Folder…** asks for a name in a sheet and adds the folder to the tree (main session choice).
5. The menus **⋯** (item 16): each file row has "Rename…", "Move to Folder…", "Download", a separator and "Delete…". Each folder of the tree has "Rename…", a separator and "Delete…". The root has no menu. Use the `actions` of the list answer: with `rename_and_move` false, no "Rename…" and no "Move to Folder…". With `folders` false, no tree (item 23). A `manual` file host has no button and no menu (item 24).
6. "Rename…" (items 19, 20 and 28): a sheet with a name field that starts with the current name. A file rename calls `POST /connectors/{id}/files/move`. A folder rename calls `POST /connectors/{id}/folders/move`. A name with `/` is not a name: the field shows the error and the button stays off.
7. "Move to Folder…" (item 17): a sheet with the folder tree. The selected folder and **Move** call `POST /connectors/{id}/files/move`. A drag of a file row to a folder of the tree gives the same call. The drop target shows that it takes the drop (ADR 0125).
8. The answer of a move: the API gives `moves`, `feeds` and `change_set`. With no feed, the list reads again. With feeds, a notice in the sheet says that the address changes in each named feed, and that Review writes it. The notice has **Open** for each feed, or **Open Changes** for a change set, as `MoveRefusal` does. The drafts change in the app state, as after the route `POST /feeds/{id}/file-address` of task 352.
9. "Delete…" (item 21): `askConfirm` with the list of the files. Then `POST /connectors/{id}/files/delete`. A refusal `file_in_use` names each feed of `details.feeds` with **Open**. A refusal `feed_file_move_refused` shows its message and **Open** for each feed.
10. Each action shows its busy state and each error with `ErrorNotice` (ADR 0222).
11. Add Node tests for each new model function in crates/api/ui-tests/hostcard.test.mjs.

## Constraints

- Write comments and UI text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. The UI words come from `../musicindex/docs/glossary.md`. A UI text names a connector "file host".
- No feed rule in the UI (ADR 0065).
- A destructive button is the first button of its row (ADR 0193). A confirmation is a sheet of Studio (musicindex ADR 0085 R-CONFIRM-1).
- Check each UI module with a `.mjs` copy: `node --check` misses template errors in `ui/*.js`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`, `cargo test -p studio-api` and `bash tools/gate.sh`.

## Acceptance Criteria

Mechanical:

- A Node test: the model gives the folder tree of a list, with a new folder of the sheet that has no file.
- A Node test: the model gives the files of a selected folder, with the filter "Show".
- A Node test: the model gives the items of the file menu and the folder menu for each set of `actions`: all actions, Blossom (no rename and move, no folders) and `manual` (no item).
- A Node test: the model gives the new path of a rename and of a move to a folder, and refuses a name with `/` or an empty name.
- A Node test: the model gives each file path of a folder for a folder delete.
- A Node test: the model gives the folder path line and its subfolders for the narrow layout.
- A Node test: the confirmation entry for a delete lists each file.
- An API test: `POST /connectors/{id}/files/download` gives a ticket, and `GET /media/download?ticket=` gives the bytes and the file name. The ticket holds no address.
- An API test: the download route refuses a `manual` file host and a path that is not plain.
- The existing tests pass, or a test changes only where this task changes the route. The report names each changed test.

`bash tools/gate.sh` passes.

Visual (the main session does these checks in the walk harness of `.studio-dev/t354`):

- The sheet at 1280 px and 390 px, in the dark and the light theme. The tree and the file list at 1280 px. The path line and its subfolder menu at 390 px.
- An open menu **⋯** of a file and of a folder, at 1280 px and at 390 px.
- A drag of a file row to a folder of the tree, with the drop mark.
- The sheets "Rename…", "Move to Folder…", "New Folder…" and the delete confirmation.
- The notice after a move of a used file, and the refusal of a delete of a used file.
- `$edges()` and the fit check at 390 px and 761 px give no finding.

## Implementation, 2026-12-18

The Files sheet has a folder tree, a file list and a path line for the narrow layout.
The shared picker tree also serves the sheet **Move to Folder…**.
New folders stay in the sheet until it closes.
The file menus use the actions from the API.

The sheet supports part uploads, file downloads, file and folder renames, file moves and file deletions.
The delete confirmation lists each file.
A move result names each changed feed or gives **Open Changes** for its change set.
A refusal names each feed with **Open**.
The app reads the changed drafts and the collection again after a move.

The download route uses POST and gives a media ticket.
The ticket holds the file host ID and the relative path, with no address.
The media route reads the file without the workspace lock.

Changed API tests:

- `host_file_download_gives_the_bytes_and_file_name`
- `host_file_download_does_not_hold_the_workspace_lock`
- `host_file_blossom_actions_keep_records_between_requests`

New Rust tests:

- `host_file_download_refuses_manual_and_non_plain_paths`
- `host_file_ticket_holds_only_the_host_and_relative_path`

Seven new Node tests cover the tree, filters, menus, paths, folder deletion, path line and confirmation.
The sheet list has an entry for the new action sheet.

Checks:

- All 1,398 UI model tests passed.
- The last model check passed 51 tests.
- The focused Rust check passed 14 tests.
- Each changed UI module passed its syntax check through an `.mjs` copy.
- `cargo clippy --workspace --lib --bins -- -D warnings` passed.
- The ADR link guard and the document link check passed.
- `git diff --check` passed.

The full API check passed 710 tests. The favicon check and the Clippy stop came from work outside this task. The main session corrected both before the gate.

## Review And Corrections, 2026-12-18

An independent review (`gpt-6-astra`, effort `high`) found two defects. The main session confirmed and corrected each one:

1. A folder move can change drafts before a later file fails. The sheet now reads the app state again after a failed move, and then gives the move error. With no answer, `fileMovesChanged` loads the open draft again, because `prepareFileMove` saved its edits before the move.
2. After a delete, the selected folder can be a folder with no file left. The sheet now reads the list again and selects the nearest folder of the new tree.

The walk found two more defects. The main session corrected them:

3. An old refusal stayed above the notice of a later move. `useAction` now gives `clear`, and a move clears the old error of the sheet.
4. While the delete confirmation was open, the sheet said "Reading the file list…". The status line now shows only with a progress text or before the first list.

## Walk, 2026-12-18

The main session ran the walk harness of `.studio-dev/t354` (steps in `walk2.json`). Each visual criterion passed:

- The sheet at 1280 px, 761 px and 390 px, in the dark and the light theme. The tree and the file list at 1280 px. The path line and the menu **Folders** at 390 px.
- The menu **⋯** of a file and of a folder at 1280 px and at 390 px. A selected menu item closes its menu.
- A drag of `notes.txt` to the folder `Old` shows the drop mark, and the drop moves the file.
- The sheets "Rename", "Move to folder" and "New folder", and the delete confirmation with each file.
- The delete of a used file gives the refusal with **Open**. The move of a used file gives the notice with **Open Changes**. The file stays on the file host until the write (Work item 5 of task 354a).
- `$edges()` and the fit check at 390 px and 761 px gave no finding.

Notes on the walk method: a synthetic `click()` sends no `pointerdown`, so a menu stays open until the walk sends a `pointerdown`. A `dragover` must be in a step after the `dragstart`, because the handler reads the `drag` state of the last render.

Open: a drag with a real mouse in the desktop app. The walk sends synthetic drag events.
