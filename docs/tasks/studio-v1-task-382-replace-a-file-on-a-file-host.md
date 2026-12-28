# Studio v1 Task 382: Replace A File On A File Host

Decision: [ADR 0384](../adr/0384-library-and-file-operations.md) items 112, 138, 139, 146 and 150 to 157.

The Files sheet of a file host can replace a file at its address, also when a feed uses the file. A warning comes first.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| File host rules | extend | crates/core/src/host_files.rs | It has `uses`, `check_held`, `add` and `Actions`. It gets the action `replace`, the plan and the replacement. |
| Upload in parts | extend | crates/api/src/uploads.rs | The host upload gets a replace flag. The column `replace` of the row can hold it. |
| Files sheet routes | extend | crates/api/src/host_files.rs | `put` and `read_draft` serve the new route. |
| File facts | reuse | crates/core/src/media.rs | `inspect` gives the size, type and duration with no conversion. |
| Hash name | reuse | crates/core/src/inventory.rs | `hash_name` gives the name of the kept old file. |
| Draft change | reuse | crates/core/src/pipeline.rs | `draft_model` and `replace_model` change the facts of the enclosures. |
| Files sheet | extend | crates/api/ui/app.js | `HostFilesSheet` has the menu, the upload and the notice with **Open**. |
| File menu model | extend | crates/api/ui/hostcard.js | `hostFileMenu` gets "Replace…". |
| Confirmation sheet | reuse | crates/api/ui/confirms.js | `askConfirm` opens each confirmation. Extend it if it cannot show the facts of item 151. |

## Work

1. Core: add `replace` to `Actions`. It is false for `blossom` and `manual`. Add a plan with the feeds, the old facts, the new facts and the stamp of the old file. Add the refusals of item 156.
2. Core: do the replacement in the sequence of items 153 to 155.
3. API: `POST /connectors/{id}/uploads` takes `"replace": true` and then permits an existing path. `GET /uploads/{id}/replacement` gives the plan after the last part. `POST /uploads/{id}/finish` takes the plan stamp and feed IDs as the confirmation. A replace upload with no confirmation changes nothing.
4. API: hold no workspace lock during a host request, as in `move_paths`.
5. UI: add "Replace…" and the replacement through **Add Files…**. Show the sheet of item 151. After the replacement, show the feeds that need a write, with **Open**, as for a move.
6. Texts: put each text in `crates/core/texts/en.ftl` or `crates/api/ui/texts/en.ftl`.
7. Update `docs/user-guide/hosts.md`.

Constraint: No feed rule in the UI (ADR 0367). A draft change is in the core.

## Acceptance Criteria

Mechanical:

- A replacement of a file that two feeds use changes the host bytes, and the two drafts get the new length, type and duration. Each address and GUID stays.
- A replacement of a file that no feed uses changes no draft.
- A replace upload with no confirmation, a changed stamp or a changed feed list leaves the host bytes as they were.
- Each refusal of item 156 leaves the host bytes and the drafts as they were.
- A failed draft start leaves the host bytes as they were.
- The release folder has the new bytes at the old name and the old bytes at the hash name.
- A write after the replacement plans no upload of the old file.
- `blossom` and `manual` give no "Replace…".
- An ordinary upload to an existing path still gives 409 `file_exists`.
- A path with a different letter case, a file of more than 1 GiB and a file of a different media type are refused before the host write.
- A library file that changes during the host write stays in the release folder with its hash name.
- A draft that the user discards during the host write does not come back with its edits. A feed that starts to use the file during the host write gets the new facts.
- After an error that follows the host write, a second replacement with the same file completes the drafts and the library.
- An undo after the replacement does not bring back the old size or duration.

Visual:

- The sheet shows the feeds and the facts at 1280 px and at 390 px, in both themes.
- The notice after a replacement names each feed.

## Operator Gate

- Replace an audio file on a real S3, R2 or SFTP host, and write each feed. Open.
