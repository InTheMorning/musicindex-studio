# Studio v1 Task 302: Deep Folders

Decision: [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 1 to 4. UI finding 130 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done.

## Work

### The Core List (ADR 0322 item 1)

1. `crates/core/src/connector.rs`, `FileList`: add `deep_folders: Vec<String>` and `deep_folder_count: usize`. Add `pub const LIST_MAX_DEEP_FOLDERS: usize = 20;`. Add one helper on `FileList`, for example `fn note_deep_folder(&mut self, path: &str)`. It keeps each different path one time, and it counts each different path one time. After the list ends, the paths are in the sorted sequence, and only the first 20 stay. Use a `BTreeSet` during the list if that is simpler. Do not keep more than the count and the first 20 paths in the result.
2. A deep folder is a folder whose path below the root has 6 parts (`LIST_MAX_DEPTH`). The path has no slash at its end.
   - `crates/core/src/connector/local.rs`, `list` (line 324), and `crates/core/src/connector/sftp.rs`, `list` (line 780): where `depth + 1 < LIST_MAX_DEPTH` is false, call the helper with the folder path. That is `path` without the slash at the end.
   - `crates/core/src/connector/s3.rs` (line 649), `nsite.rs` (line 797) and `blossom.rs` (line 482): where `segments.len() > LIST_MAX_DEPTH`, call the helper with the first 6 segments joined by `/`.
   - A hidden name already makes each list skip the entry before the depth check. Keep this sequence, so that a hidden folder is not counted.
3. `crates/core/src/discover.rs`, `Candidates`: add the same two fields. `feed_candidates` copies them from `FileList`.

### The API (ADR 0322 items 1 to 3)

4. `crates/api/src/routes.rs`, `connector_feeds` (line 3212): the answer also gives `file_limit_reached`, `deep_folders` and `deep_folder_count`.

### The UI (ADR 0322 items 2 to 4)

5. `crates/api/ui/addfeeds.js`: add `export function deepFolderReport(result = {})`. It gives `null` when `deep_folder_count` is 0 or absent. Else it gives:
   - `heading`: "Studio did not look in {N} folders, because they are too deep below the start folder:". When `file_limit_reached` is true: "Studio did not look in {N} or more folders, because they are too deep below the start folder:". With N of 1, use "1 folder" and "1 or more folders".
   - `paths`: the `deep_folders` list.
   - `more`: "and {M} more" when `deep_folder_count` is larger than the number of paths, else `null`.
   - `hint`: "To see the feeds in them, select **Edit** and give a deeper start folder, for example the folder that holds your feeds." Give the text without the asterisks, and render **Edit** in `<strong>`. Use the form of the other hint texts of `addfeeds.js`.
6. `crates/api/ui/app.js`, `FolderFeeds` (line 3047): keep the deep folder report of the answer in state. Render it as a `<div class="notice" role="status">` first in the component, above each other output: also above "Each feed in this folder is in Studio." and above the list. When the list is empty and `asked` is false, the component now renders the deep folder notice when there is one, and else `null` as before. Each path is one line, in the class `mono`. A long path breaks with `overflow-wrap: anywhere` and does not go past the edge of the page. Reuse a class of `styles.css` that does this, or add one rule.
7. The notice stays until the user leaves the page. `FolderFeeds` already mounts after **Connect** (line 3566) and after **Find Other Feeds** (line 3481). Do not add a second notice for the route `/connectors/{id}/match`.

### Tests And Records

8. Core tests, one in each connector file, next to the depth limit test of each:
   - `local.rs`, `the_list_has_the_files_without_hidden_folders_and_with_a_depth_limit`
   - `sftp.rs`, `the_list_leaves_out_links_and_hidden_names_and_has_a_depth_limit`
   - `s3.rs`, `the_list_removes_the_prefix_and_leaves_out_hidden_and_deep_keys`
   - nsite and Blossom have no depth test now. Add one in the test module of each file, with the fake host that the other tests of that file use.
9. Each failure message names ADR 0322 and its item, and gives the fix, for example: "ADR 0322 item 1: a folder of 6 parts that the list did not open is a deep folder. Call note_deep_folder in the list of the local connector."

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| File list | extend | crates/core/src/connector.rs | `FileList` gets the deep folder paths and their count. |
| Connector lists | extend | crates/core/src/connector/local.rs | Each of the five lists calls one helper at its depth check. The other four are in the same folder. |
| Candidates | extend | crates/core/src/discover.rs | `Candidates` copies the two fields. |
| Host feeds route | extend | crates/api/src/routes.rs | `connector_feeds` gives the fields. |
| Folder search report | extend | crates/api/ui/addfeeds.js | `deepFolderReport` goes next to `folderMatchReport`. |
| Found feeds list | extend | crates/api/ui/app.js | `FolderFeeds` shows the notice. |

## Acceptance Criteria

Mechanical:

1. In each of the five connectors, a file with 7 path parts is not in the list. Its folder of 6 parts is in `deep_folders`, and `deep_folder_count` is 1. Two files below the same deep folder give a count of 1. A deep folder below a hidden folder gives a count of 0.
2. A list with 25 different deep folders gives 20 paths in the sorted sequence and a count of 25 (a core test in `local.rs`).
3. API test in `crates/api/src/tests.rs`: `GET /connectors/{id}/feeds` on a local folder with a deep feed gives `deep_folders`, `deep_folder_count` and `file_limit_reached`.
4. Node test in `crates/api/ui-tests/addfeeds.test.mjs`: `deepFolderReport` gives `null` for a count of 0. It gives the heading for 1 and for 3 folders, the "or more" heading when `file_limit_reached` is true, and "and 5 more" for a count of 25 with 20 paths.
5. `cargo test -p studio-core -p studio-api`, the Node tests and `tools/gate.sh` pass.

Visual, by the main session with a screenshot walk:

1. After **Connect** of a local folder with a feed 7 parts deep, at 1280 px and at 390 px, in Light and in Dark: the notice is above the found list. A long path breaks inside the page. The fit check gives no finding.
2. After **Find Other Feeds** on the same host: the same notice shows.

## Report

Report the changed files, the new test names and the test counts. Do not commit. The main session reads the diff, runs the checks and commits.

## Result

- Sol built the task. The main session read the diff and did the screenshot walk at 1280 px and 390 px, in Light and in Dark, after **Connect** and after **Find Other Feeds**. The notice is above the found list, the long path breaks inside the page, and the fit check gives no finding.
- Correction: with a count of 1 and no file limit, the notice says "because it is too deep" and "To see the feeds in it". ADR 0322 item 2 has the same text now.
- Correction from the Astra review: **Edit** of a host cannot change its folder, because `UpdateConnector` has no `root` and no `prefix`. Thus the hint now names **＋ Add a File Host**, and `deepFolderReport` gives the label in the field `action`. ADR 0322 items 2 and 4 have the corrected text. This item was not built before, so the ADR gets no "Changed by" line.
- Main session opinion on the review point that the notice goes during a new **Find Other Feeds**: the notice is part of the result of one search, and the new search gives its own notice. ADR 0322 item 4 now says this. No page state is added.
