# Studio v1 Task 327: A Folder That Studio Cannot Read Does Not Stop The List

Finding: [UI finding 166](../reviews/2026-11-23-ui-findings.md). The operator saw the fault again on 2026-12-14 in the [desktop check walk](../reviews/2026-12-14-desktop-check-walk.md), check 2, with the type "Upload it yourself" of task 323.

Operator choice (2026-12-13): "Skip and tell". This is a defect correction in [ADR 0287](../adr/0287-library-and-file-operations.md) item 16 and ADR 0019, with no decision record.

Status: built. The orchestrator ran the gate and walks in both themes at 1280 px, 761 px and 390 px: the add of an "Upload it yourself" host with an unreadable subfolder shows the report, Continue makes the page with one file host, and an unreadable root shows the error on the Folder field and saves no host. The orchestrator did not walk "Find Other Feeds" of a host card. Human check open: the folder /tmp on the desktop.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Local folder list | extend | crates/core/src/connector/local.rs | `list` near line 324. A subfolder that `read_dir` refuses goes into a new skipped list, and the walk continues. |
| File list facts | extend | crates/core/src/connector.rs | `FileList` gets the skipped folders, as it has the deep folders (`with_deep_folders`). |
| Feed candidates | extend | crates/core/src/discover.rs | `feed_candidates` near line 75 gives the skipped folders to the route, as it gives the deep folders near line 105. |
| Add route | extend | crates/api/src/routes.rs | `add_connector` near line 1227. For a folder file host, it reads the root before it saves the file host. |
| Feeds of a file host | extend | crates/api/src/routes.rs | `connector_feeds` near line 3587 gives the skipped folders in its answer. |
| Deep folder report | extend | crates/api/ui/addfeeds.js | `deepFolderReport` near line 296 is the model for the new report. Extend it, or add a sibling function in the same file. Do not copy it. |
| Add sheet result | extend | crates/api/ui/app.js | The add result near lines 3060 to 3100 and 3640 to 3660 shows the report. |

## Rules

1. Read `AGENTS.md`, finding 166, ADR 0287 item 16 and [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 1 to 4.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. `list` of the local folder connector skips each subfolder that it cannot read, and records its path. It continues with the other folders. An entry error inside a readable folder also skips only that entry.
2. When the root folder itself cannot be read, `list` fails as now.
3. The add route of a folder file host reads the root folder first. When the root cannot be read, the route answers with an error and saves no file host. The text is "Studio cannot read this folder. Select a folder that you own."
4. `connector_feeds` gives the skipped folder paths and their count, with the same maximum of paths as the deep folders.
5. After the add, the sheet tells that the file host was added. It names each folder that Studio could not read, and tells that Studio does not look in it. Use the form of the deep folder notice.
6. The same report shows on **Find Other Feeds** of a host card.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core` and `cargo test -p studio-api` with `timeout`. Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A core test in `local.rs` makes a folder with a subfolder of mode `000`. `list` gives the files of the other folders and names the skipped subfolder. The test fails if `list` returns an error. Skip the test when it runs as root, because root reads each folder.
- A core test gives an unreadable root. `list` returns an error.
- An API test in `crates/api/src/tests.rs`: the add of a folder file host with an unreadable root gives an error, and the collection has no new file host. The test fails if the route saves the file host first.
- An API test: `connector_feeds` of a folder with an unreadable subfolder answers 200 and gives the skipped path.
- A Node test in `crates/api/ui-tests/addfeeds.test.mjs`: the report names each skipped folder and the count when the count is more than the paths.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`: the add of a folder file host with an unreadable subfolder, in both themes, at 1280 px and 390 px.

Human, for the operator, on the desktop: add a file host of the type "Upload it yourself" with the folder `/tmp`. The sheet tells which folders Studio could not read, and the file host shows once on the page File hosts.
