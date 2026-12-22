# Studio v1 Task 324: One Upload Sheet And Show In Folder

Decision: [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 21. They come from UI findings 181 and 182 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows the upload sheets. The main session gives the screenshots of the canvas to the delegate when it asks.

Status: built. The orchestrator ran the gate and the upload sheet walks d1 to d4 at 1280 px and 390 px in both themes. Human checks open: the native **Show in Folder** and the download notice in the Tauri app, and an upload to a real host.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Save notice | extend | crates/api/ui/people.js | `peopleExportNotice` near line 2870 gives "Studio saved {name}." with **Show in Folder**. Move it to a shared module, and People uses that module (ADR 0339 item 13). |
| Saved paths | extend | crates/api/src/people.rs | `SavedExports` and `show_in_folder` near line 1235. The route accepts each path that a save route or the download handler wrote (ADR 0339 item 12). |
| Desktop downloads | extend | crates/desktop-app/src/downloads.rs | `finished_message` near line 40. The download handler sends the saved path to the page in a DOM event, in the place of the message box. |
| Desktop message box | extend | crates/desktop-app/src/main.rs | The `MessageDialogButtons::Ok` box near line 475 after a download goes away. |
| Upload sheet | extend | crates/api/ui/editor.js | `ManualUploadSheet` near line 2687 becomes the one sheet "Upload it yourself · {host}". Do not make a second sheet. |
| Upload sheet model | extend | crates/api/ui/manualupload.js | `MANUAL_UPLOAD_TEXT` and the row model. Add the model of step 1 with one address box, and the model of **Check**. |
| Review write button | extend | crates/api/ui/editor.js | The label near line 2666. **Upload by Hand…** becomes **Upload It Yourself…**. |
| Upload session core | extend | crates/core/src/manual_upload.rs | `files`, `apply_addresses`, `paste`, `accept` and `check_address` near line 92. Add the match of many addresses by SHA-256, and the check of a site that keeps the names. |
| Address route | extend | crates/api/src/routes.rs | `check_manual_upload_address` near line 6225. Add a route that takes the text of the address box. |
| Write result | extend | crates/api/ui/writeresult.js | `writeResult` near line 7. A folder file host opens the upload sheet after the write. |
| .zip writer | new | crates/core/src/ | Searched the workspace `Cargo.toml` files, `Cargo.lock` and `~/build/musicindex-lib`: no crate writes a .zip file. Add the crate `zip` 2.x with `ZipWriter::new_stream` and the method STORE, with default features off. |
| Upload tests | extend | crates/api/ui-tests/manualupload.test.mjs | The tests of the sheet model. |

## Rules

1. Read `AGENTS.md`, ADR 0339 items 10 to 21 and ADR 0293 items 12 to 36.
2. Read ADR 0305 items 105 and 108 and ADR 0204 item 43. Then read the code of the base components.
3. Use each base component of the table. Do not make a changed copy of a component.
4. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. The shared save notice (ADR 0339 items 10 to 13). People uses it with no change of its behavior.
2. The desktop download handler gives the saved path to the page, and the page shows the notice. The message box with only OK goes away. The route `POST /api/v1/show-in-folder` accepts that path.
3. The upload sheet for a site that keeps the names (ADR 0339 items 15 and 16): **Show in Folder** on the desktop, **Download as .zip** on a server, and **Check**. **Check** reads each changed file at its public address and compares the SHA-256. The result line is "{n} of {m} match", and each file that does not match has "Not at its address yet". With no public address, the sheet has the text of item 16 and **Edit**.
4. On a server, a full match of **Check** records the write, as ADR 0293 item 20 does.
5. The upload sheet for a site that renames the files (ADR 0339 items 17 to 19). Step 1 has **Save {n} Files** and **Show in Folder** on the desktop, or **Download as .zip** on a server. It has one address box. The core reads each address, and finds its file by the SHA-256.
6. An address that matches no file gets the line "This address matches no file of this release" with **Paste Again**. **Use It Anyway** gets a select menu of the files that have no address yet.
7. Step 2 is the feed row of ADR 0293 items 18 to 22, with no change.
8. The .zip route gives a stream with each new file of the upload. The path of each entry is the path that `planned_path_on` gives (ADR 0339 item 24, task 325 part a). Studio does not keep the .zip file.
9. A folder file host opens the upload sheet after the write, in the place of the write result with only the address.
10. Each text "Upload by hand" of the sheet and of Review becomes "Upload it yourself" (ADR 0339 item 14).

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the `rust-dev` skill for each Rust change.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`, `cargo test` and `cargo clippy --all-targets -- -D warnings`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- `manualupload.test.mjs`: the sheet model for the two kinds and the two shells gives the buttons and the texts of ADR 0339 items 15 to 18.
- Core: three addresses in a different sequence match their three files by SHA-256. An address with unknown bytes gives "no file". A changed file can take **Use It Anyway** with the selected library file.
- Core: **Check** with 7 files, of which 6 match, gives 6 of 7 and names the file that does not match.
- Core: the .zip stream unzips to the files of the upload, at the paths that `planned_path_on` gives. Each entry uses STORE.
- API: `POST /api/v1/show-in-folder` accepts a path that the download handler recorded, and refuses a different path.
- `bash tools/gate.sh` passes.

Visual, for the main session, with drive-ui:

- The upload sheet of each kind, on the desktop and on a server, before and after **Check**, and with one address that matches no file.
- The notice after a save on the desktop.
- Both themes, 1280 px and 390 px.

## Corrections after the review of 2026-12-13

The main session examined each finding in the code. Correct items 11 to 17. Add a test for each item where the item names one.

11. **Show in Folder** accepts only a path that Studio saved. `get_manual_upload_session` (crates/api/src/routes.rs, near line 6216) records `root.join(feed.path)`. A feed path that is absolute or has `..` gives a path outside the root. Record the path only when it is in the root of the file host, after `canonicalize` of the two paths. API test: a local feed with an absolute path gives a session, and `POST /show-in-folder` with that path gives 404.
12. A feed with no release folder also gives its .zip and its **Check**. `package` (crates/core/src/manual_upload.rs, near line 1352) gives `RowNotFound` when `row.folder` is `None`. A page with no media file has no folder. Read the folder only for a file row. Core test: an artist page with no folder and no media file gives a package with only the feed file.
13. Two files with the same bytes each get their address. `paste_addresses` (near line 1301) takes the first row with the same SHA-256, also a row that is `checked` or `accepted`. Use the first row with that SHA-256 that has no address. Core test: two files with the same bytes and two addresses give two matched rows.
14. **Check** includes each file that the write copies to the folder. `folder_package` (near line 1494) uses `diff.files`, which has only `Upload` operations. Use each operation of the diff with the type `Upload` or `Copy` that puts a file on that file host. Core test: a release that moves to a local file host records its copied files, and **Check** reads them.
15. The notice after a desktop download is in the window and can get input. `DownloadNotice` (crates/api/ui/app.js, near line 7072) is after the shell, which fills the window, so the notice is below the window. When a modal sheet is open, the page outside the sheet cannot get input. Show the notice in a fixed position at the bottom of the window. When a modal dialog is open, show the notice in the topmost open dialog. Use the existing notice classes and tokens. Do not add a new color.
16. **Show in Folder** shows only when the shell can open the file manager. The browser UI of `studio-desktop` has `save_folder`, but no `/show-in-folder` route, so the button gives 404. The session gives `show_folder: true` only when the route exists (`files.folder_reveal` in crates/api/src/lib.rs). `uploadSheetModel` and `SaveNotice` use that value. With no `show_folder`, the sheet still has **Save {n} Files** to the upload folder. UI test: the model with `save_folder` and no `show_folder` has no **Show in Folder**.
17. `SaveNotice` (crates/api/ui/savenoticeview.js) clears its error when `saved` changes. Use `useAction` of app.js, which People used before this task, in the place of the new error state. UI test or a direct check of the source is enough.

Operator choice, 2026-12-13: item 15 puts the notice in the open dialog, because a modal dialog makes the rest of the page inert. Item 16 hides the button. It does not add a route to `studio-desktop`.
