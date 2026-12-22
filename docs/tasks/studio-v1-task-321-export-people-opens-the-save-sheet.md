# Studio v1 Task 321: Export People Opens The Save Sheet

Decision: no new ADR. This task corrects finding 163 of the [UI findings](../reviews/2026-11-23-ui-findings.md). [ADR 0305](../adr/0305-shell-and-navigation.md) items 104, 105 and 108 own the desktop app, its local routes and its downloads. ADR 0124 item 6 owns the name of a download.

Operator choice: 2026-12-12, through the orchestrator session. **Export People** opens the system save sheet, with the name and the Downloads folder in it. After the save, a short notice shows **Show in Folder**. No message box shows. The code commit changes ADR 0305 item 108 for this export, and item 105 for the two new local routes.

Main agent choice: 2026-12-12. The save sheet and **Show in Folder** use two local routes of the desktop app, as `POST /api/v1/choose-folder` does (ADR 0305 item 105). The page thus has no code for Tauri (item 104). The other downloads of the page keep item 108: the Downloads folder and the message box. The orchestrator can change this choice.

Status: built (`c29d4f7`, `1c221b5`).

## The Defect

1. **Export People** calls `downloadPeople` in `crates/api/ui/peoplepages.js` near line 170. The function reads `GET /api/v1/people/export` and clicks a link with `download="studio-people.json"`.
2. In the desktop app, `on_download` in `crates/desktop-app/src/main.rs` near line 446 puts the file in the Downloads folder with `downloads::free_path`. At the end, it shows a message box through `app.dialog().message(...)` with the text of `downloads::finished_message`.
3. The message box stops all work until the user clicks **OK**. The user cannot select the name or the folder, and cannot open the folder. On 2026-12-12, WebKitGTK gave the name "studio-people (1).json", not the planned name with " 2".

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Folder picker | extend | crates/desktop-app/src/main.rs | `options.folder_picker` near line 576 opens the dialog of `tauri-plugin-dialog` from an API route. Add `options.file_saver` in the same form, with `save_file`. |
| Desktop options | extend | crates/desktop/src/lib.rs | `folder_picker` near line 107. Add `file_saver` and `folder_reveal`, and give them to the router near line 337. |
| Router | extend | crates/api/src/lib.rs | The `FolderPicker` extension near line 202 adds `/choose-folder` only when the picker exists. Add the two routes in the same way. |
| Choose folder route | reuse | crates/api/src/routes.rs | `choose_folder` near line 7425 is the form of the two new routes. |
| People export | extend | crates/api/src/people.rs | `export_people`, the route `GET /people/export` near line 307 of `lib.rs`. The save route uses the same bytes and the same name. |
| Download place | reuse | crates/desktop-app/src/downloads.rs | `downloads_dir` gives the start folder of the save sheet. `free_path` gives the start name. |
| Opener | reuse | crates/desktop-app/src/main.rs | `tauri_plugin_opener` near line 383 and line 645. Use `reveal_item_in_dir` for **Show in Folder**. |
| Desktop mode | reuse | crates/api/ui/app.js | `inDesktopApp` near line 125. The page also needs to know that the save route exists. Use a field of the session answer, as for the folder picker, if one exists. |
| Notice | reuse | crates/api/ui/app.js | The `.notice` status element near line 6077. No new toast component. |
| UI tests | extend | crates/api/ui-tests/ | Add a test for the view model of the notice. |
| Router tests | extend | crates/api/src/tests.rs | The `choose-folder` tests near line 224 show how to test a route that exists only with a desktop option. |

## Rules

1. Read `AGENTS.md`, ADR 0305 items 103 to 108 and ADR 0124 item 6. Then read the code of the base components.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. The main session changes ADR 0305 items 105 and 108 in the code commit.
4. The page gets no Tauri command and no Tauri code (ADR 0305 item 104).
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. Add `POST /api/v1/people/export/save`. The route exists only when the desktop app gives `file_saver`. It opens the save sheet with the Downloads folder and the start name `studio-people.json`. When the name is in use, the start name comes from `free_path`. After the user selects a path, the route writes the export bytes to that path. It gives `{ "path": PATH, "name": NAME }`.
    - When the user closes the sheet with no path, it gives `{ "path": null }` and writes nothing.
2. Add `POST /api/v1/show-in-folder` with `{ "path": PATH }`. The route exists only when the desktop app gives `folder_reveal`. It accepts only a path that the save route of change 1 wrote in this run of the app. For each other path, it gives 404. It opens the file manager with the file selected.
3. In the desktop app, **Export People** calls the route of change 1. After a save, the People page shows a notice with `role="status"`: "Studio saved {name}." and the button **Show in Folder**. The notice has no **OK** button, and it does not stop work. The notice goes when the user leaves the page or saves again. When the user closes the sheet with no path, the page shows nothing.
4. In a browser and in the server mode, **Export People** keeps the download of now.
5. The export does not cause the message box of `on_download`. Other downloads keep the message box.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.
- Do not run the desktop app on the display `:0`. A check of the release binary runs on a private Xvfb (`tools/tauri-run.sh`).

## Acceptance Criteria

Mechanical, in `crates/api/src/tests.rs`:

- With no `file_saver`, `POST /api/v1/people/export/save` gives 404. With a test `file_saver` that gives a path, the route writes the bytes of `GET /people/export` to that path and gives its name.
- With a test `file_saver` that gives no path, the route writes nothing and gives `{ "path": null }`.
- `POST /api/v1/show-in-folder` gives 404 for a path that the save route did not write. For a saved path, it calls the test `folder_reveal` with that path.

Mechanical, in `crates/api/ui-tests/`:

- The view model of the notice gives "Studio saved studio-people.json." and the action **Show in Folder** for a save answer. It gives no notice for `{ "path": null }`.

Visual, for the main session, with the release binary on a private Xvfb:

- **Export People** opens the save sheet with `studio-people.json` and the Downloads folder.
- After the save, the notice shows, and no message box shows. **Show in Folder** opens the file manager at the file.
- The notice in the two themes and at 390 px.

## Implementation Checks

The checks passed on 2026-12-12:

- `cargo fmt` and `git diff --check`.
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test -p studio-api -p studio-desktop -p studio-desktop-app`.
- The three export tests passed again after the test compared the saved bytes.
- All 1,297 Node tests passed.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.
- The release app built with `cargo build --release -p studio-desktop-app`.

The release app ran on private Xvfb. The save sheet started in Downloads with `studio-people.json`.
The next save sheet offered `studio-people 2.json`.
After each save, the notice showed with no message box.
**Show in Folder** opened the file manager with the saved file selected.
Cancel removed the saved notice and wrote no second file.

The notice fit in the two themes at 390 px and 1280 px.

The browser check used test save answers. Navigation removed the notice, and **Show in Folder** sent the saved path.
`$edges()` found no defect. The fit checks at 390 px and 761 px found no defect.
The new UI functions contain no feed rule (ADR 0065).
