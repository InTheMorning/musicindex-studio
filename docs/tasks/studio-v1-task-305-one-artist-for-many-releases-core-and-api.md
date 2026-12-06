# Studio v1 Task 305: One Artist For Many Releases, Core And API

Decision: [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 13, 20, 21 and 22. UI findings 131 and 132 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done. Task 306 builds the UI on this task.

## Work

### Releases With No Artist (ADR 0322 item 13)

1. `crates/core/src/publisher/credits.rs`: add `pub fn releases_without_artist(collection: &Collection) -> Result<HashSet<FeedId>, PublisherError>`. It reads the models one time with `models(collection, None)`. A release is in the set when `credits` gives no artist for it: no artist page in the collection and no outside artist link. Only a release (an album, not a publisher page and not a playlist) can be in the set. Use the same release test as `check_release`.
2. `crates/api/src/routes.rs`, `list_feeds` (line 1479): each feed JSON gets `no_artist: bool` from item 1.

### The Step Of Many Releases (ADR 0322 items 20 and 21)

3. `crates/core/src/publisher/credits.rs`: move the body of the closure of `set_release_page` into a private function `change_release_page(collection, release, role, page)`. `set_release_page` calls it in `catalog_change`, as now. Its behavior does not change.
4. Add `pub fn add_releases_to_artist(collection: &Collection, artist: FeedId, releases: &[FeedId]) -> Result<ArtistReleases, PublisherError>`. `ArtistReleases` has `changed: Vec<FeedId>` and `unchanged: Vec<FeedId>`.
   - First, with no change, it checks the full request. It refuses the step with a `PublisherError` when one of these is true:
     - `artist` is not a publisher page with the role artist, or it has no `connector_id`.
     - A release is not a release of the collection (`check_release`), or it has no `connector_id` (`check_connector`).
     - A release has an artist that is not `artist`, from `credits`.
     - `releases` is empty, or it has the same ID two times.
   - A release with `artist` already goes into `unchanged`.
   - Then one `catalog_change` calls `change_release_page(collection, release, PublisherRole::Artist, Some(artist))` for each other release, in the sequence of the request. Thus the step is one Catalog step with one undo record. When a change fails, the transaction puts back each change.
5. `crates/core/src/publisher/credits.rs`: add the drafts that the step needs to `release_credit_drafts`, or add a function next to it that gives the drafts for many releases. The API uses it, as `change_release_credit` does (routes.rs line 4409).
6. `crates/api/src/routes.rs`: add `POST /feeds/{artist}/releases` with the body `{"releases": [ID, …]}`. Put the route next to `set_release_credit` (line 4444). It starts each missing draft, and it deletes the drafts that it started when the step fails, as `change_release_credit` does. The answer is `{"changed": [ID, …], "unchanged": [ID, …], "notice": TEXT, "change_set_id": …, "change_set": …}`. Use `credit_response` or the same fields. The notice is "{n} releases are now on {artist}. Not written yet." or "1 release is now on {artist}. Not written yet." Add the route to the router in `crates/api/src/lib.rs` (the Catalog routes are near line 451).

### The Place In Review (ADR 0322 item 22)

7. `crates/core/src/publisher/page_change.rs`, `CatalogPlaceParts` (line 565), `changes_to` and `catalog_place_parts` (line 598): add the artist page name. A release whose artist changes has a changed place. Update the doc comment to cite ADR 0322 item 22 and ADR 0290 item 15.
8. `crates/api/ui/movepages.js`, `catalogReview` (line 341): read the new field where the group "What changes" shows the place of a release. When the place changes only because of the artist, the release row goes below the row of its artist page, as ADR 0290 item 17 gives.

### Tests And Records

9. Each failure message names ADR 0322 and its item, and gives the fix.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Release credits | extend | crates/core/src/publisher/credits.rs | `credits` gives the artist, also an outside one. The new set and the step read it. |
| One credit change | extend | crates/core/src/publisher/credits.rs | `set_release_page` gives its body to `change_release_page`, and the step calls it for each release. |
| Catalog step | reuse | crates/core/src/publisher/page_change.rs | `catalog_change` keeps one transaction and one undo record. |
| Credit drafts | extend | crates/core/src/publisher/credits.rs | `release_credit_drafts` gives the drafts for the step. |
| Credit route | extend | crates/api/src/routes.rs | The new route uses `change_release_credit`'s draft rules and `credit_response`. |
| Feed list route | extend | crates/api/src/routes.rs | `list_feeds` gives `no_artist`. |
| Place comparison | extend | crates/core/src/publisher/page_change.rs | `CatalogPlaceParts` gets the artist. |
| Catalog Review model | extend | crates/api/ui/movepages.js | `catalogReview` reads the artist place. |

## Acceptance Criteria

Mechanical:

1. Core test: `releases_without_artist` has a release with no artist link. It does not have a release with an artist page, a release with an outside artist link, a publisher page or a playlist.
2. API test: `GET /feeds` gives `no_artist: true` only for the release of criterion 1.
3. API tests for `POST /feeds/{artist}/releases`:
   - Three releases with no artist: each has the artist after the step. The answer gives three `changed` IDs and one change set.
   - A release with this artist already is in `unchanged`, and its draft does not change.
   - Each refusal of item 4 gives an error and changes no draft and no link: a feed that is not an artist page, a read-only artist page, a read-only release, a release with a different artist, an empty list and a list with the same ID two times.
   - `POST /catalog/undo` after the step puts back the artist, the author, the following publisher and the links on the two sides of each release. Use one release with a following publisher for this test.
4. Core test: the place comparison gives a changed place when only the artist of a release changes.
5. Node test in `movepages.test.mjs`: a release with only a new artist shows in "What changes" below its artist page.
6. The tests of `set_release_page` (for example `release_credit_routes_replace_fields_give_notices_and_undo_both_sides`) still pass.
7. `cargo test -p studio-core -p studio-api`, the Node tests and `tools/gate.sh` pass.

Visual criteria: none. Task 306 has the visual checks.

## Report

Report the changed files, the new test names and the test counts. Do not commit. The main session reads the diff, runs the checks and commits.

## Result

- Sol built the task. The gate passed: 2,355 Rust tests and 1,248 Node tests.
- New Rust tests: `releases_without_artist_excludes_linked_releases_pages_and_playlists`, `artist_only_change_has_a_changed_catalog_place`, `many_artist_releases_roll_back_when_a_later_draft_is_missing`, `artist_releases_route_adds_three_in_one_step_and_undo_restores_all_drafts`, `artist_releases_route_keeps_existing_artist_drafts_and_reviews_artist_only_changes`, `artist_releases_route_refuses_invalid_requests_without_database_changes`, `feed_list_marks_only_albums_without_an_artist` and `artist_releases_route_starts_drafts_and_cleans_them_after_a_failed_step`.
- New Node test: "ADR 0322 item 22: an artist-only change shows below the artist page".

Main session check: the main session read the diff and ran the gate. The Astra review found one point. `CatalogPlaceParts` compares the artist names, not the page IDs. Thus, when a release goes from one artist page to a different page with the same title, Review does not show the release. The label and publisher parts compare names in the same way. The step of this task changes a release only from no artist to an artist. Open: a Review row for a change between two pages with the same name. It needs a text that names the two pages differently.
