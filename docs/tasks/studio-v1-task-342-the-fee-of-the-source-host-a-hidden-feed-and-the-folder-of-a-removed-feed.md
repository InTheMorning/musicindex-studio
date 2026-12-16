# Studio v1 Task 342: The Fee Of The Source Host, A Hidden Feed, And The Folder Of A Removed Feed

Source: findings 128, 188 and 192 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0346](../adr/0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) items 1 to 12.

Priority: first of tasks 342 to 346. Do the parts in the sequence a, b, c. The main session reviews and commits each part before the next part starts.

Status: done.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Values of the source host | extend | crates/core/src/pipeline.rs | `source_host_values` near line 1518 and `SourceHostValue` near line 1507. Add the fourth value of item 1. |
| Copy form check boxes | reuse | crates/api/ui/addfeeds.js | `sourceHostValueIds` and `sourceHostLine` near line 157. `MakeFeedForm` in `crates/api/ui/app.js` near line 1907 shows the boxes. |
| Write and announcement | extend | crates/core/src/pipeline.rs | `write_draft_signed_inner` near line 5964 queues the announcement through `announce::queue` (`crates/core/src/announce.rs` line 228). |
| Hidden state | reuse | crates/core/src/feed.rs | `Feed::hidden` near line 336. |
| Write notice | extend | crates/api/ui/outsidecheck.js | `writeNotice` near line 257. The route `outside_check` in `crates/api/src/routes.rs` near line 3310 gives the stored write. |
| Review sheet | extend | crates/api/ui/editor.js | `ReviewSheet` near line 2072. Add the line of item 5. |
| Delete undo record | extend | crates/core/src/people.rs | `remove_feed` near line 4355, `undo_delete` near line 4533 and `clear_delete_undo` near line 4586. `crates/api/src/people.rs` line 346 clears the record. |
| Library | extend | crates/core/src/library.rs | `Library::folders`, `Library::remove_file` and `give_published_folder` near line 562. |
| Studio Settings tab Data | extend | crates/api/ui/pages.js | The `studio-settings` sections with `tab: 'data'` near line 97. |

## Rules

1. Read `AGENTS.md` and ADR 0346. Read ADR 0291 items 7 to 10, ADR 0063 item 2 and ADR 0326 item 25. Read ADR 0227 items 16 and 17, ADR 0320 item 3 and ADR 0287.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The core applies each rule (ADR 0065). The UI only shows the result.
4. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Part a: The Fee Of The Source Host (Items 1 To 3)

1. In `source_host_values`, find each recipient whose address has the form `name@domain`. The domain must have at least one dot. It must be the host name of the source feed address or a domain above that host name. Give it as a value of the source host, with its name, split and address.
2. A recipient that the earlier rules of item 7 find shows one time only.
3. In the UI, the check box of that value has the text "Leave out the fee". It is selected at the start, as each box of ADR 0291 item 9.

## Part b: A Hidden Feed (Items 4 To 8)

1. In the write, read the hidden state of the feed before and after the write.
    - Hidden before and after: queue no announcement.
    - Not hidden before and hidden after: queue the announcement with the podping (item 6).
    - Hidden before and not hidden after: queue the announcement as now (item 8).
2. The route of the outside check gives the hidden state of the feed. `writeNotice` gives no notice when the feed is hidden. This includes a stored write with no reply (item 7).
3. The Review of a hidden feed shows the line "This feed is hidden. Music Index and the apps do not list it."

## Part c: The Folder Of A Removed Feed (Items 9 To 12)

1. When a delete undo record ends, the core deletes the release folder of the feed of that record. A record ends when `clear_delete_undo` removes it, or when a new removal replaces it. An undo of the removal does not delete the folder.
2. A removal with no undo record (ADR 0227 item 17) deletes the folder at the removal.
3. Before the delete, find each file in the folder that a feed of the collection uses. Keep those files. Delete the other files, then the folder when it is empty.
4. Add a core function that gives each library folder that no feed of the collection uses, with its size. Add an API route for the list and a route that deletes the given folders. The delete route deletes only a folder of that list.
5. In the tab **Data** of Studio Settings, add a section. With one or more folders, it shows "{n} folders in the library belong to no feed." and **Delete Them…**. The sheet lists each folder with its size. It has **Delete the Folders** and **Not Now**. **Dismiss** hides the line. Keep the dismissed state in the settings of the collection, so that the line does not show again.
6. Change no file on a file host (item 12).

## Part c Rework After The Review

Main session choice, 2026-12-16. An independent review of the first part c code found ten defects. Several defects can delete a file that a feed or the pending undo still uses. The rework applies one rule: when Studio is not sure that no feed uses a file, it keeps the file. A kept file costs disk space. A deleted file that a feed uses breaks a release and cannot come back.

1. Remove the setting `library_retained_files` and each function that reads or writes it. Remove the address map of `RemovedFolder::capture` that is kept between removals.
2. The cleanup of a removal deletes only the files that the records of the removed feed name. These are its library files and its feed file. Find the name of the feed file with the rule of `give_published_folder`, which uses `public_url` before `path`. Do not walk the folder tree to delete files. A file that no record of the removed feed names stays.
3. After the file deletes, remove each empty folder from the deepest up to the removed folder. Do not remove a folder that is the folder of a feed of the collection, or that is above one.
4. Keep a file of the removed feed when one of these conditions is true:
   - Another feed of the collection has a library record with the same folder and path.
   - The file name or an address of the file occurs in the text of a feed of the collection. Search the raw bytes of the feed file, of the draft (base and draft XML) and of the written XML. Search with no XML parse, so that a feed that does not parse cannot stop the cleanup. Search for the file name in plain form and in percent-encoded form. This search finds each kind of reference: enclosure, artwork, transcript, chapters and person image.
   - The file name or an address of the file occurs in the snapshot of the pending undo record. Search each string value of that snapshot.
5. An undo record from an earlier Studio version has no `removed_folder`. Its cleanup deletes nothing.
6. When a local folder file host has a folder that is the library folder, is in it, or contains it, the cleanup deletes nothing. The delete of unused folders then refuses with an error. Compare the canonical paths.
7. The cleanup runs after the commit of the removal. It is best effort. An error in the cleanup does not fail `remove_feed`, `remove_person` or `clear_delete_undo`. Log the error with `tracing::warn!`, keep the remaining files and continue.
8. The route that removes a feed with pending host operations (near line 3687 of `routes.rs`, `discard_draft` and `Collection::delete_feed`) also runs the cleanup of item 9 of ADR 0346. Use the same core function.
9. The list of unused folders gives a folder only when no feed folder is in it or above it, the pending undo folder is not in it, and no file name in it occurs in the text of a feed or of the pending undo snapshot (item 4).
10. **Delete the Folders** examines each folder again. It refuses a folder that is a symbolic link or has one in its path. It then uses `std::fs::remove_dir_all`, which does not follow a symbolic link in the tree.
11. **Delete the Folders** does not set the dismissed state. Only **Dismiss** sets it.
12. Keep each test of the first part c that still applies. Add a test for each of these cases:
    - Release A at `Band/Album` and release B at `Band/Album/Second`. The end of the undo of A keeps each file of B.
    - Feed B uses a transcript file of A. The end of the undo of A keeps the transcript.
    - Remove A, then remove B, where B uses a file of A. The undo of B restores B, and the file of A exists.
    - A feed file that does not parse. The removal and the cleanup succeed.
    - A local folder file host on the library folder. The cleanup deletes nothing.
    - A removal through the API route with pending host operations deletes the folder.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Part a. A core test: a copy of a feed from `feeds.wavlake.com` with the recipient `wavlake@wavlake.com` in each track gives that recipient in the values of the source host. A recipient `artist@strike.me` is not in it. A recipient with the domain `com` is not in it.
- Part a. A Node test: the copy form model gives "Leave out the fee", selected at the start, for that value.
- Part b. A core test: a write of a hidden feed queues no announcement. The write that hides the feed queues one with the podping. The write that shows the feed again queues one.
- Part b. A Node test: `writeNotice` gives no notice for a hidden feed, also for a stored write with no reply.
- Part c. A core test: the end of a delete undo record deletes the release folder. A file that a different feed uses stays. An undo does not delete the folder.
- Part c. A core test: the list of folders that no feed uses gives such a folder and no folder of a feed.
- Part c. An API test: the delete route refuses a folder that a feed uses.

`bash tools/gate.sh` passes after each part.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- Part a. The copy form of a Wavlake release shows "Leave out the fee" with the split and the address.
- Part b. The Review of a hidden feed shows the line of item 5. Its feed page shows no wait notice.
- Part c. The tab **Data** shows the line, and the sheet lists the folders.

## Implementation Record

### Part a

- The core finds a fee by its recipient domain in the channel and the tracks.
- The core gives each fee one time, also when the earlier rule finds it.
- The copy form shows "Leave out the fee" with the name, split and address.
- The copy form selects the fee at the start. The core removes only the selected recipient.
- Core tests cover domain boundaries, duplicate recipients, the two detection rules, removal, retention and unchanged artist splits.
- The Node test checks the fee label, the initial selection and the missing recipient notice.
- The Rust build, the UI syntax check and `bash tools/gate.sh` passed.
- The headless copy form check used a Wavlake preview fixture. It passed in the dark and light themes, at 1280 px and 390 px.
- The fee checkbox was selected. The fit checks found no defect at 390 px and 761 px.
- Main session review: the label gives the percent of the share in the total of its block (musicindex ADR 0075 R-VALUE-4), not the raw `split`. The tests use shares that do not add up to 100.
- Part a is committed in `98620b2`.


### Part b

- The write reads the hidden state before and after the write.
- A feed that stays hidden queues no announcement.
- A write that hides or shows the feed keeps the announcement with its podping.
- The outside check gives the hidden state in its local and full responses.
- The outside check sends no Music Index request for a hidden feed.
- A hidden feed shows no write notice or wait space. Studio starts no notice polling for it.
- Review shows "This feed is hidden. Music Index and the apps do not list it."
- The core test covers the two state changes and a write that keeps the feed hidden.
- The API test checks the hidden state and confirms no Music Index requests.
- The Node test covers stored writes with no reply, pending announcements, sent announcements and failed announcements.
- The changed UI files passed the syntax checks as `.mjs` copies.
- The headless check used a hidden feed and a stored write fixture with no reply.
- Review and the feed page passed in the dark and light themes, at 1280 px and 390 px.
- The fit checks found no defect at 390 px and 761 px.
- `bash tools/gate.sh` passed, with the workspace Rust tests and all 1,350 Node tests.
- Part b is committed in `5409811`.


### Part c

- The rework applies items 1 to 12 of "Part c Rework After The Review".
- The end of a removal undo record starts cleanup after the collection commit.
- A new feed or person removal ends the record before it. An undo keeps the folder.
- A removal with pending host operations uses the same core cleanup through the API route.
- Cleanup deletes only recorded library files and the feed file. The feed file name uses the public address before the host path.
- A file with no record stays. Cleanup removes empty folders from the deepest folder to the removed folder.
- A folder of a current feed, or a folder above it, stays.
- The core keeps a file that a different library record, a raw feed reference, or a pending undo snapshot uses.
- Reference checks read the feed file, the base and draft XML values, and the written XML without an XML parse.
- The checks search plain and percent-encoded names and addresses. They include transcripts, chapters, artwork, and person images.
- The pending undo checks read each string and each stored byte array. They also read its library feed file.
- No retained-file setting or address map passes from one removal to the next.
- An older undo record without `removed_folder` deletes no file.
- Canonical path checks find overlap between the library and a local folder file host.
- With overlap, cleanup keeps all files, and the delete route refuses the selected folders.
- A cleanup error writes a warning through `tracing::warn!`. The committed removal and the undo record clear succeed.
- The core lists unused folders with their sizes. The list excludes current feed folders, pending undo folders, and referenced files.
- The delete route checks all selected paths and examines each folder again before deletion.
- The delete route refuses symbolic links in the selected path. It uses `std::fs::remove_dir_all` for each accepted folder.
- Only **Dismiss** saves the dismissed state. Deletion permits a subsequent unused folder notice.
- The Data tab, the confirmation sheet, and the sheet list from the first part c code stay.
- The first part c code passed its headless page and sheet checks in each theme. The widths were 1280 px and 390 px.
- Those fit checks also passed at 390 px and 761 px. **Not Now** kept the folder notice.
- The rework changes no UI layout. It changes no file on a file host.
- Core tests cover nested feeds, shared paths, raw references, invalid XML, pending undo dependencies, older records, overlap, and cleanup errors.
- The existing tests for undo, replacement, file host addresses, folder sizes, and symbolic links stay.
- API tests cover pending host operations, refused paths, deletion without dismissal, and saved dismissal.
- `cargo test -p studio-core` and `cargo test -p studio-api` passed.
- All 1,350 Node tests passed. The changed UI files passed syntax checks as `.mjs` copies.
- `bash tools/gate.sh` passed, with the workspace Rust tests, 1,350 Node tests, and each document check.

### Main Session Review Of Part c

- An independent review (gpt-6-astra, high) of the first part c code found ten defects. The rework section above gives the corrections.
- The main session replaced `tracing::warn!` with `eprintln!("studio: …")`, as `connector/sftp.rs` does. No crate of the workspace installs a `tracing` subscriber, so the warnings did not show. The `tracing` dependency is removed.
- The API route of a feed with pending host operations now calls `people::remove_feed`. Each draft table deletes its rows with the feed row (`ON DELETE CASCADE`), so the earlier `discard_draft` call is not necessary.
- A known limit: a common file name such as `cover.jpg` stays in the folder when the text of another feed names the same file name. This keeps a file that is not necessary. It does not delete a file that a feed uses.

Main session check on 2026-12-16: a walk with the copied desktop binary examined parts a to c in the dark theme at 1280 px and the light theme at 390 px. `$edges()` gave `[]`. The main session made two corrections. The fee row showed the name, the split and the address on one line with only spaces between them. The core text now has " · " between the parts, and the row shows "Leave out the fee" with the value on a second line. With one unused folder, the line is "1 folder in the library belongs to no feed." The preview answer of the walk was a mock, so the walk did not examine the fee detection. The core tests examine it.
