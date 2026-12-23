> Archived: superseded by [ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) on 2026-12-23. ADR 0380 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0324: A Music Podcast Feed And The Grant Of Its Live Shows

- Status: Superseded by ADR 0380
- Date: 2026-12-07
- Owner: operator
- Proposed: 2026-12-07 by the main agent session, from a task of the orchestrator session. The task gives the request and two choices of the operator on 2026-12-07. The operator answered questions 1 to 4 on 2026-12-07, through the orchestrator session. The section "Answers Of The Operator" gives them.
- Accepted: 2026-12-07 by the operator, through the orchestrator session. The operator selected option B of the open point in the section "Feed Findings": The OnlyBoosts Social Hour moves to the later set.
- Changed by: [ADR 0364](../../adr/0364-connected-apps-and-grants.md) items 21 to 23, 34 and 40, on 2026-12-23. It restates the change of the archived [ADR 0328](0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) items 1 to 5, on 2026-12-08. Item 9: a feed grant covers the live items of a podcast.
- Changes: [ADR 0325](0325-feed-types-and-feed-identity.md) item 1. A podcast is a feed type of Studio (item 1).
- Changes: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) item 36. A live item can be in a podcast that Studio can write (item 8).
- Changes: [ADR 0321](0321-catalog-and-overview.md) items 32, 42, 43 and 64. The panel row "Podcasts", the part "Podcasts" of Overview and the text of a podcast that Studio cannot write (items 2 and 10).
- Changes: [ADR 0326](0326-feed-check.md) items 58 and 62. The medium menu offers "Podcast (podcast)" (item 12).
- Uses: [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) for the move of a feed to a file host that Studio writes. [ADR 0323](0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md) for the two live values. [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) for the checks of a live item.
- Bar: crosses repositories (Studio, Stophammer, Rainbrook, musicindex and musicindex-live-publisher). Without this record, an agent can make a podcast a release, and give its episodes the checks of a track.
- Scope note: musicindex-research `research_notes/studio/podcast-feed-type-scope.md`, commit `7377b71`. The note is advisory.

## Context

The request of the operator on 2026-12-07: Studio accepts a new feed type, the podcast. The owner of a music podcast uses it with a grant for the live shows. Later, the owner also uses it to upload chapters and art, VTS entries and new episodes.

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
2. Studio edits a podcast only on a file host that Studio can write, as a release (ADR 0299). A podcast on another host shows the page of ADR 0345 item 64. Its text becomes: "This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it."
3. Each item of a podcast is an **episode**. In phase 1, Studio does not change an episode. A read and a write with no edit keep each episode with the same meaning (ADR 0325, invariants). The collection keeps each episode GUID (ADR 0325 item 3).
4. A podcast is not a release. In phase 1 it has no link to an artist, label or publisher page. Studio keeps a `podcast:publisher` that a podcast already has, with no change. A playlist does not offer an episode as a track.
5. The release findings of the feed check do not apply to a podcast. The checks of a live item (ADR 0161) apply. Phase 1 adds no finding for an episode.

### The Page Of A Podcast

6. The page of a podcast edits the channel fields that a release page edits: title, description, image, website, payments (the value block) and support links. It has the tab **Live Shows** and a list **Episodes** with the title and the date of each episode. The list has no edit control in phase 1 (answer A of question 1).

    Phase 1 is accepted when Studio edits each podcast of the acceptance set: Mutton, Mead & Music and Homegrown Hits. The OnlyBoosts Social Hour, Bowl After Bowl and Plebchain Radio are the later set. A later phase closes their gaps (question 1). The section "Feed Findings" gives the facts of each feed.
7. The type label is "Podcast". The type dot has the color that musicindex gives to a podcast (item 16).

### The Live Shows Of A Podcast

8. A live item can be in a podcast that Studio can write. This adds a third feed to ADR 0327 item 36. Each rule of ADR 0327 items 37 to 41 and of ADR 0364 applies to that live item, as in an album feed. The rules of ADR 0161, ADR 0308 and ADR 0323 also apply. The core gives the medium test of the route that adds a live item.
9. The feed grant of a podcast is the same as the feed grant of an album (ADR 0364 items 21 to 23). The contract of the connected apps does not change. musicindex-live-publisher needs no change of protocol.

### The Catalog, A New Podcast And A Feed With No Medium

10. The left panel gets the row "Podcasts" after "Other feeds". It opens a list page of the podcasts. Overview gets a part "Podcasts" after the playlists, with a tile for each podcast. "Other feeds" keeps only the feeds that Studio does not edit (answer A of question 2).
11. "Add feeds" does not make a new podcast in phase 1. Studio edits a podcast that it finds on a connected file host, or that the user moves to one (ADR 0299) (answer A of question 3).
12. The medium menu of ADR 0326 item 62 gets the fourth value "Podcast (podcast)". It is the suggested value when no item of the feed has a `podcast:valueTimeSplit` and no `music` link (answer A of question 4).

### The Later Phases

13. Phase 2 (episodes with chapters and art), phase 3 (VTS entries that point to songs of the index) and phase 4 (new episodes with an upload of the audio) each get their own ADR. This ADR keeps them possible. The model keeps each episode as an item (item 3). The list **Episodes** is a separate section that a later ADR can make editable (item 6). Item 4 adds no rule against a later link.

### The Consolidations

14. ADR 0008, ADR 0302 and ADR 0303 had three "Changed by" lines. Before this ADR changes them, one consolidation ADR restates each of them with its changes. A consolidation makes no new decision. [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) restates ADR 0008, [ADR 0326](0326-feed-check.md) restates ADR 0302 and [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) restates ADR 0303. The code task of this ADR starts after the consolidations.

### Other Repositories

15. Studio does not change another repository. The main session sends these points to the orchestrator:
    - Stophammer: the gap of a new podcast with live shows only (the orchestrator has it).
    - Rainbrook: a read of `/podcast/v1/live-items` for the live shows of a podcast.
    - musicindex-live-publisher: a check that its list of shows does not expect a `music` feed. The protocol does not change (item 9).
16. musicindex owns the colors of the type dot (musicindex ADR 0032 R-DOT-1) and the screen words of a type. musicindex gives the color and the word of a podcast for the three apps. Until then, Studio uses the dot of a feed with no role.

## Answers Of The Operator

The operator answered on 2026-12-07. The orchestrator session sent the answers.

- Question 1: answer A, with an acceptance set. Studio grows step by step to a full podcast feed editor, and music show features come first. The OnlyBoosts Social Hour, Mutton, Mead & Music and Homegrown Hits must be editable in Studio. A later phase finds out if Studio can also edit Bowl After Bowl and Plebchain Radio. Item 6 gives it. The decision of the open point in the section "Feed Findings" moved The OnlyBoosts Social Hour to the later set.
- Question 2: answer A, the row "Podcasts" and a part on Overview. Item 10 gives it.
- Question 3: answer A, no new podcast in phase 1. Item 11 gives it.
- Question 4: answer A, the menu offers "Podcast (podcast)". Item 12 gives it, with the consolidation of ADR 0302 (item 14).

The drawings of the questions are in the commit of the proposal, `f3aa9f5`.

## Feed Findings

The main session read the five feeds on 2026-12-07. The addresses are from the Podcast Index (PI). The host is from the HTTP headers and the address. A probe test read each file with the core reader, wrote it with no edit, and then wrote it with a changed channel title. The probe is not in the repository.

| Feed | Set | Address | Host | Studio writes the host | `podcast:medium` | Items | Live items |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Homegrown Hits | acceptance | `https://feed.homegrownhits.xyz/feed.xml` (PI 6611624) | Apache on its own domain | Not known | `podcast` | 162 | 1, with no live value |
| Mutton, Mead & Music | acceptance | `https://mmmusic.show/podcast/feed.xml` (PI 6594523) | Apache on its own domain | Not known | `podcast` | 165 | 1 ended, with a `socket.io` live value |
| The OnlyBoosts Social Hour | later | `https://serve.podhome.fm/rss/de0bcde8-964b-4d71-9280-85d0ca2682c8` (PI 8125803) | podhome.fm, a podcast hosting company | No | `podcast` | 3 | 0 |
| Bowl After Bowl | later | `https://feed.bowlafterbowl.com/feed.xml` (PI 946122) | Apache on its own domain | Not known | no tag | 470 | 2, each with a `socket.io` live value |
| Plebchain Radio | later | `https://feeds.fountain.fm/xRzQd3loNa0ItnvWXcOz` (PI 6414268) | Fountain, a podcast hosting company | No | `podcast` | 183 | 0 |

The channel elements that Studio drops or changes on a write:

- Each of the five feeds reads and writes with no edit to the same bytes. The JSON round trip of the model also gives the same bytes.
- A changed channel title changes only the title line in each feed. Studio thus drops no channel element and changes no other channel element.
- A write of the pipeline also sets `lastBuildDate` (ADR 0127) and the generator tag (ADR 0265), by design.

Other facts:

- Homegrown Hits has 1999 `podcast:valueTimeSplit` entries and 161 chapter files. Its live item gets the warning of ADR 0161 for a missing content link.
- Mutton, Mead & Music has `podcast:locked` `yes`. The old address on DigitalOcean Spaces gave 502.
- Bowl After Bowl has no `podcast:medium`. Item 12 gives it the type "Podcast" in one step. One live item is pending on 2026-12-08.
- "Not known": the HTTP headers do not tell if the owner can give Studio a connector (for example SFTP) to the Apache server. This is an inference from the headers only.

### The Decision Of The Open Point

The OnlyBoosts Social Hour was in the first acceptance set, but its host is podhome.fm. Studio writes only a file host (item 2, ADR 0299). The operator did not widen the host choice. The operator had two options:

- A: the owner moves the feed to a file host (ADR 0299) before the acceptance check of phase 1.
- B: The OnlyBoosts Social Hour moves to the later set.

The operator selected B on 2026-12-07. The acceptance set is Homegrown Hits and Mutton, Mead & Music.

### Open Item Of The Acceptance Check

The acceptance check of phase 1 needs a write path from Studio to the Apache servers of Homegrown Hits and Mutton, Mead & Music, for example SFTP. The owner of each feed gives the connector. This item does not stop the acceptance of this ADR. If an owner cannot give a write path, the main session reports it to the operator.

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
- A UI test: the panel rows and the Overview parts give "Podcasts" (item 10).
- A UI test: the medium menu offers "Podcast (podcast)", and suggests it for a feed with no `podcast:valueTimeSplit` and no `music` link (item 12).
- A core test: each feed of the acceptance set reads and writes with no edit to the same bytes, from a copy in the test data.

Visual, by the main session with screenshots:

- The page of a podcast at 1280 px and 390 px.
- The place of a podcast in the Catalog panel and on Overview.

## Alternatives

- A podcast as a release (`music`) with its episodes as tracks. Not chosen: an episode is not a track. Stophammer and the release checks then treat a podcast as an album.
- A podcast on a podcast hosting company, edited through its API. Not chosen: the operator chose a file host that Studio writes (ADR 0299).
- Each phase in one ADR. Not chosen: the operator asked to design phase 1 only.
