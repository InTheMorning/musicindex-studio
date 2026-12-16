# Studio v1 Task 342: The Fee Of The Source Host, A Hidden Feed, And The Folder Of A Removed Feed

Source: findings 128, 188 and 192 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0346](../adr/0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) items 1 to 12.

Priority: first of tasks 342 to 346. Do the parts in the sequence a, b, c. The main session reviews and commits each part before the next part starts.

Status: parts a and b are built. Part c is not started.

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
- Part c is not started.
