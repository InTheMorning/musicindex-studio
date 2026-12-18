# Studio v1 Task 350: The Track And The Name Of An Imported File

Source: [UI finding 196](../reviews/2026-11-23-ui-findings.md) of 2026-12-17.

Decisions: [ADR 0352](../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 25 to 27 and 30. [ADR 0342](../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 8 to 11 for each other name.

Priority: next. It is the first of tasks 350 to 354. The main session reviews and commits the task.

Status: open.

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
