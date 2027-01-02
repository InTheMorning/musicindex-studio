# ADR 0389: Podcast Episodes And New Podcasts

- Status: Accepted
- Date: 2027-01-01
- Owner: operator
- Accepted: 2027-01-01. The operator asked for as much podcast support as possible now, and for the harder decisions in later phases.
- Technical choices: each item below is a choice of the main session. The operator did not receive the items as questions and can change each of them.
- Operator choice, 2027-01-02: Studio first does the work that a music podcast needs, and then the work for each podcast. The orchestrator session relayed this choice. It does not approve a screen layout.
- Changes: [ADR 0380](0380-live-shows-playlists-and-podcasts.md) items 12, 14, 15, 17, 19 and 20. Episodes have edit controls, and Studio makes a new podcast.
- Uses: [ADR 0371](0371-tracks-audio-files-and-dates.md) for audio files and dates. [ADR 0372](0372-artwork-and-file-fields.md) for file fields. [ADR 0373](0373-editor-pages-and-fields.md) for the track page. [ADR 0377](0377-recipients-wallets-and-splits.md) for recipients. [ADR 0381](0381-the-start-and-the-add-pages.md) for new feeds.
- Bar: crosses modules (the core model, the pipeline, the feed check, the API and the editor), and opposite choice by mistake. The core numbers the tracks of a release from their sequence. Without this record, an agent applies that rule to a podcast and changes the number of each episode.

## Context

In phase 1, Studio kept each episode unchanged and showed it in a list. An artist could not correct an episode title, and could not publish an episode.

The core reads and writes an episode with the same item model as a track. The two podcasts of the phase 1 acceptance have 162 and 165 episodes and about 2,000 value time splits each. Their newest episode is first in the file. Neither feed has `podcast:episode` on each item.

Terms:

- Episode: an `<item>` of a feed with `podcast:medium` `podcast`.
- Song payments: the `podcast:valueTimeSplit` elements of an episode. They pay a different set of recipients during a part of the episode. Project term for the screen.

## Decision

### The Episode Page

1. Each row of **Episodes** opens the page of that episode. The page is the track page with episode words. It has the tabs "Episode", "Credits", "Transcript", "Payments" and "More".
2. The page edits the title, artwork, description, publication date, explicit value, audio file, alternate files, people, support links, transcripts and payments of the episode. The rules of a track apply to each of these fields.
3. The page shows "podcast" for the source of an inherited value, for example "Use the podcast cover".
4. The sequence of the existing episodes does not change. The page has no position menu. The buttons beside the title open the newer and the older episode in the sequence of the **Episodes** list.
5. A write changes only the edited elements of an episode. Chapters, song payments and each tag that Studio does not model keep their bytes.

### Song Payments

6. Studio keeps the song payments of an item when the recipients of the item change.
7. An item that returns to the recipients of its feed loses its `podcast:value`, and thus its song payments. When the item has song payments, the confirmation gives their count and says that Studio removes them. This rule applies to a track, an episode and a live show.

### New And Removed Episodes

8. **Add an Episode** opens the sheet of a new track with episode words. The new episode gets a UUIDv4 GUID and the time of the save as its publication date, as [ADR 0371](0371-tracks-audio-files-and-dates.md) items 53 and 61 to 63 give.
9. The start position of a new episode is at the newest end of the file. When the first dated episode is newer than the last dated episode, or fewer than two episodes have a date, the new episode is first. Otherwise it is last. This value is a start value of the editor.
10. The user can remove an episode. Undo restores it.
11. The core refuses a changed sequence of the existing episodes. It also refuses a changed publisher link, as before.

### Episode Number, Season And Type

12. Studio does not number the episodes of a podcast. An add or a removal changes no number.
13. "Episode number" is a field for a whole number of 1 or more. An empty field removes the number. The start value of a new episode is empty.
14. The core writes the number to `podcast:episode` and `itunes:episode`. When an episode has only one of these elements, the core changes only that element.
15. "Season number" has the same rules with `podcast:season` and `itunes:season`. "Season name" is the `name` attribute of `podcast:season`.
16. "Episode type" is a select menu for `itunes:episodeType`. It has "Full episode", "Trailer" and "Bonus". With no element, the menu shows "Full episode" and Studio writes nothing. The selection "Full episode" writes `full` only when the element exists.

### A New Podcast

17. "Add feeds" has the entry "Podcast". The form has "Podcast name", "Author", "File host" and "Feed file". The new feed has `podcast:medium` `podcast` and the other values of a new feed.
18. A new podcast needs no link to an artist, label or publisher page. Studio can write it with no episode.
19. The first tab of a podcast also edits the author, the explicit value, the categories and the show type.
20. The categories are `itunes:category` elements. Each one has a select menu for the category and one for the subcategory, from the list of Apple. A value of the feed that is not in the list stays in the menu. The core holds the list.
21. "Show type" is a select menu for `itunes:type`. It has "Episodic" and "Serial". With no element, the menu shows "Episodic" and Studio writes nothing.

### The Feed Check

22. An episode gets the date findings of a track, with their repair buttons. A missing episode file gives `missing_file` with its picker and **Choose a File…**.
23. Studio does not compare the size of an episode file with the host, and it does not examine the HTTPS form of an episode address. A podcast can have hundreds of files.
24. A new finding of an episode is a Notice or a Warning. It does not stop the write of an episode that the user did not change.

### Changes For Many Feeds

25. A recipient operation and a People operation include the episodes of a podcast. They leave each song payment unchanged, as in a release. Studio shows the changed episodes in the usual change set before the write.

## Alternatives

- Number the episodes as tracks. Not chosen: the newest episode is usually first, and a podcast can have episodes with no number.
- Sort the file by date at each save. Not chosen: the writer changes only the elements that the user changed.
- Keep song payments without recipients of the episode. Not chosen: `podcast:valueTimeSplit` has its place in a `podcast:value`, and an app uses that block in the place of the block of the feed.
- A second page for episodes with its own code. Not chosen: the fields and their rules are the same.

## Open Points

These points need their own decision, with drawings where a screen changes. The [podcast phase plan](../plans/podcast-phase-plan.md) gives their sequence.

- An editor for chapters, with chapter images.
- An editor for song payments that finds songs in Music Index.
- Episodes with a later publication time. Studio writes a file at once and has no timer on a desktop.
- Other tags: `podcast:soundbite`, `podcast:location`, `podcast:chat`, `podcast:socialInteract`, `podcast:trailer` and `podcast:updateFrequency`.
- A link from a podcast to an artist, label or publisher page.
- Apps that read only the first N items of a feed. Studio puts a new episode at the newest end, and it does not change the sequence of an old feed.

## How This Decision Is Checked

- `crates/core/tests/pipeline.rs` checks episode edits, additions, removals, numbers and the refused sequence.
- `crates/core/src/feed_check.rs` and `crates/core/src/missing_file.rs` check the findings of an episode.
- `crates/core/src/change_set.rs` checks the operations on many feeds.
- `crates/api/ui-tests/podcast.test.mjs` checks the tabs, the rows, the start position and the words of an episode.
- The agent walks the podcast page, the episode page and the form at 1280 px and at 390 px, in both themes.
- The operator writes a new episode to a real host and examines it in a podcast app.
