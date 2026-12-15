# Studio v1 Task 339: The Feed File In The Release Folder, And Short Import Names

Source: the orchestrator request of 2026-12-15, from musicindex-research `b974b94`.

Decisions: [ADR 0342](../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 1 to 11.

Priority: before 0.1.0-rc.41. Start after task 338, because both tasks change `crates/core/src/host_layout.rs`.

Status: built. The main session ran the mechanical checks and the gate, and did the visual checks with the release binary.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Host paths | extend | crates/core/src/host_layout.rs | `format_paths` near line 463 puts the feed file in `parent(&media)` for each fixed value. |
| Layout detection | extend | crates/core/src/host_layout.rs | `pattern_of` near line 227 reads each address of `pipeline::feed_addresses`. |
| Copy names | extend | crates/api/src/routes.rs | `slug_track_title`, `copy_asset_name` and `unique_copy_asset_name` near line 3010 (ADR 0292). Move them to `studio-core`, and keep one copy. |
| Upload route | extend | crates/api/src/routes.rs | `import_file` near line 10135 and `import_upload` near line 10205. |
| Library import | reuse | crates/core/src/pipeline.rs | `import_into_library` near line 4987 and `import_replacement_into_library` near line 5027. |
| Upload callers | extend | crates/api/ui/ | Each UI call of the upload route. Find them from the route path of `import_file`. |

## Rules

1. Read `AGENTS.md`, ADR 0342, ADR 0339 items 23 to 26, ADR 0287 items 9, 20 and 32, and ADR 0292 items 4 to 7.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

### Part A: The Feed File (ADR 0342 items 1 to 4)

1. In `format_paths`, the feed file of `ArtistRelease`, `Release` and `Mixed` is in the media folder: `artist/release/release.xml`. `Flat` keeps the feed file in the base folder. `Found` keeps its `feed_inside` value.
2. A feed that has a host path keeps it. Make sure that no code path moves a feed file because of this change.
3. The example of the File hosts page follows from `example`. Change the UI text only when it gives the feed path as text.

### Part B: The Detection (ADR 0342 items 5 to 7)

1. `pattern_of` gets the folders only from the enclosures and the alternate enclosures of the feed. Images do not count.
2. A feed with no audio address on the host gives no pattern, as a feed with no address gives today.

### Part C: The Import Names (ADR 0342 items 8 to 11)

1. Main session choice: the upload route takes one optional query value for the place of the file: `track` with the track position and the track title, `cover`, or `image`. The server makes the name. With no value, the file keeps its upload name, as today.
2. A `track` file gets `{nn}-{title}.{ext}`. With an empty title, it uses the stem of the upload name. A `cover` file gets `cover.{ext}`. An `image` file gets `image-{n}.{ext}`, with the first free number in the release folder.
3. The lossless file of an import (ADR 0033) gets the same stem with its own extension.
4. A name that is already in the release folder for a different file gets `-2`, `-3` and so on (ADR 0292 item 7). A replacement keeps the hash name rule of ADR 0287 item 32.
5. With `restore` (ADR 0105 item 10), the file keeps the path of the removed file.
6. Each UI call of the route sends the place of the file. The "Add tracks" page sends the position and the title that it gives to the new track.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A `studio-core` test: the paths of a new release in `ArtistRelease`, `Release`, `Mixed` and `Flat`, with the feed file in the release folder for the first three.
- A `studio-core` test: a feed with its audio in one folder and its cover in a different folder gives a `Found` pattern.
- A `studio-core` test: the feed path of a feed on a host does not change after a read with the new layout.
- A `studio-api` test: an upload of `01 First Song!.mp3` as track 1 with the title "First Song!" gives `01-first-song.mp3`. An upload of `Album Art.JPG` as `cover` gives `cover.jpg`.
- A `studio-api` test: a second `cover` upload with different bytes gives `cover-2.{ext}`, and an upload with `restore` keeps the removed path.
- The copy name tests of `crates/api/src/tests.rs` still pass, with the functions in their new place.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The File hosts page example for each value of the select.
- A track import and a cover import, and the names on the Files tab.

## Implementation Record

- The fixed layouts put each new release feed file in its media folder. A hosted feed keeps its path.
- Layout detection reads each enclosure and each `podcast:alternateEnclosure`. Images do not change the pattern.
- The core holds the shared copy name functions and the import name rules.
- `POST /uploads/{upload}/finish` accepts the optional query value `place` as JSON. Its `kind` is `track`, `cover` or `image`.
- A `track` value also gives `position` and `title`. With no `place`, an upload keeps its name.
- Add tracks reads the upload facts before the import. The import uses the track sequence, titles and image selections at that time.
- The legacy test fixtures explicitly select the layout with the feed file adjacent to its release folder. The layout tests check the new paths.

The main session did the visual checks on 2026-12-15 with the release binary and `tools/drive-ui.mjs`, in the dark and light themes, at 1280 px and 390 px:

- A new release on a host with "A folder for each artist" gets the path `sara-jade/my-album/my-album.xml`. The File hosts example shows `sara-jade/my-album/my-album.xml`.
- Add tracks with `My New Song.mp3` (tag title "Test Title") and `Album Art.png` gives `01-test-title.mp3` and `cover.png` in the release folder and on the Files tab.
- On a read-only feed, Add shows "Studio cannot change this feed. It is read-only." in the sheet.

Mechanical checks passed on 2026-12-15:

- `bash tools/gate.sh`, with the workspace Rust checks and the Node tests.
- `tools/node --check` for a `.mjs` copy of each changed UI file.
- The shared STE checker found no error in the new prose.
