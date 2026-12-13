# Studio v1 Task 323: The Start Sheet And One File Host Picker

Decision: [ADR 0338](../adr/0338-the-welcome-page-and-the-first-steps.md) items 4 to 14, and [ADR 0339](../adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 1 to 9. They come from UI findings 178 to 180 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows rows 1 and 2. The main session gives the screenshots of the canvas to the delegate when it asks.

Status: not started.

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
