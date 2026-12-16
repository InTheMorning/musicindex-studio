# Studio v1 Task 326: The Picture Of Step 1

Decision: [ADR 0338](../adr/0338-the-welcome-page-and-the-first-steps.md) item 5, the optional picture of step 1 of the start sheet. [Task 323](studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md) built items 4 to 14 without the picture. The operator choice of task 323 gives the picture a task of its own.

Status: built (2026-12-15).

## Technical Choices

ADR 0338 item 5 gives only "an optional picture". The main session made these choices. The operator can change them before the work starts.

- An upload needs a feed, and step 1 comes before the file host. So step 1 keeps the selected file in the memory of the sheet. Studio sends the file after `POST /feeds/new` makes the page of the sheet.
- The picture goes into the channel `image` of the page of the sheet, the same value that `CoverField` sets. The file goes to the release folder of that page. The file host gets the file at the first write, through Review (ADR 0007).
- The sequence of the requests is: the page of the sheet, then the picture, then the page of step 3.
- When the send of the picture fails, the page of the sheet stays. The sheet shows the error with **Try Again**, as ADR 0338 item 14 does for the second page. **Try Again** repeats only the steps that did not complete. **Skip for Now** of step 3 does not skip the picture.
- The page of step 3 gets no picture. Item 5 is for step 1 only.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Start sheet | extend | crates/api/ui/app.js | `StartSheet` near line 4813. Step 1 gets the picture row. **Back** from step 2 keeps the picture. |
| Welcome pages | extend | crates/api/ui/welcome.js | `makeWelcomePages` near line 135 makes the pages and keeps the made page for a retry. It gets a `picture` step between the two pages, with the same retry rule. |
| Upload in parts | reuse | crates/api/ui/app.js | `sendInParts` near line 265 sends the file to the release folder of the new page. |
| Upload options | reuse | crates/api/ui/picker.js | `uploadOptions('cover', model)` near line 226. |
| Drop and kind check | reuse | crates/api/ui/picker.js | `dropResult` near line 171 refuses a file that is not an image before the sheet keeps it. `acceptsFile` and `wrongKindText` near line 157 examine the result of the upload. |
| File drop | reuse | crates/api/ui/app.js | `useFileDrop` near line 485 and `dropAreaClass` near line 492 give the drop on the picture row. |
| Picture preview | reuse | crates/api/ui/app.js | `ImageThumb` near line 416 shows the selected file from a `data:` address. |
| Draft model | reuse | crates/api/src/routes.rs | `get_draft` near line 5529 and `put_draft` near line 5637 (`/feeds/{id}/draft`). The sheet sets the channel `image` of the new page with them. |
| Remove a library file | reuse | crates/api/src/lib.rs | `DELETE /feeds/{id}/files?file=ID`, as `useFilePick` in `editor.js` near line 1014 uses it for a file of the wrong kind. |
| Welcome tests | extend | crates/api/ui-tests/welcome.test.mjs | Add the tests of this task. |

`useFilePick` in `editor.js` near line 970 is not a base component of this task. It needs `PickerContext`, with a feed and a draft, and the start sheet has no feed in step 1. Do not copy it. Use the parts in the table, which `useFilePick` also uses.

## Rules

1. Read `AGENTS.md`, ADR 0338 and task 323. Read ADR 0062 items 1, 5, 20 and 21 for the words and the drop of a file field.
2. Read the code of each base component.
3. Use each base component of the table. Do not make a changed copy of a component.
4. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. Step 1 of `StartSheet` has the row "Picture (optional)" below the name field and the hint. With no picture, the row has **Choose a Picture…** and the drop text "or drop a picture here". With a picture, the row shows the preview, the file name and **Remove**.
2. A drop or a selected file goes through `dropResult('cover', files)`. A file that is not an image, or two files or more, give the error text of `dropResult` below the row. The sheet keeps no file then.
3. The sheet keeps the `File` object and one `data:` address for the preview. The page rule of ADR 0109 permits `data:` images and blocks `blob:` images. Main session choice, 2026-12-15: the preview uses `FileReader.readAsDataURL` in place of an object URL.
4. **Continue** of step 1 does not need a picture. **Back** from step 2 shows the same picture.
5. `makeWelcomePages` gets an optional `picture`, an `onPicture` callback, and the functions `upload`, `removeFile`, `readDraft` and `putDraft`, as it gets `request` now. `welcome.js` stays free of `app.js`, so the tests can give fakes. `StartSheet` gives `sendInParts` and the `/feeds/{id}/draft` calls. After the first page, `makeWelcomePages` sends the file to that page. If `acceptsFile('cover', facts)` is false, it removes the library file and stops with the `wrong_kind` error. Then it reads the draft, sets the channel `image` to `facts.url`, and puts the draft. After that, it makes the page of step 3.
6. A retry does not make the first page again. It does not send the picture again when `onPicture` recorded that the picture is in the draft.
7. The texts of the sheet do not use the word "feed" (ADR 0338 item 17).

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`. `node --check` on a `.js` file does not find template errors.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`. Use `timeout` on each long command.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/api/ui-tests/welcome.test.mjs`, with a fake `request`, a fake upload and a fake draft:

- With no picture, `makeWelcomePages` sends the same requests as before this task. This test fails if the picture step runs with no picture.
- With a picture on the musician path, the requests are: the new page, the upload, the draft read, and the draft put with the channel `image` of the upload. This test fails if the draft keeps its previous `image`.
- With a picture on the label path, the upload comes after the first page and before the page of step 3. The page of step 3 has no `image`. This test fails if the sequence changes or if the child gets the picture.
- An upload that the route finds is not an image removes the library file and puts no draft. This test fails if the draft gets the address.
- A retry after a failed upload sends no second `POST /feeds/new` for the first page. A retry after a failed page of step 3 sends the picture no second time.
- `dropResult('cover', ...)` refuses an audio file and two files. This test exists already if `picker.test.mjs` has it. Then do not add a second test.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`: step 1 with no picture, with a picture and with the error of an incorrect file. The new page after the sheet shows the picture. Both themes, 1280 px and 390 px.

Human, for the operator, on the server and on the desktop: make an artist page with a picture, and write it through Review. The hosted feed has the picture address on the file host, and the picture opens.

## Implementation Record

- A ChatGPT run wrote the code and the tests in `welcome.js`, `app.js`, `welcome.test.mjs` and `media.test.mjs`.
- The main session changed the preview from a `blob:` address to a `data:` address, because the page policy of ADR 0109 permits no `blob:` image. `imageSource` in `media.js` gives a direct preview for a `data:image/` address.
- Node tests: 1343 pass, 0 fail.
- Visual walk `.studio-dev/task326/steps.json` on an empty collection: step 1 with no picture, with a picture and with a text file, in both themes at 1280 px and 390 px. `$edges()` gives no finding, the fit check at 390 px and 761 px gives no finding, and the console has no errors.
- Open: the walk does not finish the sheet, because it has no file host. The check that the new page shows the picture stays with the human check.
