# Studio v1 Task 349: The Write Sends Each Transcript File

Source: [UI finding 197](../reviews/2026-11-23-ui-findings.md) of 2026-12-17. A transcript file showed as uploaded, but the write put only its address into the feed. The file host gave 404 for that address.

Decisions: this is a defect correction. [ADR 0287](../adr/0287-library-and-file-operations.md) and [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 24 give the path of a library file on a host. [ADR 0342](../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 23 makes the layout detection read only the audio files.

Technical choice, 2026-12-17, by the main session: a `podcast:transcript` address is a library file, as an image is (the lines of that date in ADR 0204 for item 1 and ADR 0287 for item 17). Thus `remote::record_remote_files` also records a remote transcript file.

Priority: next. The main session reviews and commits the task.

Status: done. The gate and the review of the main session passed on 2026-12-17. The check of a real write to a file host is open for the operator.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| File addresses of a feed | extend | crates/core/src/pipeline.rs | `feed_addresses` near line 3296 gives the images, the enclosures and the alternative enclosures. Add the `url` of each `item.transcripts` entry, with `plain_address`. |
| Host operations of a write | reuse | crates/core/src/pipeline.rs | `host_operations` near line 4806 and the upload condition near line 4873 use `feed_addresses`. |
| Upload sheet of a manual file host | reuse | crates/core/src/manual_upload.rs | Its file list uses `feed_addresses` near line 187. |
| Layout detection | reuse | crates/core/src/host_layout.rs | It must keep only the audio files (ADR 0342 item 23). |
| Transcript model | reuse | crates/core/src/feed.rs | `Item::transcripts` near line 745. |

## Rules

1. Read `AGENTS.md`, ADR 0287 items 20 to 32, ADR 0339 items 22 to 26 and ADR 0342 items 8 to 11 and 23.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core applies each rule (ADR 0065). Do not change the UI.
4. Do not change an ADR. Do not make an architecture decision. A caller of `feed_addresses` can need no transcript address. If the ADRs give no answer for it, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Work

1. `feed_addresses` gives the address of each transcript of each item and each live item.
2. Examine each caller of `feed_addresses` in `crates/core` and `crates/api`. For each caller, the report says if a transcript address changes its result, and if that change is correct. The layout detection keeps only the audio files.
3. Do not change the name of an imported transcript. The name is open in finding 197.

## Constraints

- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- Run `cargo test -p studio-core` and `cargo test -p studio-api`.
- A test folder and a test server go below `target/`. Delete them at the end of the test.

## Acceptance Criteria

Mechanical:

- A core test: a lyrics file that the person imports into a track of a release on a local folder file host gets an upload operation. After the write, the file is on the host at the address that the feed names, with the same SHA-256.
- A core test: the diff of that write lists the transcript file in `Diff::files`.
- A core test: the upload sheet of a `manual` file host lists a new transcript file.
- A core test: the layout detection of a host with a transcript file in a different folder gives the same layout as with no transcript.
- The existing tests pass, or a test changes only where a transcript address is now correct. The report names each changed test.

`bash tools/gate.sh` passes.

Visual: none. The task does not change the UI.
