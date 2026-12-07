# Studio v1 Task 312: A Podcast And Its Live Shows

Decision: [ADR 0324](../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md), phase 1. Read it first. It owns each rule of this task. Also read [ADR 0325](../adr/0325-feed-types-and-feed-identity.md), [ADR 0326](../adr/0326-feed-check.md) items 58 to 62 and [ADR 0327](../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 36 to 52.

Status: done. ChatGPT (`gpt-6.1-sol -e medium`) made the change, and `gpt-6.1-terra -e medium` made the review corrections. `gpt-6-astra -e high` reviewed the first diff. The main session examined the diff, ran the checks and examined the screenshots.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Edited mediums and the medium problem | extend | crates/core/src/medium_problem.rs | `EDITED` gets `podcast`. The `no_tag` problem gets the suggestion of ADR 0324 item 12. |
| Feed check | extend | crates/core/src/feed_check.rs | The release findings already apply only to `music`. Make sure that a podcast gets the live item checks and no release finding. |
| Playlist track pick | reuse | crates/core/src/playlist.rs | It reads tracks only from `music` feeds. A podcast episode is thus not a track (ADR 0324 item 4). Add only a test. |
| Live item route | extend | crates/api/src/routes.rs | `add_live_item` accepts `music` and `podcast`. A core function gives the medium test (ADR 0324 item 8). |
| Medium kind and editable test | extend | crates/api/ui/shell.js | `mediumKind`, `isEditable`, `otherFeedText` and the panel rows. |
| Feed page and medium menu | extend | crates/api/ui/app.js | The podcast page and the fourth value of the medium menu. |
| Feed page sections | extend | crates/api/ui/editor.js | The channel fields and the tab **Live Shows** of a release page. |
| Live show view model | reuse | crates/api/ui/live.js | The live show page of a podcast is the live show page of an album. |
| Outside check groups | extend | crates/api/ui/outsidecheck.js | The group of a podcast is "Podcasts", not "Other feeds". |
| Real feed corpus | extend | crates/core/tests/corpus/manifest.json | The two feeds of the acceptance set go into the corpus. Each corpus test then covers them. |

## Changes

1. **Feed type (ADR 0324 item 1).** Add `podcast` to `EDITED` in `crates/core/src/medium_problem.rs`. A comparison of a medium is not case sensitive, as for the other mediums. Add one core function, for example `medium::is_podcast(medium)`, and use it at each new place.
2. **Each medium gate (ADR 0324, Consequences).** Examine each place that the search in `.studio-dev/podcast/search-answer.md` lists. At each place, add `podcast`, or leave it out on purpose. Write the decision of each place in the report, as a list with the file, the line and "podcast added" or "podcast excluded, because ...". These places exclude a podcast: the release findings, the track pick of a playlist, the release groups and release entries of the Catalog, the page links of a release, the address repair of `remoteItem` links, and the new feed route (ADR 0324 item 11).
3. **Live items (items 8 and 9).** `add_live_item` accepts a feed with the medium `music` or `podcast`. Its other rules do not change: the feed needs a connector that Studio can write. The error text of a refused medium becomes "Only an album feed or a podcast can have a live show." The routes of a show grant do not change.
4. **Medium menu (item 12).** The menu "Type of this feed" in `crates/api/ui/app.js` gets the fourth option `<option value="podcast">Podcast (podcast)</option>`. For the problem `no_tag`, the core sets `suggested` to `podcast` when no item of the feed has a `podcast:valueTimeSplit` and the feed has no `podcast:remoteItem` with `medium="music"`. Otherwise `suggested` stays as it is now. The menu selects the suggested value at the start, if the menu already uses `suggested`. If it does not, do not add a preselection, and say so in the report.
5. **Type label (items 1 and 7).** `mediumKind('podcast')` gives the label "Podcast" and the dot class of a feed with no role (item 16). `isEditable` gives true for a podcast with a connector. A podcast with no connector shows the read-only page with the text of item 2: "This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it." Each other feed keeps the text of `otherFeedText`.
6. **Podcast page (item 6).** The page of a podcast has the channel fields of a release page: title, description, image, website, payments (the value block) and support links. It has the tab **Live Shows**, as an album page. It has a section **Episodes**: a list with the title and the date of each item, newest first, with no edit control and no link to a track page. It has no track list, no credits, no release links and no "Part of" control. Put the selection of the sections in a function that a UI test can reach, for example `podcastSections(feed)` in `crates/api/ui/shell.js`. Use the existing components and CSS classes. Do not add CSS.
7. **Catalog and Overview (item 10).** The left panel gets the row "Podcasts" after "Other feeds", with the count of the podcasts. It opens a list page of the podcasts, as the row "Other feeds" opens its list. Overview gets a part "Podcasts" after the playlists, with a tile for each podcast. `otherFeeds` no longer gives a podcast. Show the row and the part only when the collection has a podcast.
8. **Phase 1 limits (items 3, 4 and 11).** "Add feeds" gets no podcast form. Studio does not change an episode. Studio keeps a `podcast:publisher` of a podcast with no change.
9. **Corpus (ADR 0324, Checks).** Copy `.studio-dev/podcast/feeds/hgh.xml` to `crates/core/tests/corpus/homegrownhits-podcast-homegrown-hits.xml` and `.studio-dev/podcast/feeds/mmm.xml` to `crates/core/tests/corpus/mmmusic-podcast-mutton-mead-and-music.xml`, with no change of a byte. Add an entry for each to `manifest.json`, with the fields of the other entries:
    - Homegrown Hits: `url` and `final_url` `https://feed.homegrownhits.xyz/feed.xml`, `fetched_at` `2026-12-07T15:19:00+00:00`, `sha256` `8d88628014fc90af7729f06780a315f98cfe0fd0d3c24ce92935aa5515236251`.
    - Mutton, Mead & Music: `url` and `final_url` `https://mmmusic.show/podcast/feed.xml`, `fetched_at` `2026-12-07T15:19:00+00:00`, `sha256` `f5db05178f9c3d719ddbb179ad37eabda510b5e5c5b5af00630b0173f8e29673`.
    - Read `bytes`, `feed_guid` and `medium` from each file.

    If a corpus test counts the feeds, change its count.
10. **User guide.** Add the page `docs/user-guide/podcasts.md`: what Studio edits in a podcast in phase 1, the live shows, the list **Episodes**, and the move to a file host. Link it from `docs/user-guide/README.md` and from `docs/user-guide/live-shows.md`.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository.
- Do not change an ADR. If a rule of ADR 0324 cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- Core test: a podcast with episodes reads and writes with no edit to the same meaning, and each episode GUID stays.
- Core test: the corpus tests pass with the two new feeds. Each one reads and writes with no edit to the same bytes, after a read, a projection and a JSON round trip.
- Core test: the release findings do not apply to a podcast. The live item checks of ADR 0161 apply to a podcast live item.
- Core test: the `no_tag` problem suggests `podcast` for a feed with no `podcast:valueTimeSplit` and no `music` link, and does not suggest it for a feed with one of them.
- Core test: the track pick of a playlist gives no episode of a podcast.
- API test: `add_live_item` accepts a podcast with a connector, and refuses a podcast with no connector and a feed with the medium `video`.
- API test: a granted change of a podcast live item writes as for an album, with the two live values of ADR 0323.
- UI test: `mediumKind('podcast')` gives "Podcast". `isEditable` gives true for a podcast with a connector. The read-only text of a podcast with no connector is the text of change 5.
- UI test: the function of change 6 gives the channel fields, the tab **Live Shows** and the list **Episodes** with no edit control, and no track list.
- UI test: the panel rows and the Overview parts give "Podcasts" after "Other feeds" and after the playlists. `otherFeeds` does not give a podcast.
- UI test: the medium menu has the option "Podcast (podcast)".
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `tools/node --test crates/api/ui-tests/*.test.*` pass.

Visual, by the main session with screenshots:

- The page of a podcast at 1280 px and 390 px: the channel fields, the tab **Live Shows** and the list **Episodes**.
- The row "Podcasts" in the Catalog panel and the part "Podcasts" on Overview.

Open item, not a criterion of this task: the acceptance check of phase 1 needs a write path, for example SFTP, to the Apache servers of the two feeds (ADR 0324, "Open Item Of The Acceptance Check").

## Report

The changed files, the list of change 2, the decision of change 4 on the preselection, the test names and their output, and `git status --short`.

## Review Corrections

An independent review of the first diff found these defects. Correct each one. The diff of the first run is in the working tree. Keep it.

1. **No finding for an episode (ADR 0324 items 3 and 5).** In `crates/core/src/feed_check.rs`, `check` gives no finding for an episode of a podcast. For a podcast, skip the loop over `feed.items` (the date checks and `check_item`). At the end of `check`, for a podcast, remove each finding whose `entry` is the GUID of an episode. Each other check of the channel and of the live items stays. A repair thus cannot change an episode.
2. **No People proposal for an episode (item 3).** In `crates/core/src/change_set.rs`, `credit_slots` gives no slot for an episode of a podcast. Each other place that makes a People proposal or a change for an item of a podcast follows the same rule. Find them with `grep -n "items/" crates/core/src/change_set.rs crates/core/src/people.rs`.
3. **The `podcast:publisher` stays (item 4).** For a podcast, `old_links`, `correct_old_links` and `check_links` in `crates/core/src/feed_check.rs` do not include the entries of `feed.publisher`. A repair thus does not change the publisher block.
4. **Narrow tab menu.** In `crates/api/ui/movepages.js`, `tabRowMenuItems` gives the label "Sections" for a podcast, as for a playlist.
5. **Tests.**
    - Core test: a podcast with an episode with no date, no duration and an `http` enclosure gives no finding with that episode GUID. A pending live item with no stream in the same feed still gives its live item problem.
    - Core test: a podcast with a `podcast:publisher` `remoteItem` that has an old GUID gives no old link finding, and `correct_old_links` does not change it.
    - Core test: `credit_slots`, or the public function that uses it, gives no slot for an episode of a podcast with episode credits.
    - Pipeline test in `crates/core/tests/pipeline.rs`: a podcast draft with a changed channel title and a new live item writes each episode with no change of a byte. Compare the text of each `<item>` element before and after the write.
    - UI test: `tabRowMenuItems` gives "Sections" for a podcast.

Not changed, with the reason:

- `live::accepts_medium(None)` stays true. A feed with no medium is an album for the UI, as before this task.
- `PodcastPage` follows the section pattern of `PlaylistPage` and `AlbumPage`. It is not a copy of a component.

The constraints of this task apply. Run the checks of the acceptance criteria again. Add to the report file `docs/reviews/2026-12-07-task312-podcast-implementation.md` a section "Review corrections" with the changed files and the new test names.

## Implementation checks

- Review: points 1, 2, 3, 5 and 6 of the review were correct, and the section "Review Corrections" gives their corrections. The main session did not accept two points, and that section gives the reason.
- The screenshots of the main session found one more defect: the feed check read the file address of each episode, and the sheet showed a row "Not read" for each episode. The main session corrected it. `jobs_of` in `crates/core/src/feed_reads.rs` sends no read for an episode of a podcast. The test is `the_episodes_of_a_podcast_get_no_read`.
- The main session ran `tools/gate.sh`. It runs the cargo tests, Clippy, the format check, the UI tests and the document checks, and each check passed.
- Screenshots of a served Studio with a copy of Mutton, Mead & Music on a local file host are in `.studio-dev/task312/shots/`. At 1280 px and 390 px they show: the row "Podcasts" in the Catalog panel, the part "Podcasts" on Overview, the page of the podcast with the fields Title, Artwork, Description and Website, and the list **Episodes** with 165 rows and no control. They also show the tab **Live Shows** with the ended live show, and the tab **Payments** with the support links. `$edges()` found no defects.
