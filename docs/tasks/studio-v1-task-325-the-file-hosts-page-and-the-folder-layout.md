# Studio v1 Task 325: The File Hosts Page And The Folder Layout

Decision: [ADR 0339](../adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 30. They come from UI finding 183 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows the File hosts page. The mockup text "use the address of this server" for the temporary area is not correct. ADR 0339 item 28 gives the text.

Status: not started. Start after task 324, because the card button **Check the Upload** uses the check of that task.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host card | extend | crates/api/ui/app.js | `HostCard` near line 3369 gets the primary button of ADR 0339 item 27, the ⋯ menu of item 29 and the layout select. |
| Hosts page | extend | crates/api/ui/app.js | `Hosts` near line 3553. |
| Menu control | reuse | crates/api/ui/menu.js | `MenuControl` is the ⋯ menu, with a separator before **Remove**. |
| Choice select | reuse | crates/api/ui/app.js | `ChoiceSelect` near line 1503 is the select "Folder layout" and the filter of **Show All Files…**. |
| Move all sheet | reuse | crates/api/ui/editor.js | `MoveAllSheet` near line 5790 is **Move All Releases…** of the menu. |
| Connector update | extend | crates/api/src/routes.rs | `update_connector` near line 1327 takes the layout and the final public address of the temporary area. |
| Host path | extend | crates/core/src/pipeline.rs | `release_path` near line 3067 gives the path of a file on a host. It gets the layout of the host and the stems of the artist and label pages (ADR 0339 items 22 to 24). |
| Real GUIDs | reuse | crates/core/src/pipeline.rs | `assign_real_guids` near line 1805 gives each feed its real GUID when its file host gets a public address (ADR 0122 item 8). |
| Host inventory | reuse | crates/core/src/inventory.rs | `scan` near line 178 gives the files of a host that Studio can read. |
| Feed list route | reuse | crates/api/src/routes.rs | `connector_feeds` near line 3225 is the pattern of the new route `GET /connectors/{id}/files`. |
| Host file list | new | crates/core/src/ | Searched `inventory.rs`, `library.rs`, `manual_upload.rs` and the routes in `routes.rs`. No function lists each file of a host with its feeds and its last check. Build it on `inventory::scan`, the library records and the upload records. |
| Upload check | reuse | crates/core/src/manual_upload.rs | The check of task 324 gives "On the site". |

## Rules

1. Read `AGENTS.md`, ADR 0339 items 22 to 30 and ADR 0287 items 20 to 32.
2. Read ADR 0122 items 5 to 15.
3. Read ADR 0299 for **Move All Releases…**. Then read the code of the base components.
4. Use each base component of the table. Do not make a changed copy of a component.
5. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
6. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. The collection keeps one folder layout for each file host. A new file host starts with "Label, artist and release folders". The migration that adds the column gives each existing file host "One folder for each release", and moves no file.
2. `release_path` gives the path of ADR 0339 items 22 to 24 for each layout. In "All files in one folder", a name that a different file has gets the hash name of ADR 0287 item 32.
3. The core finds if a file host has a public file (ADR 0339 item 26). A host with a public file refuses a change of the layout with a typed error.
4. A change of the layout with no public file moves each file of the host. The move copies each file and then deletes the old file. It stops at the first failure. A new run continues from the first file that is not at its new path. A `manual` file host that renames the files changes only its layout value.
5. `HostCard`: the select "Folder layout" with the path pattern of each value, the example paths below it, and the lock note of item 26.
6. `HostCard`: one primary button for its condition, and the ⋯ menu of ADR 0339 item 29. An item that does not apply is not in the menu.
7. The route `GET /connectors/{id}/files` and the sheet **Show All Files…** (ADR 0339 item 30). The groups are the folders. The columns are File, Size, "Used by" and "On the site". The filter has the three values of item 30.
8. The temporary area: **Edit** with the field "Final public address" and the text of ADR 0339 item 28. A saved address calls `assign_real_guids` for the feeds of the area. An empty address keeps the placeholders.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the `rust-dev` skill for each Rust change.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`, `cargo test` and `cargo clippy --all-targets -- -D warnings`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Core: a new file host gets "Label, artist and release folders". After the migration, an existing file host has "One folder for each release", and its paths do not change.
- Core: `release_path` gives the paths of one release with a label and one with no label, in each of the four layouts.
- Core: two files with one name in "All files in one folder" get two different paths.
- Core: a host with a public file refuses a change of the layout. A host with no public file moves its files. A move that fails at file 3 of 5 continues at file 3 in a new run.
- API: `GET /connectors/{id}/files` gives the groups, the columns and the filter of ADR 0339 item 30.
- API: a final public address on the temporary area gives each of its feeds a UUIDv5 GUID. With no address, the feeds keep their placeholders.
- UI model: for each condition of ADR 0339 item 27, the card gives one primary button. The menu items come in the sequence of item 29, with **Remove** last.
- `bash tools/gate.sh` passes.

Visual, for the main session, with drive-ui:

- The File hosts page with the ⋯ menu open, the layout select locked and not locked, and the example paths.
- **Show All Files…** with each filter value. **Edit** of the temporary area.
- Both themes, 1280 px and 390 px.
