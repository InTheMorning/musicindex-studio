# Studio v1 Task 320: A Read Keeps The Release Folder In Step

Decision: no new ADR. This task corrects finding 158 of the [UI findings](../reviews/2026-11-23-ui-findings.md). [ADR 0287](../adr/0287-library-and-file-operations.md) item 5 owns the rule: after each read of the hosted file, Studio puts the hosted feed XML into the release folder. The reads of a feed with no file host do not do this now. [ADR 0299](../adr/0299-feed-moves-and-retirement.md) items 15 to 19 own the draft of a read-only feed.

Operator choice: 2026-12-12, through the orchestrator session. A read updates the folder file only when it is safe. Sometimes the folder file is a copy that Studio wrote and did not upload. Then the page asks the user to select **Use the Hosted File** or **Keep My Copy**. The notice gets a correct step in place of "Open the page again". The code commit adds this choice to ADR 0287 as an "Operator choice" line for item 5.

Main agent choice: 2026-12-12. **Keep My Copy** starts the draft with the hosted file as its base and the folder copy as the draft. Review thus shows what the copy changes against the hosted file. The orchestrator can change this choice.

Status: built. On 2026-12-12 the primary session did the check on a copy of the user data. Before the read, the draft gave `folder_not_read`. After the read, the draft opened, and the folder file was equal to the last hosted version. The visual checks passed in the two themes and at 390 px.

Orchestrator choice: 2026-12-12, a defect correction. While the draft cannot open, the toolbar shows "No changes" and not "Not saved", because Studio did not try a save. `OPEN_ERRORS` in `errors.js` holds the two codes, and a test of `toolbarStatus` examines them.

## The Defect

1. `start_public_draft` in `crates/core/src/pipeline.rs` near line 1138 starts the draft of a feed with no file host from the feed XML in its release folder. It refuses with `Conflict` when the folder file is not `last_version`: "the release folder has a different feed XML; read the feed again".
2. `refresh_public` near line 815 and the read in `crates/core/src/outside.rs` record the new version. No read writes the new bytes to the release folder. Only the import, the migration and the write of a draft call `Library::write_feed_xml` (`crates/core/src/library.rs` near line 293).
3. Thus after the hosted file changes, the page of the feed cannot start its draft. The UI maps `conflict` to "The page changed in a different place. Open the page again, then do the change again." (`crates/api/ui/errors.js` near line 21). To open the page again does not correct the fault.

Facts from the copy of the operator data in `target/look-316/musicindex-studio/collections/tj/collection.sqlite` (2026-12-12):

- Middle Season is feed 3, with no file host. Its folder is `Other/Middle Season`, and `last_version` is `sha256:572dc78…`. The folder file is `sha256:d7a7c59…` from 2026-11-23.
- Feed 3 has no row in `feed_writes` and no row in `snapshots`. Studio thus never wrote a copy of this feed.
- 39 feeds have no file host and a release folder.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Public read | extend | crates/core/src/pipeline.rs | `refresh_public` near line 815. After `record_state`, put the read bytes into the release folder under rule 1. |
| Outside read | extend | crates/core/src/outside.rs | The read that calls `record_read` near line 467. The same rule 1 applies. |
| Folder write | reuse | crates/core/src/library.rs | `Library::write_feed_xml` near line 293 and `read_feed_xml`. No new file code. |
| Draft move | reuse | crates/core/src/pipeline.rs | `move_unedited_draft` near line 766 and `draft_edited` near line 795 tell if a draft has an edit. |
| Public draft start | extend | crates/core/src/pipeline.rs | `start_public_draft` near line 1138. Give a new error kind for the copy of rule 2, and add the two choices. |
| Written copy | reuse | crates/core/src/collection.rs | `written_xml` near line 2408 gives the last bytes that Studio wrote for a feed. |
| Draft route | extend | crates/api/src/routes.rs | `ensure_draft` near line 3930. Map the new error kind to its own code, and add the route of the two choices. |
| Error words | extend | crates/api/ui/errors.js | `ERROR_STEPS` near line 10. Add the step of the new code. |
| Editor notice | extend | crates/api/ui/editor.js | The `ErrorNotice` near line 2541. Show the two buttons of rule 2 for the new code. |
| Changed file choice | reuse | crates/api/ui/editor.js | The change row near line 5680, with **Use the New File**, is the form of a choice between two copies. Use its classes and its button order. |
| Core tests | extend | crates/core/tests/pipeline.rs | The tests of `start_public_draft` near line 5326, and the conflict test near line 5336. |
| UI tests | extend | crates/api/ui-tests/ | The test file of `errors.js`. |

## Rules

1. Read `AGENTS.md`, ADR 0287 items 4 and 5, ADR 0299 items 15 to 19 and ADR 0007 item 6. Then read the code of the base components.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. The main session adds the "Operator choice" line to ADR 0287.
4. Add no new network read. Only **Use the Hosted File** and **Keep My Copy** of change 3 read the hosted file.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. This change applies to a feed with no file host and with a release folder. After a read of the hosted file records the new version, do these steps:
    - When the folder file is the same as the read bytes, it does nothing.
    - When the folder file is the same as `written_xml` of the feed, it does not change the folder file. This is a copy that Studio wrote and did not upload.
    - In other conditions, look at the draft. When the feed has no draft, or `draft_edited` is false, write the read bytes to the folder file. Show no message.
    - When the draft has an edit, it does not change the folder file. The draft keeps its base (ADR 0299 item 18).
2. `start_public_draft` gives a new error kind when the folder file is the same as `written_xml` and is not `last_version`. The API code is `folder_copy_not_uploaded`. The draft does not start.
3. The editor shows this notice for `folder_copy_not_uploaded`: "Your release folder has a copy of this feed that Studio wrote and you did not upload. The hosted file is different." It has two buttons, in this order:
    - **Keep My Copy**: Studio reads the hosted file. The draft starts with the hosted bytes as its base and `last_version` as its base version. The folder copy is the draft.
    - **Use the Hosted File** (primary): Studio reads the hosted file, writes it to the release folder, and starts the draft from it. The folder copy goes out of the folder. Before that, Studio keeps it as a snapshot of the feed (ADR 0014).
4. The text of the code `conflict` in `errors.js` does not change for a write conflict. After this task, a draft start of a feed with no file host does not give `conflict` for a different folder file. Sometimes a different folder file is not the read version and not `written_xml`. Then the start writes nothing and gives the code `folder_not_read`, with the step "Read the feed again with Read Again on the page, then do the change again."

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Use no gender words in UI text.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the changed crates. Use `timeout` on each long command.

## Acceptance Criteria

Mechanical, in `crates/core/tests/pipeline.rs`:

- A read of a feed with no file host, no draft and an old folder file writes the read bytes to the folder. `start_public_draft` then starts the draft with no error.
- A read of a feed with an unedited draft writes the read bytes to the folder, and the draft moves to the new base.
- A read of a feed with an edited draft does not change the folder file or the draft.
- A read of a feed whose folder file is the same as `written_xml` does not change the folder file. `start_public_draft` then gives the error kind of change 2.
- **Keep My Copy** gives a draft with the hosted bytes as base and the folder copy as draft. **Use the Hosted File** writes the hosted bytes to the folder, keeps a snapshot of the old copy, and starts the draft from the hosted bytes.

Mechanical, in `crates/api/ui-tests/`:

- `errors.js` gives a step for `folder_copy_not_uploaded` and for `folder_not_read`. No step says "Open the page again" for these two codes.

Mechanical, with the real data copy (the main session runs it):

- Copy `target/look-316/musicindex-studio` to `target/f158-copy`. Start Studio on the copy. Read Middle Season with **Read Again**. `GET /api/v1/feeds/3/draft` then gives 200, and the folder file has the version `last_version`. Delete `target/f158-copy` at the end.

Visual, for the main session:

- The page of Middle Season opens with no notice after the read, in the two themes.
- The notice of change 3, in the two themes and at 390 px.

