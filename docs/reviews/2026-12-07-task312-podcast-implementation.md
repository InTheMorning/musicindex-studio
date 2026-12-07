# Task 312 implementation

The implementation follows [task 312](../tasks/studio-v1-task-312-a-podcast-and-its-live-shows.md) and ADR 0324 phase 1.
The agent did not stage or commit files.

## Components

The changes extend these existing components:

- The medium problem and medium correction pipeline accept `podcast` without case sensitivity.
- The live item core gives the medium test for the API route.
- The API feed list accepts the corrected podcast medium from a draft.
- The shell model gives the podcast type, sections, episode rows, tabs, Catalog group, and Overview part.
- The page sequence and editor use the existing channel fields, payments, support links, artwork, and live show components.
- The outside check model gives the podcast group and count words.
- The write result model gives the type word "Podcast".
- The corpus includes the two acceptance feeds without byte changes.

No new base component was necessary.
The new functions extend the components in the task table.
No CSS changed.
The UI functions select sections or format display values.
They add no feed rule to the UI (ADR 0065).

## Medium selection

The medium menu selects `suggested` when it opens.
That behavior does not change.
The core suggests `podcast` for a missing medium without item value time splits or music links.
The menu has the fourth entry "Podcast (podcast)".

## Medium gates

The locations below use the line numbers of the recorded search before this change.
The source is `.studio-dev/podcast/search-answer.md`, with its full output.
Each location has one decision below.

- `crates/core/src/medium_problem.rs:34,36,145`: podcast added, for edited mediums, correction, and the missing-medium suggestion.
- `crates/core/src/feed_check.rs:170,225,729,1011`: podcast excluded, because page requirements and release findings apply to releases.
- `crates/core/src/feed.rs:222`: podcast excluded, because an episode date is not a release date.
- `crates/core/src/playlist.rs:32`: podcast excluded, because episodes are not playlist tracks.
- `crates/core/src/collection.rs:1147,2452`: podcast excluded, because only publisher pages infer roles from release links.
- `crates/core/src/publisher.rs:78,147,270,306,332,342`: podcast excluded, because these operations select publisher pages and release links.
- `crates/core/src/publisher.rs:612,716,874,890`: podcast excluded, because these operations select release links and publisher pages.
- `crates/core/src/publisher.rs:977,1043,1056,1067,1118,1204,1357`: podcast excluded, because a podcast has no Catalog page roles or release group.
- `crates/core/src/publisher.rs:1503,1516`: podcast excluded, because publisher and release validation must refuse a podcast.
- `crates/core/src/publisher/credits.rs:72`: podcast excluded, because a podcast is not a publisher credit page.
- `crates/core/src/publisher/page_change.rs:416`: podcast excluded, because a podcast has no Catalog page roles.
- `crates/core/src/discover.rs:378,487`: podcast excluded, because publisher expansion and role inference apply to publisher pages.
- `crates/core/src/people.rs:1332,2656,4340`: podcast excluded, because only publisher pages have members.
- `crates/core/src/change_set.rs:337,2279`: podcast excluded, because these People changes require a publisher page.
- `crates/core/src/pipeline/check_repair.rs:26`: podcast added, for medium correction through the draft.
- `crates/core/src/pipeline.rs:1287,1318`: podcast excluded, because phase 1 creates no new podcast.
- `crates/core/src/pipeline.rs:5300`: podcast excluded, because address repair selects release links only.
- `crates/api/src/routes.rs:1529`: podcast added, for the corrected medium in feed rows.
- `crates/api/src/routes.rs:1562,1574`: podcast excluded, because episodes do not count as tracks or set a release type.
- `crates/api/src/routes.rs:1676,1692`: podcast excluded, because a podcast has no release page links.
- `crates/api/src/routes.rs:2213,2215,2579,2706`: podcast excluded, because phase 1 creates no new podcast or podcast release links.
- `crates/api/src/routes.rs:3895,3912`: podcast added through reuse, because the connector check applies to each feed.
- `crates/api/src/routes.rs:3943,4131,4144,4235,4283,4790,4852,9949`: podcast excluded, because these operations require release links or publisher pages.
- `crates/api/src/routes.rs:5439`: podcast added, with a core medium test and the connector check.
- `crates/api/src/routes.rs:10804,10861,10923,11055`: podcast added through reuse, because show grants have no medium restriction.
- `crates/api/ui/shell.js:52,145,152`: podcast added, for the type label, connector requirement, and read-only explanation.
- `crates/api/ui/shell.js:180`: podcast added through reuse, because the connector sets read-only status.
- `crates/api/ui/shell.js:299`: podcast added, with the live show tab and without the credits tab.
- `crates/api/ui/shell.js:621,1232`: podcast excluded, because episodes and podcasts are not release entries or albums.
- `crates/api/ui/editor.js:2476,3509,5191,5368`: podcast excluded, because these controls select release review or page links.
- `crates/api/ui/addfeeds.js:62,276,277,278,279`: podcast excluded, because phase 1 has no podcast creation form.
- `crates/api/ui/feedcheck.js:138`: podcast excluded, because page repair candidates apply to release page requirements.
- `crates/api/ui/movepages.js:344`: podcast excluded from release labels, because the type label gives "Podcast".
- `crates/api/ui/outsidecheck.js:86`: podcast added, with its own count word and panel group.
- `crates/api/ui/recipients.js:413`: podcast excluded, because release-before-page ordering does not apply to a podcast.
- `crates/api/ui/writeresult.js:87`: podcast added, for the type word "Podcast".
- `crates/app-client/src/client.rs:206`: podcast added through reuse, because the show-grant protocol has no medium restriction.
- `crates/core/src/review.rs:435,460,481`: podcast added through reuse, because the diff holds medium and live item changes.
- `crates/core/src/announce.rs:416`: podcast added through reuse, because announcements have no medium gate.
- `crates/core/src/feed/value.rs:8`: podcast added through reuse, because value blocks have no medium gate.

The recorded tests also keep their scope:

- `crates/core/src/feed_check.rs:1447,1492,1869`: podcast excluded from release findings and page requirements, with live item checks tested separately.
- `crates/core/src/medium_problem.rs:357,372`: podcast added to missing-medium suggestion tests and known-medium coverage.
- `crates/core/src/playlist.rs:83`: podcast excluded from the picker, with an episode in the test collection.
- `crates/core/tests/pipeline.rs:147`: podcast added to medium repair coverage.
- `crates/core/tests/pipeline.rs:1187`: podcast excluded, because this test creates a publisher page.
- `crates/api/src/tests.rs:1153,1721,12537`: podcast excluded, because these tests create releases, publisher pages, and playlists.
- `crates/api/src/tests/feed_check.rs:210,487`: podcast excluded from release page requirements. The connector rule applies to each feed.
- `crates/api/ui-tests/shell.test.mjs:45,960`: podcast added in the new podcast tests. Unsupported-feed tests use `video`.
- `crates/api/ui-tests/addfeeds.test.mjs:82`: podcast excluded, because phase 1 creates no new podcast.

## Checks

The last check results and the changed-file list follow below.
The screenshot checks belong to the main session, as the task specifies.
The acceptance check on the two Apache file hosts needs the owners to supply write access.

| Command | Result |
| --- | --- |
| `cargo test --workspace` | Exit status 0. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit status 0. |
| `cargo fmt --all -- --check` | Exit status 0. |
| `tools/node --test crates/api/ui-tests/*.test.*` | 1,270 passed, 0 failed. |
| `tools/node --check` on six `.mjs` copies of the changed UI files | Exit status 0 for each file. |
| `check_adr_links.py --bar-from 0214 .` | Exit status 0. |
| `python3 tools/check-doc-links.py .` | 940 files, no broken link. |
| `git diff --check` | Exit status 0. |

The corpus file sizes and SHA-256 values match the task.
The recorded test output is below.
The grant test runs for both `music` and `podcast`.

```text
test tests::apps::a_granted_live_value_changes_one_protocol_and_delete_can_remove_each ... ok
test tests::podcast_live_shows_require_a_writable_connector_and_a_supported_medium ... ok
test feed_check::tests::release_findings_apply_only_to_music_releases ... ok
test medium_problem::tests::missing_medium_suggests_podcast_only_without_music_links_or_time_splits ... ok
test playlist::tests::own_tracks_gives_the_tracks_of_the_music_feeds_only ... ok
test each_corpus_feed_writes_the_same_bytes_after_a_read ... ok
test no_corpus_live_item_gets_a_refusal_and_missing_content_links_get_warnings ... ok
test each_corpus_feed_writes_the_same_bytes_after_a_projection ... ok
test each_corpus_feed_writes_the_same_bytes_after_a_json_round_trip ... ok
test podcasts_keep_episode_guids_and_publisher_after_a_channel_edit ... ok
test correct_medium_repairs_each_problem_through_the_draft ... ok
```

The shared STE checker examined the changed guide text and this report.
It reports technical names, UI labels, and linked document titles that the local dictionary does not recognize.
These names retain their technical meaning.
The checker result is not Green.
No glossary entry changed.

## Documentation files

The new documents are this report and `docs/user-guide/podcasts.md`.
The updated documents are `docs/user-guide/README.md` and `docs/user-guide/live-shows.md`.
No document moved, and no new documentation folder was necessary.
No root document changed.
The link check found no broken link.

## Changed files

The output of `git status --short` is below.
The command used `GIT_OPTIONAL_LOCKS=0`.
The ignored check files are in `.studio-dev/podcast/`.

```text
 M crates/api/src/routes.rs
 M crates/api/src/tests.rs
 M crates/api/src/tests/apps.rs
 M crates/api/ui-tests/shell.test.mjs
 M crates/api/ui/app.js
 M crates/api/ui/editor.js
 M crates/api/ui/outsidecheck.js
 M crates/api/ui/pages.js
 M crates/api/ui/shell.js
 M crates/api/ui/writeresult.js
 M crates/core/src/feed_check.rs
 M crates/core/src/live.rs
 M crates/core/src/medium_problem.rs
 M crates/core/src/pipeline/check_repair.rs
 M crates/core/src/playlist.rs
 M crates/core/tests/corpus.rs
 M crates/core/tests/corpus/manifest.json
 M crates/core/tests/pipeline.rs
 M docs/user-guide/README.md
 M docs/user-guide/live-shows.md
?? crates/api/ui-tests/podcast.test.mjs
?? crates/core/tests/corpus/homegrownhits-podcast-homegrown-hits.xml
?? crates/core/tests/corpus/mmmusic-podcast-mutton-mead-and-music.xml
?? docs/reviews/2026-12-07-task312-podcast-implementation.md
?? docs/user-guide/podcasts.md
```
## Review corrections

The corrections changed these files:

- `crates/core/src/feed_check.rs`
- `crates/core/src/change_set.rs`
- `crates/core/tests/pipeline.rs`
- `crates/api/ui/movepages.js`
- `crates/api/ui-tests/feed-buttons.test.mjs`
- `docs/reviews/2026-12-07-task312-podcast-implementation.md`

The new core tests are:

- `podcast_episode_has_no_findings_and_live_show_is_checked`
- `podcast_publisher_links_are_not_checked_or_corrected`
- `podcast_credit_slots_exclude_episodes`
- `podcast_people_change_leaves_episode_unchanged`
- `podcast_write_preserves_each_episode_bytes`

The UI test `ADR 0319 items 7 and 9: the tab row menu opens the outline` also checks a podcast.
