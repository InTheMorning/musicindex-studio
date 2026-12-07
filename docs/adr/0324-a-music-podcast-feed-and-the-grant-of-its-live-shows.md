# ADR 0324: A Music Podcast Feed And The Grant Of Its Live Shows

- Status: Proposed
- Date: 2026-12-07
- Owner: operator
- Proposed: 2026-12-07 by the main agent session, from a task of the orchestrator session. The task gives the request and two choices of the operator on 2026-12-07. The section "Questions To The Operator" holds the open decisions. Items 6, 9, 11 and 12 depend on them.
- Changes, after the acceptance: [ADR 0008](0008-feed-types-and-feed-identity.md) item 1 (the feed types). [ADR 0303](0303-publisher-feeds-announcements-and-show-grants.md) item 36 (the feeds that hold a live item). [ADR 0321](0321-catalog-and-overview.md) item 64 (the feeds that Studio does not edit). With answer A of question 4, [ADR 0302](0302-feed-check.md) items 58 and 62 (the medium problem and its menu).
- Uses: [ADR 0299](0299-feed-moves-and-retirement.md) for the move of a feed to a file host that Studio writes. [ADR 0323](0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md) for the two live values. [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) for the checks of a live item.
- Bar: crosses repositories (Studio, Stophammer, Rainbrook, musicindex and musicindex-live-publisher). Without this record, an agent can make a podcast a release, and give its episodes the checks of a track.
- Scope note: musicindex-research `research_notes/studio/podcast-feed-type-scope.md`, commit `7377b71`. The note is advisory.

## Context

The request of the operator on 2026-12-07: "Studio must accept a new feed type: podcast. Someone with a music podcast would use it with a grant for their live shows and eventually to upload chapters + art, VTS and new episodes."

The choices of the operator on 2026-12-07:

- Studio takes a podcast feed only on a file host that Studio can write, as for music. A podcaster on a podcast hosting company moves the feed first (ADR 0299).
- Phase 1 is the feed type and the grant of its live shows, with the two live values of ADR 0323. Chapters and art, VTS entries and new episodes are later phases. This ADR does not design them. It only keeps them possible.

Facts on 2026-12-07:

- ADR 0008 item 1 and ADR 0302 item 58 name only the mediums `music`, `musicL` and `publisher`. The core list `EDITED` in `crates/core/src/medium_problem.rs` holds these three values. The list `KNOWN` holds `podcast`, so a podcast feed has no medium problem (ADR 0302 item 60).
- `isEditable` in `crates/api/ui/shell.js` opens only an album, a playlist and a publisher feed in the editor. Each other feed shows the text of ADR 0321 item 64: "This feed has the type “podcast”. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed."
- ADR 0303 item 36 puts a live item in an album feed or in a show feed (`music`). The route `add_live_item` in `crates/api/src/routes.rs` refuses each other medium. The routes of a grant have no medium check.
- The new feed route accepts only `music`, `musicL` and `publisher`. The form "Add feeds" has no podcast form.
- The release findings of the feed check apply only to `music` (`crates/core/src/feed_check.rs`, test `release_findings_apply_only_to_music_releases`).
- The Podcasting 2.0 namespace gives `podcast` as the medium of a feed with no `podcast:medium`. Many podcast feeds have no `podcast:medium`. ADR 0302 item 58 gives such a feed a medium problem when one of its items has an audio enclosure. The menu of ADR 0302 item 62 then offers only "Release (music)", "Playlist (musicL)" and "Artist or label page (publisher)".
- Stophammer ADR 0114 admits a music podcast by its known songs: VTS entries of an episode that point to a held `music` feed. A live item is not an episode. Thus Stophammer refuses a new podcast that has only live shows, unless its GUID is in `MUSIC_PODCAST_ALLOW_GUIDS`. The orchestrator takes this gap to the operator.
- Rainbrook reads only `/v1` of Stophammer at `d3523b9`. The live items of a podcast are in `/podcast/v1/live-items` (Stophammer ADR 0110 §6).
- ADR 0008 and ADR 0303 each have three "Changed by" lines. ADR 0302 has three. ADR 0321 has one.

## Decision

### The Feed Type

1. A feed with `podcast:medium` `podcast`, in uppercase or lowercase letters, is a **podcast**. Studio edits a podcast. Its screen word is "Podcast".
2. Studio edits a podcast only on a file host that Studio can write, as a release (ADR 0299). A podcast on another host shows the page of ADR 0321 item 64. Its text becomes: "This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it."
3. Each item of a podcast is an **episode**. In phase 1, Studio does not change an episode. A read and a write with no edit keep each episode with the same meaning (ADR 0008, invariants). The collection keeps each episode GUID (ADR 0008 item 3).
4. A podcast is not a release. In phase 1 it has no link to an artist, label or publisher page. Studio keeps a `podcast:publisher` that a podcast already has, with no change. A playlist does not offer an episode as a track.
5. The release findings of the feed check do not apply to a podcast. The checks of a live item (ADR 0161) apply. Phase 1 adds no finding for an episode.

### The Page Of A Podcast

6. The page of a podcast has the tabs and sections of answer A or B of question 1. Each answer has the tab **Live Shows** and a list **Episodes** with the title and the date of each episode. The list has no edit control in phase 1.
7. The type label is "Podcast". The type dot has the color that musicindex gives to a podcast (item 16).

### The Live Shows Of A Podcast

8. A live item can be in a podcast that Studio can write. This adds a third feed to ADR 0303 item 36. Each rule of ADR 0303 items 37 to 52 applies to that live item, as in an album feed. The rules of ADR 0161, ADR 0308 and ADR 0323 also apply. The core gives the medium test of the route that adds a live item.
9. A show grant of a podcast live item is the same as a grant of an album live item. The contract of the connected apps (ADR 0303 items 42 to 52, ADR 0110) does not change. musicindex-live-publisher needs no change of protocol.

### The Catalog, A New Podcast And A Feed With No Medium

10. Answer A or B of question 2 gives the place of a podcast in the Catalog panel and on Overview.
11. Answer A or B of question 3 tells if "Add feeds" can make a new podcast.
12. Answer A or B of question 4 tells if the medium menu of ADR 0302 item 62 offers "Podcast (podcast)".

### The Later Phases

13. Phase 2 (episodes with chapters and art), phase 3 (VTS entries that point to songs of the index) and phase 4 (new episodes with an upload of the audio) each get their own ADR. This ADR keeps them possible. The model keeps each episode as an item (item 3). The list **Episodes** is a separate section that a later ADR can make editable (item 6). Item 4 adds no rule against a later link.

### The Consolidations

14. ADR 0008 and ADR 0303 have three "Changed by" lines. Before this ADR changes them, one consolidation ADR restates each of them with its changes, in the form of ADR 0302 and ADR 0303. ADR 0302 gets a consolidation too with answer A of question 4. A consolidation makes no new decision. The code task of this ADR starts after the consolidations.

### Other Repositories

15. Studio does not change another repository. The main session sends these points to the orchestrator:
    - Stophammer: the gap of a new podcast with live shows only (the orchestrator has it).
    - Rainbrook: a read of `/podcast/v1/live-items` for the live shows of a podcast.
    - musicindex-live-publisher: a check that its list of shows does not expect a `music` feed. The protocol does not change (item 9).
16. musicindex owns the colors of the type dot (musicindex ADR 0032 R-DOT-1) and the screen words of a type. musicindex gives the color and the word of a podcast for the three apps. Until then, Studio uses the dot of a feed with no role.

## Questions To The Operator

### Question 1: What Does The Page Of A Podcast Edit In Phase 1?

- **A (Recommended): the channel fields and the live shows.** The page edits what a release page edits on its channel: title, description, image, website, payments (the value block) and support links. It has the tab **Live Shows** and the read-only list **Episodes**.
    - Good: a live show with no recipients of its own uses the recipients of the channel ("This show uses the release recipients"). With A, the user can correct them in Studio.
    - Bad: more screens to build and to check in phase 1.
- **B: only the live shows.** The page shows the channel fields as facts with no edit control. It has the tab **Live Shows** and the list **Episodes**.
    - Good: the smallest phase 1.
    - Bad: the user cannot correct the recipients of a live show without the recipients of its own.

```text
A                                    B
PODCAST  The Jam Hour                PODCAST  The Jam Hour
[Details] [Live Shows] [Payments]    [Live Shows]
Title        [The Jam Hour     ]     Title        The Jam Hour
Description  [Songs from ...   ]     Description  Songs from ...
EPISODES (no edit)                   EPISODES (no edit)
  Ep 12  The blues   2026-11-30        Ep 12  The blues   2026-11-30
```

### Question 2: Where Is A Podcast In The Catalog Panel And On Overview?

- **A (Recommended): its own row "Podcasts".** The left panel gets the row "Podcasts" after "Other feeds". It opens a list page of the podcasts. Overview gets a part "Podcasts" after the playlists, with a tile for each podcast.
    - Good: a podcast is easy to find, and "Other feeds" keeps its meaning of feeds that Studio does not edit.
    - Bad: a new row and a new part on Overview.
- **B: in "Other feeds".** A podcast stays in "Other feeds", but its page opens in the editor.
    - Good: no new row.
    - Bad: "Other feeds" then holds feeds that Studio edits and feeds that it does not edit.

```text
A                          B
Overview                   Overview
CATALOG                    CATALOG
  Labels / Artists ...       Labels / Artists ...
No artist yet              No artist yet
No curator yet             No curator yet
Other feeds                Other feeds      <- podcasts here
Podcasts        <- new
```

### Question 3: Can "Add Feeds" Make A New Podcast In Phase 1?

- **A (Recommended): no.** Studio edits a podcast that it finds on a connected file host, or that the user moves to one (ADR 0299). New episodes are phase 4.
    - Good: it follows the operator choice that a podcaster moves the feed first. Stophammer refuses a new podcast with no known song. Thus the index does not show a new empty podcast.
    - Bad: a person with no podcast cannot start one in Studio.
- **B: yes, a form "Make the Podcast".** It makes a podcast with a title and no episode. The user then adds live shows.
    - Good: a podcast with live shows only can start in Studio.
    - Bad: Stophammer refuses it until the gap of item 15 is closed. Podcast apps show it with no episode.

### Question 4: A Feed With No `podcast:medium` Tag

Many podcast feeds have no `podcast:medium` tag. Studio now asks the user to select a music type for such a feed (ADR 0302 items 58 and 62).

- **A (Recommended): the menu also offers "Podcast (podcast)".** The menu of ADR 0302 item 62 gets a fourth value. It is the suggested value when no item of the feed has a `podcast:valueTimeSplit` and no `music` link.
    - Good: a podcaster can give a podcast its type in one step, with no wrong type.
    - Bad: ADR 0302 then also needs a consolidation (item 14).
- **B: no change of the menu.** A podcast with no tag stays in the medium problem notice. The user adds the tag outside Studio.
    - Good: ADR 0302 does not change.
    - Bad: most podcasts on a host have no tag, so most podcasters must edit the file by hand before Studio can open it.

## Consequences

- A podcaster on a file host that Studio writes can give a show grant to musicindex-live-publisher. The live show of the podcast then gets the two live values of ADR 0323.
- Phase 1 does not make a podcast visible in Rainbrook. Stophammer and Rainbrook each need a change of their own (item 15).
- Each place in the code that selects a medium must name `podcast` or exclude it on purpose. The code task lists these places.

## Checks

Mechanical:

- A core test: a podcast with episodes reads and writes with no edit to the same meaning, and each episode GUID stays.
- An API test: the route that adds a live item accepts a podcast on a file host that Studio writes, and refuses a podcast with no such host.
- An API test: a granted change of a podcast live item writes as for an album, with the two live values of ADR 0323.
- A core test: the release findings do not apply to a podcast, and the checks of a live item apply.
- A UI test: the view model of a podcast gives the label "Podcast", the tab **Live Shows** and the list **Episodes** with no edit control.
- A UI test for answer A of question 2: the panel rows and the Overview parts give "Podcasts".

Visual, by the main session with screenshots:

- The page of a podcast at 1280 px and 390 px.
- The place of a podcast in the Catalog panel and on Overview.

## Alternatives

- A podcast as a release (`music`) with its episodes as tracks. Not chosen: an episode is not a track. Stophammer and the release checks then treat a podcast as an album.
- A podcast on a podcast hosting company, edited through its API. Not chosen: the operator chose a file host that Studio writes (ADR 0299).
- Each phase in one ADR. Not chosen: the operator asked to design phase 1 only.
