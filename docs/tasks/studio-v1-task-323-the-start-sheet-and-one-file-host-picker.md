# Studio v1 Task 323: The Start Sheet And One File Host Picker

Decision: [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) items 4 to 11 and 29, and [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 1 to 9. They come from UI findings 178 to 180 of the [UI findings](../reviews/2026-11-23-ui-findings.md). In the text below, ADR 0122, ADR 0338 and ADR 0339 are archived ADRs and keep their old item numbers. The item map of ADR 0381 gives the new item.

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows rows 1 and 2. The main session gives the screenshots of the canvas to the delegate when it asks.

Status: built, with corrections 12 to 19. The visual check passed on 2026-12-13. The operator check of ADR 0338 is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Menu control | extend | crates/api/ui/menu.js | `MenuControl` has the arrow keys, content of two lines and the menu in the page flow (task 322). Add headed groups. The shared picker is a wrapper of it, not a second menu. |
| Choice select | reuse | crates/api/ui/app.js | `ChoiceSelect` near line 1503 stays the select menu of each form field, for example "Does your site keep your folder and file names?". |
| Welcome model | extend | crates/api/ui/welcome.js | `PATHS` near line 36, `welcomeSteps` near line 65, `hostStepModel` near line 93, `HOST_ROWS` and `hostTypeOptions` near line 133. They give the steps, the picker groups and the types. |
| Start sheet | extend | crates/api/ui/app.js | `StartSheet` near line 4740. Step 2 uses the picker, and the label and publisher paths get step 3. |
| New host form | extend | crates/api/ui/app.js | `AddHostForm` near line 1582. It gets the form of "Upload it yourself" and **Choose Folder…**. |
| Feed forms | extend | crates/api/ui/app.js | `MakeFeedForm` near line 1818 and `AddFeedForm` near line 2003. Their select of the file host becomes the picker. |
| Move sheets | extend | crates/api/ui/editor.js | `MoveReleaseSheet` near line 5705 and `MoveAllSheet` near line 5790. Their select of the file host becomes the picker. |
| Icon tile | reuse | crates/api/ui/app.js | `WelcomeRow` near line 4728 has the gray tile with a line icon. The picker rows use the same tile class. |
| Shell icons | extend | crates/api/ui/app.js | `ICONS` near line 2377 has `hard-drive` and `circle-dashed`. Add `upload`, `cloud` and `folder` if they are not there, from Lucide, and the bolt path of `~/build/musicindex-assets/icons/custom/nostr.svg` as `nostr`. |
| Folder dialog | reuse | crates/api/src/lib.rs | `POST /api/v1/choose-folder` of the desktop router. The first-run library sheet in `app.js` shows the call. |
| New feed route | reuse | crates/api/src/routes.rs | `new_album_feed` near line 2207 (`POST /feeds/new`). **Make the Pages** calls it two times. |
| Manual host | extend | crates/core/src/connector.rs | `MANUAL_KIND`, `ManualHostConfig` and `ManualHost` near line 257. Add the mode for a site that keeps the names, with a public folder address (ADR 0339 item 8). |
| Welcome tests | extend | crates/api/ui-tests/welcome.test.mjs | Add the tests of ADR 0338 "How This Decision Is Checked". |
| Menu tests | extend | crates/api/ui-tests/menu.test.mjs | Add the tests of the headed groups. |

## Rules

1. Read `AGENTS.md`, ADR 0338 and ADR 0339 items 1 to 9.
2. Read ADR 0337 items 7 and 8, ADR 0293 items 1 to 11 and ADR 0122 items 5 to 15. Then read the code of the base components.
3. Use each base component of the table. Do not make a changed copy of a component.
4. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. `menu.js`: an entry can be a group heading. A heading gets no focus, and the arrow keys skip it.
2. A shared picker component, in a new module `crates/api/ui/hostpicker.js`, wraps `MenuControl` (ADR 0339 items 1 to 4). Its input is a list of groups. Each row has the icon, the name and the second line. A pure function gives the rows for each place: `start` (two groups), `types` (types only) and `hosts` (connected file hosts only).
3. `welcome.js`: the types of ADR 0339 item 5, in that sequence, with the icon and the line of each shell. The types "Folder on this computer" and "Upload by hand" go away as rows. `hostStepModel` gives the groups and the start value of ADR 0338 items 7 and 8.
4. `welcome.js`: `PATHS` and `welcomeSteps` give the step names of ADR 0338 item 4. They also give the texts of step 3 (items 11 and 12).
5. `StartSheet` step 2 (ADR 0338 items 6 to 10): one picker "File host". The form of a selected type shows below the closed picker. The primary button connects the file host when a type is selected, and then makes the page or goes to step 3.
6. `StartSheet` step 3 (ADR 0338 items 11 to 14): the label sheet and the publisher sheet. **Make the Pages** calls `POST /feeds/new` for the page of the sheet, then for the page of step 3. When the second call fails, the sheet stays open with the error and **Try Again**. **Try Again** repeats only the second call.
7. `AddHostForm`: the form of "Upload it yourself" (ADR 0339 items 6 to 9). On the desktop, "Yes" gives a folder file host, and "No" gives a `manual` file host with a Folder field. On a server, "Yes" gives a `manual` file host that keeps the names, with the public folder address. On a server, "No" gives a `manual` file host as now. Each Folder field on the desktop has **Choose Folder…**.
8. `connector.rs`: `ManualHostConfig` gets the mode that keeps the names, and the public folder address. A host in that mode gives the public address of each file from the folder address and the path. A feed on it gets the UUIDv5 GUID, or a placeholder with no address, as on a folder file host. Existing `manual` file hosts keep their behavior.
9. On the desktop, a `manual` file host with a Folder saves the files of each upload into that folder. The upload sheet itself is task 324.
10. `MakeFeedForm`, `AddFeedForm`, `MoveReleaseSheet` and `MoveAllSheet` use the picker with the connected file hosts.
11. `styles.css`: the classes of the picker. Use the tokens of `styles.css` only. The icons have one color (ADR 0339 item 4).

## Corrections after the review of 2026-12-13

The first diff passed the gate and the visual check. The independent review found these defects. Do each item, and add a test for each mechanical item. The second review found items 18 and 19.

12. The first upload of a new feed on a `manual` file host that keeps the names. The new feed gets its public address when Studio makes it. `manual_upload::start` then reads that address, and `check_live` stops with a read failure (404) or with "changed". When the feed is not on the host yet, the session must not need a live feed. Find the signal in the draft or the collection, for example an empty draft base. Do not change the behavior of a feed that is on the host already. Test: a new feed on such a host starts a session with no web read.
13. The upload rows of a `manual` file host that keeps the names. `manual_upload::files` (near line 185) takes only files with a placeholder address. On a host that keeps the names, each planned address is a real address, so a new track gets no upload row. On such a host, a file gets a row when its planned address is in the feed and Studio has no record that the file is on that host at that address. Use the existing record (the kept path of task 325 part a, or the checked rows of the session). If no record fits, stop and report. Do not add a table. Test: a track that is imported into a feed on such a host gets a row, and the row goes away after the check passes.
14. Step 3 after the first page exists (welcome.js `makeWelcomePages`, app.js step 3). When the second request fails, the name field and the role select stay editable, **Back** stays disabled, and **Skip for Now** shows. **Skip for Now** closes the sheet with the first page. **Try Again** sends the name that is in the field now, and makes only the second page. Test the model of `makeWelcomePages` with a parent and a changed name.
15. **Edit** of a `manual` file host that keeps the names shows the field "Public address of the folder (recommended)". The field has the hint of ADR 0339 item 7. The save body sends `base_url`. The route `set_connector_base_url` accepts it already. Other `manual` file hosts keep the form that they have now.
16. `LocalHostForm` has no caller that a user can reach now, because no type row is `local`. Delete it. `ManualHostForm` shows the errors `invalid_config` and `folder_not_found` on the Folder field with `splitError`, as `LocalHostForm` did.
17. Two native file host selects remain (ADR 0339 items 1 and 2): the File hosts tab of the file picker (editor.js near line 1177) and "Move to a file host" in Review for a feed that Studio cannot write (editor.js near line 2620). Use `HostPicker` with `hostPickerGroups('hosts', ...)` in both places. Keep the label texts.

18. On a `manual` file host that keeps the names, the address of each file is known: it is the planned address. A pasted address that is not the planned address does not pass the check. The check gives an error with its own code, and the row tells the user to upload the file to the planned address. The address field of the row starts with the planned address. Hosts that rename files keep their behavior. Test: a pasted different address with the same bytes does not pass, and the feed keeps the planned address.
19. An accepted file (**Use It Anyway**) on a `manual` file host that keeps the names does not come back as an open row in the next session. `manual_host_file_matches` compares the hosted hash with the library hash, and these differ for an accepted file. The `sha256` of a library file row can change in place (`set_library_file_local`, after a download). So the record keeps the library hash too. Operator choice, 2026-12-13: a migration adds the nullable column `library_sha256` to `manual_host_files`. `put_manual_host_file` writes the library hash of the file at the time of the check or the acceptance. `manual_host_file_matches` compares the library hash of the file now with `COALESCE(library_sha256, sha256)`. A row from before the migration keeps the comparison that it has now. Test: after **Use It Anyway** and a feed write, a session for a title change has no row for that file. A second test: when the library hash changes, the file gets a row again.

Operator choices for the other findings, 2026-12-13:

- **Save File** replaces a file at the same path in the upload folder of the host. That folder belongs to the file host. No change.
- The text "Studio saved PATH." in the upload sheet stays until task 324 replaces it with the shared notice and **Show in Folder**.
- ADR 0338 item 5 (an optional picture in step 1) is not built, before or after this task. It is not in this task. Task 326 builds it.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`. `node --check` on a `.js` file does not find template errors.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`, and `cargo test -p studio-core` for change 8. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/api/ui-tests/` and the core tests:

- `welcome.test.mjs`: each check of ADR 0338 "How This Decision Is Checked".
- The picker rows of each place: `start` with no connected file host gives one group "Add a new one". `start` with two file hosts gives two groups. `types` gives only types, and `hosts` gives only connected file hosts.
- The types for the desktop and for a server, in the sequence and with the icons of ADR 0339 item 5.
- The form model of "Upload it yourself" gives the kind, the fields and the hint of ADR 0339 items 6 to 9. The test examines each value and each shell.
- `menu.test.mjs`: the arrow keys skip a heading.
- Core: a `manual` file host that keeps the names gives the public address of a file and a UUIDv5 GUID for a new feed. With no folder address, the feed gets a placeholder GUID.

Visual, for the main session, with drive-ui:

- Step 2 with no file host and with two, closed and open. Step 2 with "Upload it yourself" selected, for each value. Step 3 of the label sheet and of the publisher sheet.
- The picker in **Add a File Host**, the form that makes a feed and **Move All Releases…**.
- Both themes, 1280 px and 390 px. The open menu is not cut by the scroll area of a sheet.
