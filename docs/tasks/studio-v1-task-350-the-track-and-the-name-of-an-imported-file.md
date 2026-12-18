# Studio v1 Task 350: The Track And The Name Of An Imported File

Source: [UI finding 196](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 25 to 27 and 30. [ADR 0342](../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 8 to 11 for each other name.

Priority: next. It is the first of tasks 350 to 354. The main session reviews and commits the task.

Status: done. The main session check passed on 2026-12-17.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Import place | extend | crates/core/src/media.rs | `ImportPlace` near line 903 has `Track`, `Cover` and `Image`. Add the place of a track image and of a transcript, and an optional name. |
| Title part of a name | reuse | crates/core/src/media.rs | `slug_track_title` near line 825. |
| Import names | extend | crates/core/src/pipeline.rs | `name_import` near line 5222 gives `{nn}-{title}`, `cover` and `image-{n}`. |
| Import route | extend | crates/api/src/routes.rs | `import_file` near line 10299 and `import_upload` near line 10398 call `name_import` when a place is present. |
| Upload facts route | extend | crates/api/src/uploads.rs | `get_upload` with `facts=true` gives the facts before the import. |
| Import place of a row | extend | crates/api/ui/upload.js | `importPlace` near line 88. |
| Add Tracks sheet | extend | crates/api/ui/editor.js | `ImportSheet` near line 1379 sets `imageUse`. `ImportRow` near line 1330 renders a row. |
| File pick of a field | extend | crates/api/ui/editor.js | `useFilePick` near line 970 sends `null` as the place of a lyrics file. |

## Rules

1. Read `AGENTS.md`, ADR 0352 items 25 to 30, ADR 0342 items 8 to 11 and ADR 0065.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core computes each file name and makes a typed name safe. The UI only shows the name that the core gives (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Work

1. In the sheet "Add Tracks", an image starts with the track of the audio file that has the same file name before the extension (item 25).
2. When the import has one audio file and one image, and the release has a cover, the image starts with that track. With no cover, the first image stays the cover, as now.
3. An image of a track gets `{nn}-{title}.{ext}`, with the position and the title of its track (item 26). The cover keeps `cover.{ext}`. An image of no track keeps `image-{n}.{ext}`.
4. Each ready row of the sheet "Add Tracks" has the field Name, with the extension after the field as text (item 27). The field starts with the name that the core gives for the place of the row. The name follows a change of the track order or of the image menu until the person types in the field.
5. The core makes a typed name safe with the rule of `slug_track_title`, and it keeps the extension of the file. An empty name gives the start name. A name that another file of the release folder uses gets the rule of ADR 0342 item 9.
6. A lyrics file that the person adds to a track gets `{nn}-{title}.{ext}` (item 30).

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- No feed rule in the UI (ADR 0065).
- A button label uses title case, and each other text uses sentence case.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A core test: an image import with the place of track 5 "Peak Agentic Christmas" gets `05-peak-agentic-christmas.png`.
- A core test: an import with the typed name "My Art" gets `my-art.png`. An empty typed name gives the start name.
- A core test: a lyrics import with the place of track 5 gets `05-peak-agentic-christmas.srt`.
- An API test: the facts answer of a complete upload gives the start name for a place.
- A Node test: the model of the sheet starts an image with the track of the audio file with the same name before the extension.
- A Node test: with one audio file, one image and a cover on the release, the image starts with that track. With no cover, it starts as the cover.
- A Node test: `importPlace` gives the place of a track image with its position, its title and the typed name.
- The existing tests pass, or a test changes only where ADR 0352 changes the rule. The report names each changed test.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`, in both themes at 1280 px and 390 px:

- The sheet "Add Tracks" with one audio file and one image, with the Name fields.

## Implementation Check

The core gives track images and lyrics files the track name.
The core makes each typed name safe and checks the release folder for a name collision.
The upload facts response gives the start name for the selected use.
The Name field follows the selected use until the person types a name.

The sheet check passed in the dark and light themes at 1280 px and 390 px.
The sheet fit check also passed at 390 px and 761 px.
The check found no console errors.

All 1,376 Node tests passed.
The full workspace gate passed, with the Rust tests and Clippy.
The syntax checks passed for each changed UI file as `.mjs` copies.
The shared STE checker found no errors in the new prose.

New core tests in `crates/core/tests/pipeline.rs`:

- `track_image_and_transcript_imports_use_the_track_name`
- `typed_import_names_keep_the_extension_and_resolve_folder_collisions`

New API test in `crates/api/src/tests/import_names.rs`:

- `track_images_and_lyrics_use_the_track_name_or_the_typed_name`

These existing API tests check the name from the upload facts response before the import:

- `track_cover_and_image_imports_get_short_names`
- `different_cover_bytes_get_a_suffix_and_identical_bytes_reuse_the_name`
- `lossless_imports_share_the_main_stem_and_an_empty_title_uses_the_upload_stem`
- `restore_keeps_the_removed_short_path`

The restore test checks the facts response. It keeps the existing restore name check after the import.

Changed Node test in `crates/api/ui-tests/upload.test.mjs`:

- `import places use the final track order and the selected image use`

New Node tests in that file:

- `an image starts with the audio file that has the same file stem`
- `the name field separates the extension and keeps a typed name in the import place`

## Review Corrections

The independent review of 2026-12-17 found these defects. Correct each one.

1. The lyrics field and the "more artwork" field lose their track. `LyricsEntry` and `ArtworkEntry` give `useFilePick` the transcript or image entry as `subject`, and the position search in `useFilePick` finds no track. A lyrics file of track 5 then gets the name `01-…`. Give `PickedFileField` and `PickedImageField` an optional `track` property, and give it to `useFilePick`. The position and the title come from that track. `LyricsEntry` gets the track from its caller near `editor.js` line 4691. `ArtworkList` gets the track when its parent is a track, and no track when its parent is the album. A test of the model or of the API shows that the lyrics file of track 5 gets `05-{title}.srt`.
2. Two files of one sheet can show the same start name. The sheet imports each ready image, also an image that is "not used". Two such images both show `image-1.png`, but the second image becomes `image-2.png`. The start name request of each row also reserves the start names of the earlier rows, in the sequence of the import. The core adds them to the names that the collision check uses. The UI does not calculate a name. A test shows that two unused images get `image-1.png` and `image-2.png` in their Name fields, and that the import gives the same names.
3. A failed start name request leaves **Add** disabled, and the person cannot try again. Give the error notice a retry action, or mark the row as failed so that its **Retry** button shows. Clear the error after a request that succeeds.

Known limit, not corrected in this task: the start name of a WAV or FLAC file that the release already has can be different from the name after the import, because the preview reads the original file and not the converted MP3 and FLAC pair.


### Correction Result

The lyrics field and each track artwork field pass their track to the file picker.
The selected track supplies the position and title.
The release artwork list passes no track.

The name requests follow the import sequence and reserve each earlier name.
The core uses the reserved names in its collision check.
The sheet shows Retry if Studio cannot read a start name.
Studio clears the error after it reads the names.

New API test in `crates/api/src/tests/import_names.rs`:

- `unused_images_reserve_preview_names_and_keep_them_at_import`

New Node tests in `crates/api/ui-tests/upload.test.mjs`:

- `lyrics and more artwork use the selected track position and title`
- `name requests reserve earlier names in the import sequence`
- `a failed name request can run again with all earlier names reserved`

No existing test changed in this correction.

## Main Session Check

The main session read the diff and ran `tools/gate.sh`. It passed.

The walk `.studio-dev/t350/walk.json` added one MP3 file and one PNG file with the same name to a release with no cover. The image started with the track of the MP3 file. Its Name field started with `01-test-title`. A typed name `my-picture` gave the library file `my-picture.png`. The fit check at 390 px and 761 px found no fault, and the console had no error. The screenshots are in both themes at 1280 px and 390 px.

Main session correction: the extension after the Name field was higher than the center of the field. The row now centers its items.
