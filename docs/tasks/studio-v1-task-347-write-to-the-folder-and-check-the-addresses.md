# Studio v1 Task 347: Write To The Folder And Check The Addresses

Source: finding 167 of the [UI findings](../reviews/2026-11-23-ui-findings.md). Part b of task 344 needs this sheet.

Decisions: [ADR 0336](../adr/0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 15 and 19 to 21. Only these items of ADR 0336 are accepted. The other items stay Proposed, and this task does not build them.

Priority: after task 342, before part b of task 344. The main session reviews and commits the task.

Status: done.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Review sheet and its write button | extend | crates/api/ui/editor.js | `ReviewSheet` near line 2072. The button text near line 2686 is **Write to the File Host** or **Upload It Yourself…**. |
| Write order of linked feeds | reuse | crates/api/ui/writeresult.js | The linked rows near line 55 and the write of each release before each page near line 122 (ADR 0251 item 7). |
| Upload sheet | extend | crates/api/ui/editor.js | `ManualUploadSheet` near line 2709, with its check and folder actions near lines 2812 and 2816. |
| Upload sheet model | extend | crates/api/ui/manualupload.js | `MANUAL_UPLOAD_TEXT` and `manualUploadRows` near line 34. The sheet actions near line 55. |
| Check of a public address | reuse | crates/core/src/manual_upload.rs | The read of a public address and the SHA-256 compare near line 94. The folder upload check near line 1631. |
| Upload session routes | extend | crates/api/src/routes.rs | `GET /feeds/{id}/upload-session` near line 6674 and `POST /feeds/{id}/upload-session/check` near line 6886. The folder package near line 7099. |
| Folder write and public address | reuse | crates/core/src/connector/local.rs | `LocalFolder::write` near line 183. The public address of a path near line 267. |
| Path from a public address | reuse | crates/core/src/outside.rs | `host_for_address` near line 400 gives the path below the public address of the folder (ADR 0336 item 15). |
| Show the folder | reuse | crates/api/src/routes.rs | `POST /connectors/{id}/show-folder` near line 1650. |
| Announcement plan and queue | reuse | crates/core/src/announce.rs | The plan near line 129 and the queue near line 228. The write queues it in crates/core/src/pipeline.rs near line 6639. |

## Rules

1. Read `AGENTS.md`, ADR 0336 items 15 and 19 to 21, ADR 0293, ADR 0136 and ADR 0007 item 5.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core applies each rule (ADR 0065). The UI only shows the result.
4. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Work

A "folder host with a public address" is a folder file host (`LocalFolder`) that has a public address.

1. Review of a write to a folder host with a public address shows "Studio writes {count} feeds to a folder". Each feed is one row, "Upload 1" to "Upload {count}", in the write order of `writeresult.js`, with its path in the folder. The button is **Write to the Folder**.
2. The path of a feed is the remaining part of its public address after the public address of the folder, with each subfolder (item 15). Use `host_for_address`.
3. The write sends no announcement for a feed on that host. Keep the announcement choice of the write with the upload session of each feed.
4. After the write, the sheet "Upload {count} files to {host name}" opens. Each written file is one row. The row shows its path in the folder and its public address. It also shows "✓ Uploaded" or "Old file at this address". Extend `ManualUploadSheet` and `manualUploadRows`. Do not make a second sheet.
5. "✓ Uploaded" shows when the SHA-256 of the file at the public address is the SHA-256 of the written file. Each other result shows "Old file at this address". A read that fails also shows that text.
6. The buttons are **Show the Folder** (the show-folder route) and **Check the Addresses**. **Check the Addresses** reads each public address again.
7. The check can find the written feed file of a feed at its public address. Then the core queues the announcement of that feed one time, with the choice of the write (ADR 0136). A feed with "Old file at this address" gets no announcement. A second check does not queue it again.
8. The sheet model accepts more rows of a different kind. Part b of task 344 adds the pointer file rows. Do not add them in this task.
9. A write to a folder host with no public address, an SFTP host, an S3 host and a `manual` host do not change.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- A test folder and a test web server go below `target/`. Delete them at the end of the test.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A Node test: the Review model of a write of two linked feeds to a folder host with a public address gives "Studio writes 2 feeds to a folder". It gives the rows "Upload 1" and "Upload 2" in the write order with their paths. The button is **Write to the Folder**.
- A core test: the path of a feed at `https://example.com/music/a/a.xml` on a folder with the public address `https://example.com/music/` is `a/a.xml`.
- An API test: the write to a folder host with a public address queues no announcement.
- An API test: a check that finds the written file queues one announcement with the choice of the write. A second check queues no second announcement. A feed with a different file gets none.
- A Node test: the sheet model gives "✓ Uploaded" for a match and "Old file at this address" for a different file and for a failed read.
- An API test: a write to a folder host with no public address queues its announcement at the write, as before.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- Review of a write to a folder host with a public address shows the rows and **Write to the Folder**.
- The sheet "Upload {count} files to {host name}" shows one row with "✓ Uploaded" and one row with "Old file at this address".

## Implementation Record

Review lists the folder paths in the write sequence and shows **Write to the Folder**.
The upload sheet joins the saved sessions of the linked feeds. It shows each written file one time.
The row model keeps the type of each row for task 344.

The core keeps the announcement plan and the feed hash until the public file matches.
The core clears the plan after a matching feed check in one database transaction.
The plan keeps the announcement selection and the return wait.
A second check does not queue the announcement again.
A different file or a read error queues no announcement.

The folder write checks the local files. The upload sheet checks the public addresses.

Mechanical checks:

- The core test checks the path `a/a.xml` below `https://example.com/music/`.
- The API tests check the saved selection, different files, read errors and second checks.
- The API tests also check a folder with no public address and a deferred return announcement.
- The API tests check that a folder write can complete before the public file is available.
- The Node tests check the Review rows, the file states and shared files in linked sessions.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.

Visual checks used API fixtures with the shared Review and upload sheets in headless Chromium.
The dark theme and the light theme passed at 1280 px and 390 px.
The sheet fit checks passed at 390 px and 761 px, with no console errors.
The upload sheet showed **✓ Uploaded** and **Old file at this address**.

These checks passed on 2026-12-16:

- `cargo test -p studio-core`.
- `cargo test -p studio-api`.
- `tools/node --test crates/api/ui-tests/*.test.mjs`: 1,367 tests passed.
- `bash tools/gate.sh`: `gate: each check passed`.

Main session corrections and checks:

- The delegate moved 13 announcement tests of `crates/core/tests/pipeline.rs` to the folder path. The main session put them back on a host with no folder (`setup_with_public_checks`) with their original asserts. Two folder tests stay: one write keeps its announcement for the check, and a folder move keeps the address from before.
- With one row, the texts are "Studio writes 1 feed to a folder" and "Upload 1 file to {host name}". A Node test covers the Review text.
- The Review rows use `.change-row` and the heading uses `.hint`, so the rows have the inner space of a row.
- The main session examined the screenshots of a walk with real data: the `studio-desktop` server, a folder host, and a local HTTP server on a different folder. Review, "Old file at this address" and "✓ Uploaded" show in the dark theme at 1280 px and in the light theme at 390 px. `$edges()` gave no finding.
- `bash tools/gate.sh` passed after the corrections.

- On 2026-12-16 the main session found that the instruction and **Check the Addresses** had a separator line and a different inner space from the rows. The two are now one block `.upload-intro` in the first group of the sheet. The screenshots at 1280 px dark and 390 px light show them aligned with the rows, and `$edges()` gave `[]`.

**Show the Folder** does not show in a browser on the `studio-desktop` server. The main session examined it in the release binary of the Tauri app on 2026-12-16, on a private Xvfb display with its own D-Bus session:

- `/auth/v1/session` gave `"show_folder": true`.
- `POST /api/v1/connectors/3/show-folder` for a new local file host gave status 200.
- The file manager of the system opened the parent folder, and the folder of the file host was selected. The screenshot is `.studio-dev/close-open/sf/screen.png`.

The check used a temporary log line for the access token. That line is not in the commit.
