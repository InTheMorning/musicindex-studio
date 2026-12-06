# Studio v1 Task 305a: Releases With No Draft

Decision: [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 13, 20 and 21. This task corrects a defect of task 305 (3f27e61).

Status: done.

## Defect

`releases_without_artist`, `artist_release_drafts` and `add_releases_to_artist` in `crates/core/src/publisher/credits.rs` read the models with `models(collection, None)`. Without a library, `models` gives a model only for a feed with a draft or with a copy that Studio wrote (`pipeline::written_copy`). A release that came from a file host and that the user did not open has no model. Thus:

- `releases_without_artist` leaves out that release. `GET /feeds` gives `no_artist: false` for it, and "No artist yet" does not show it.
- `POST /feeds/{artist}/releases` refuses it with "the release model is missing", from `credits`.

The main session found the defect in a walk: seven feeds added through `POST /feeds` and refreshed, with no draft, all gave `no_artist: false`.

## Work

1. `crates/core/src/publisher/credits.rs`: `releases_without_artist`, `artist_release_drafts` and `add_releases_to_artist` get a parameter `library: Option<&Library>`. Each reads the models with `models(collection, library)`. `check_artist_releases` gets the same parameter, or it gets the models from its caller. Do not change `release_credit_drafts`, `set_release_page` or `release_credits`.
2. `crates/api/src/routes.rs`: `list_feeds` and `add_artist_releases` give the workspace library, as `files_feed` does (`let library = w.library().ok();` then `library.as_ref()`).
3. Update the doc comments. Each states that the hosted copy gives the model of a release with no draft.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed models | reuse | crates/core/src/publisher/page_change.rs | `models` already reads the hosted copy when it gets a library. |
| Many release credits | extend | crates/core/src/publisher/credits.rs | The three functions of task 305 get the library. |
| Library of the workspace | reuse | crates/api/src/routes.rs | `files_feed` gives the pattern `w.library().ok()`. |

## Acceptance Criteria

Mechanical:

1. API test: a release that has a hosted copy in the library and no draft and no Studio write gives `no_artist: true` in `GET /feeds`. Read how the other API tests make a feed with no draft.
2. API test: `POST /feeds/{artist}/releases` with two such releases changes the two releases. The answer gives two `changed` IDs. `POST /catalog/undo` puts back the two releases.
3. API test: `POST /feeds/{artist}/releases` with one release that already has the artist and no draft gives it in `unchanged`, and no draft starts for it.
4. Each failure message names ADR 0322 and its item, and gives the fix.
5. The tests of task 305 still pass. `cargo test -p studio-core -p studio-api`, the Node tests and `tools/gate.sh` pass.

Visual criteria: none. The main session walks task 306 again on data with no drafts.

## Report

Report the changed files, the new test names and the test counts. Do not commit. Do not change the files of task 306: `crates/api/ui/*.js`, `crates/api/ui/styles.css` and `crates/api/ui-tests/*`. The main session reads the diff, runs the checks and commits.

## Result

- Terra built the task. The three functions get the library. The new API tests are `feed_list_marks_hosted_release_without_draft_or_write`, `artist_releases_adds_hosted_releases_without_drafts_and_undoes_them` and `artist_releases_keeps_hosted_link_without_starting_a_draft`.
- The body of `release_credit_drafts` moved into the helper `credit_drafts_from_models`, which `artist_release_drafts` also uses. The result of `release_credit_drafts` does not change.

Main session check: the main session read the diff and ran the gate. The walk on new data with no drafts gives `no_artist: true` for the five releases. **Make an Artist Page** puts the two releases of its group on the new page.
