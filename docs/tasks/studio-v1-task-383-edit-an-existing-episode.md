# Studio v1 Task 383: Edit An Existing Episode

Decision: [ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md) items 1 to 7, 11 and 22 to 24.

Each row of **Episodes** on a podcast page opens a page that edits the episode. The page is the track page with episode words.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track page | extend | crates/api/ui/editor.js | `TrackPage` has each field. It gets an episode form with its own words, no position menu and no remove button. |
| Page list | extend | crates/api/ui/pages.js | `pageSequence('track')` and `trackTabs` give the sections and the tabs. They get an option for an episode. |
| Episode rows | extend | crates/api/ui/shell.js | `podcastEpisodes` gives the sequence of the list. Each row gets its track key. |
| Artwork sheet | extend | crates/api/ui/editor.js | `ArtworkSheet` opens for a track. It gets episode words. |
| Payments of an item | extend | crates/api/ui/values.js | `TrackPayments` has the option `noun`. It gets `episode`. |
| Confirmations | extend | crates/api/ui/confirms.js | `removeRecipients`, `removeTrackCredits` and `removeTrackFundings` get episode words and the count of the song payments. |
| Draft save | reuse | crates/core/src/pipeline.rs | `check_draft_feed_type` already permits a changed episode. |
| Feed check | extend | crates/core/src/feed_check.rs | `check` examines the dates of tracks and removes each finding of an episode. |
| Missing files | extend | crates/core/src/missing_file.rs | The picker is absent for an episode. |

## Work

1. Core: give an episode `no_pub_date` and `date_not_read` with the repairs of a track. Keep the size and HTTPS reads of `feed_reads.rs` off for a podcast. Give a missing episode file its picker.

   Examine each finding that the last filter of `check` removed for an episode. Keep out each finding that `check_item` gives for release tracks. No new finding of an episode is a Stop, unless the same condition already stops the write.
2. UI model: `podcastEpisodes` gives the track key of each row. Add a function that gives the newer and the older episode in that sequence.
3. UI: open the page `track` for a podcast. Each row of **Episodes** is a button row, as an album track row, with the changed count of `ChangedCount`. Keep the sequence of the list, newest first.
4. UI: show episode words on the page, in the Artwork sheet, in the confirmations and in each hint. The tabs are "Episode", "Credits", "Transcript", "Payments" and "More". No text on an episode page says "track", "release", "lyrics" or "disc". Use one Fluent message with a selector when two texts have the same function.
5. UI: show the episode number read-only. Show "Season" in the place of "Disc". Task 384 makes the number editable.
6. UI: when an item has song payments, the confirmation of the return to the feed recipients gives their count and says that Studio removes them. Apply this to a track, an episode and a live show.
7. UI: the links from Review, Feed Check, Undo and the Catalog panel to an episode open its page. Find each place that excludes a podcast from a track link.
8. Update `docs/user-guide/podcasts.md` and the tests that state the read-only list.
9. Update the text of the current ADRs that state a phase 1 limit for the edited parts: ADR 0371 item 64, ADR 0372 item 20 and its open point, ADR 0388 item 87 and its open point. Each text names ADR 0389.

Constraint: No feed rule in the UI (ADR 0367).

## Acceptance Criteria

Mechanical:

- A draft save with a changed episode title, date and audio address changes only these elements of that episode in the corpus feed `homegrownhits-podcast-homegrown-hits.xml`. Each other byte of the file stays.
- A changed recipient of an episode keeps each `podcast:valueTimeSplit` of that episode.
- An added, removed or moved episode still gives the refusal.
- An episode with no `pubDate` gives `no_pub_date`, and an incorrect date gives `date_not_read` with its repair.
- A missing episode file gives the picker `track-audio`. A podcast gets no size read and no HTTPS read for an episode.
- `podcastEpisodes` gives a key that `isTrack` finds.
- The function for the newer and the older episode follows the list, and gives nothing at each end.
- The tabs of an episode have the labels of item 4.

Visual:

- The Episodes list and each tab of the episode page fit at 1280 px and at 390 px, in both themes.
- The confirmation gives the count of the song payments.

## Operator Gate

- None. Task 384 has the check on a real host.
