# Studio v1 Task 384: Add And Remove An Episode

Decision: [ADR 0389](../adr/0389-podcast-episodes-and-new-podcasts.md) items 8 to 16.

The user can add an episode with its audio file, remove an episode, and set the episode number, the season and the episode type.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Add sheets | extend | crates/api/ui/editor.js | `AddTrackSheet` and `ImportSheet` add a track from an address or from files. They get episode words. |
| Draft save | extend | crates/core/src/pipeline.rs | `check_draft_feed_type`, `keep_track_numbers` and `number_tracks` hold the rules that change. |
| Item model | extend | crates/core/src/feed.rs | `Item` has `episode`, `itunes_episode` and `season`. It gets `itunes_season` and `itunes_episode_type`. |
| Review words | extend | crates/core/src/review.rs | The table that has `season` gives the name of each tag. |
| Merge fields | extend | crates/core/src | Each list that names `itunes_episode` or `season` gets the new fields. |
| Episode page | extend | crates/api/ui/editor.js | The page of task 383 gets the fields and the remove button. |
| Page module | extend | crates/api/ui/shell.js | It has `podcastEpisodes`. It gets the start position of a new episode. |

## Work

1. Core: for a podcast, permit new items and removed items. The existing items keep their relative sequence. A restored item of an Undo is permitted. The publisher link stays refused.
2. Core: do not number the items of a podcast, in the draft save and in a merge.
3. Core: accept an edited number, season and type of an episode. A release keeps the current rules for these fields. Refuse a number that is not a whole number of 1 or more, with a clear message. An existing unusual source value, such as `12.5`, stays when the user does not change it.
4. Core: write the number and the season number by the element rule of ADR 0389 item 14. The API model can give one value for the field and the core can keep the two source texts. Give the editor one field value for the number and one for the season.
5. Core: model `itunes:season` and `itunes:episodeType`. Add them to the sequence of the item elements, Review, merge, undo and changed fields. An unknown type text stays and shows in the menu.
6. UI: add **Add an Episode** to **Episodes**, above the first row. It opens the same sheets as **Add Tracks** of a release, with episode words. The new episode opens its page. The start position of ADR 0389 item 9 is a pure function in `shell.js`. Many files in one import keep the newest end rule: the last file of the selection is the newest.
7. UI: add "Episode number", "Season number", "Season name" and "Episode type" to the tab "More" in an open group, not in a fold. Add **Remove the Episode** at the end of the page, as on a track page.
8. UI: when a podcast has more than 20 episodes, the section **Episodes** has the search field of the release lists and shows the first 20 matches, then a button for the remaining episodes. Use the existing list components.
9. Examine the other functions that add items to a feed (connected apps, library import, `add_files`, drop on the page). A podcast gets the same rule or a clear refusal.
10. Update `docs/user-guide/podcasts.md`, ADR 0371 items 16 to 20 and the tests that state the phase 1 limit.

Constraint: No feed rule in the UI (ADR 0367).

## Acceptance Criteria

Mechanical:

- A new episode at the first position of `homegrownhits-podcast-homegrown-hits.xml` adds its lines and changes no other byte.
- A new episode has a GUID, the save time as `pubDate` and no number.
- A removed episode removes only its lines. An Undo gives back the source bytes.
- A moved episode gives the refusal.
- A number on an episode with no number element writes the two elements. With one element, only that element changes. An empty number removes each element that exists.
- A release keeps its numbers, and a sent number of a track has no effect.
- The start position is first for a newest-first list, last for an oldest-first list, and first with fewer than two dates.
- `itunes:episodeType` and `itunes:season` of a feed survive a read and a write with no edit.

Visual:

- The add sheets, the tab "More" and the list with its search fit at 1280 px and at 390 px, in both themes.

## Operator Gate

- Write a new episode to a real host and examine it in a podcast app. Open.

## Status

Built on 2027-01-02. Only the operator gate is open. [Operator human checks](../runbooks/operator-human-checks.md), item 24, gives its steps.

- Operator choice: **Add an Episode** opens the file sheet first. The sheet has a link to the address sheet.
- Operator choice: Review gives "Episode" and the title, with no number. A position in the file is not an episode number.
- Findings 266 and 267 of [the UI findings](../reviews/2026-11-23-ui-findings.md) give the limits of Undo and merge.
