# ADR 0380: Live Shows, Playlists And Podcasts

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Changed by: [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 1 to 25, on 2027-01-01. Episodes have edit controls, and Studio makes a new podcast. Items 12, 14, 15, 17, 19 and 20 have the current text.
- Supersedes: [ADR 0053](../archive/adr/0053-playlists-are-musicl-feeds-with-remote-items.md), Playlists.
- Supersedes: [ADR 0161](../archive/adr/0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md), Live item checks.
- Supersedes: [ADR 0162](../archive/adr/0162-studio-fills-and-checks-the-stream-of-a-live-show.md), Stream type and stream check.
- Supersedes: [ADR 0173](../archive/adr/0173-a-live-show-problem-shows-at-its-field.md), Live show problem positions.
- Supersedes: [ADR 0187](../archive/adr/0187-review-checks-the-stream-type-of-a-live-show.md), Stream checks in Review.
- Supersedes: [ADR 0308](../archive/adr/0308-a-live-show-has-no-recording.md), Live shows and recordings.
- Supersedes: [ADR 0323](../archive/adr/0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md), Live values.
- Supersedes: [ADR 0324](../archive/adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md), Music podcasts.
- Supersedes: [ADR 0353](../archive/adr/0353-a-live-item-has-an-alternate-enclosure-for-its-stream.md), Stream alternate enclosure.

## Context

A playlist holds references to tracks in other feeds. A music podcast has episodes and can have live shows. A live show has a main stream and can have content links and live values. Studio edits these feeds and checks live shows before a write. A feed grant lets a connected app manage live shows.

## Decision

### Playlists

1. Studio edits a writable playlist and makes a new one as it makes a new album feed. The new playlist has `podcast:medium` `musicL`. See [ADR 0381](0381-the-start-and-the-add-pages.md) for new feeds and [ADR 0368](0368-feed-types-and-feed-identity.md) items 5 and 6 for the GUID from the feed address. For a new playlist, **Find a Playlist to Copy** opens "Find a playlist to copy". See [ADR 0381](0381-the-start-and-the-add-pages.md) items 55, 57 and 63 to 65.
2. Studio sets the channel `pubDate` in the first draft of a new playlist. The first file write keeps that date. Review shows a change of that date.
3. The playlist page edits the channel title, author, description and website link. It uses the same editor as an album for the channel value routes. The Artwork sheet edits the cover. See [ADR 0372](0372-artwork-and-file-fields.md) items 8 to 14. "Language" is in "Feed settings". See [ADR 0373](0373-editor-pages-and-fields.md) items 16, 21, 22 and 28.
4. Each track is a channel `podcast:remoteItem` with `feedGuid`, `itemGuid` and `medium="music"`. Studio includes `feedUrl` and `title` when it knows them. For addresses on a `manual` file host, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 28.
5. On **Tracks**, **Find Tracks to Add** opens "Find tracks to add". In **Search Music Index**, the user selects a feed, then a track. Music Index gives the feed address and track titles. **My Releases** gives the tracks from the last read of each release with a feed GUID. It gives the public address when available.
6. A new track goes last. The user can remove a track or change its position. See [ADR 0374](0374-interface-components.md) items 63 and 64. Only one track can have the same pair of `feedGuid` and `itemGuid`. A row with no title shows the feed GUID and the item GUID. Studio does not read remote feeds to fill titles.
7. A playlist row in the release list counts the channel `podcast:remoteItem` elements. It shows "1 track" or "N tracks" after the type label.
8. A playlist has no `<item>` or `<podcast:liveItem>`. The playlist page has no music file import.
9. Editing a playlist's tracks changes only the playlist. There is no two-way link to a track's feed. For publisher page links, see [ADR 0381](0381-the-start-and-the-add-pages.md) items 51 to 53. The usual draft, diff, write and announcement apply. See [ADR 0369](0369-review-and-write.md) and [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 15 to 27.

### Music podcasts

10. Studio recognizes `podcast:medium` `podcast` in uppercase or lowercase letters. The screen word is "Podcast". Musicindex ADR 0032 R-DOT-1 gives the rule for the type dot. Studio uses the dot of a feed with no role until musicindex gives the podcast type dot and word for the apps.
11. Studio edits a podcast only on a file host that Studio can write. For a move to a writable host, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 1 to 4. For the read-only page and its text, see [ADR 0383](0383-catalog-and-overview.md) item 64.
12. Each `<item>` of a podcast is an episode. [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) gives the episode page, new episodes and removed episodes. A read and a write with no edit keep the meaning and the GUID of an episode. The collection keeps each episode GUID.
13. Studio keeps podcasts outside the release workflow. A podcast has no new link to an artist, label or publisher page. Studio preserves an existing `podcast:publisher`. A playlist picker excludes podcast episodes.
14. The feed check applies the live item checks to a podcast. It gives no release findings. [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 22 to 24 give the findings of an episode. The file check of [ADR 0384](0384-library-and-file-operations.md) items 17 and 124 to 127 applies to episode files.

    Studio reads the status of the episode file. It does not read the file size or compare the HTTPS address. A missing episode file has its picker and **Choose a File…**. See [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 22 and 23.
15. The podcast page edits the channel title, description, artwork, website, payments and support links. Payments edit the channel value block. The page has the tab **Live Shows** and its own **Episodes** section. The section lists episode titles and dates, and each row opens its episode. [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 19 to 21 give the other channel fields.
16. For "Podcasts" after "Other feeds" in the Catalog and after playlists on Overview, see [ADR 0383](0383-catalog-and-overview.md) items 32 to 34, 42, 43 and 148 to 150. "Other feeds" excludes podcasts.
17. "Add feeds" makes a new podcast. See [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 17 and 18. Studio also edits a podcast that it finds on a connected file host or that the user moves there.
18. "Type of this feed" has "Podcast (podcast)" as its fourth value. Code that selects a medium must include `podcast` or exclude it for a reason.

    For the "No tag" problem, Studio suggests "Podcast (podcast)" when two conditions apply. No item has a `podcast:valueTimeSplit`. The feed has no `podcast:remoteItem` with `medium="music"`. Studio ignores letter case in that attribute value. See [ADR 0388](0388-feed-check.md) items 58 and 59.
19. Studio has no editor for chapters or value time splits. Each one needs its own decision. A subsequent decision can also permit publisher links. See the open points of [ADR 0389](0389-podcast-episodes-and-new-podcasts.md).
20. The first acceptance requires Studio to edit Homegrown Hits and Mutton, Mead & Music. The later set is The OnlyBoosts Social Hour, Bowl After Bowl and Plebchain Radio.

### Live show fields and recordings

21. A writable podcast can have live shows, as a writable album or show feed can. The core checks the medium on the add-live-item route. The editor uses [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 36 to 41. Feed grants use [ADR 0364](0364-connected-apps-and-grants.md) items 21 to 23, 34 and 40. The app protocol is the same for an album and a podcast.
22. A live show has no recording. Studio has no control that puts an audio file in the enclosure of a live item. An `ended` item keeps its stream enclosure, start time, end time and status. The user adds a recording as a usual track. See [ADR 0371](0371-tracks-audio-files-and-dates.md).
23. The Stream section keeps its fields and **Check Stream** for each status. If an earlier Studio version put an audio file in the enclosure, Studio keeps it and shows the address in Stream. The UI does not use the media type to classify the enclosure.
24. The file picker has no `recording` field kind. The show page has no audio facts component. The track page and "Add a track from an address" use that component. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 8 and [ADR 0372](0372-artwork-and-file-fields.md) item 20.

### Live item validation

25. The main stream is the plain `enclosure`. The core refuses a write if the stream address or type is blank. The missing address gives "This show has no stream address." The missing type gives "Choose a stream type, or click Check to get the type from the stream server." See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 39 for `start` and `status` refusals.
26. The core compares the stream type with the extension of the last path part of the stream address. It ignores the query, fragment and letter case of the address. It ignores letter case and parameters after `;` in the type. The core requires a type from the table for a known extension. For an unknown or missing extension, a nonblank type is sufficient.

    | Extension | Types |
    | --- | --- |
    | `m3u8` | `application/x-mpegurl`, `application/vnd.apple.mpegurl`, `audio/mpegurl`, `audio/x-mpegurl` |
    | `mp3` | `audio/mpeg`, `audio/mp3` |
    | `aac` | `audio/aac`, `audio/aacp` |
    | `m4a` | `audio/mp4`, `audio/x-m4a` |
    | `ogg` | `audio/ogg`, `application/ogg` |
    | `opus` | `audio/ogg`, `audio/opus` |
    | `mpd` | `application/dash+xml` |

    The refusal text is "The stream type TYPE does not agree with the stream address, which ends in .EXT." A change of the table needs a change of this ADR.
27. A missing content link gives the warning "This show has no content link." The core gives each problem its level, `refusal` or `warning`. Only a refusal stops a write. It stops the write before a change on a host.
28. The draft response gives `live_problems`. The live show page shows its problems from the core. It uses Danger (`--error`) for refusals and Warning (`--warning`) for warnings. See musicindex ADR 0068 R-STATUS-1 and [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 13 and 14.
29. The page shows each problem below its field, so a new line does not move a field above it. The Show group puts `start` problems at its end. It puts `end` warnings below "End time". See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 72.

    The Stream group puts `stream` problems below **Check Stream** for each status. The Content links group puts `contentLink` problems at its end. The Status section shows the status, `status` problems and problems with no other position.
30. A read shows hosted live items with their problems. A new show starts without a stream. It needs an address and a type before the first write.

    The same validation applies to a granted write. Each live item must have a valid stream after the change. A feed grant lets the app supply the stream of a `pending` or `live` item. See [ADR 0364](0364-connected-apps-and-grants.md) items 34, 35 and 38.

### Stream check and type selection

31. Stream has "Stream address", "Stream type" and a "Check Stream" row in that sequence. Its **Check** button shows the result on the next line. The live text is "Live · TYPE · checked TIME". For a stream that is not live, the line gives the cause as a warning.
32. The core reads the stream for at most 8 seconds and reads at most 256 KiB. The check writes nothing. It gives `live`, the type from the stream server and the cause if the stream is not live. The shell's network policy applies. The server uses `Public`. See [ADR 0363](0363-the-server-sign-in-and-sessions.md).
33. The core determines if a stream is live as follows.

    - An error, a timeout or an HTTP status other than 2xx gives `live: false`.
    - An HLS playlist needs a segment and no `#EXT-X-ENDLIST`. A playlist with `#EXT-X-ENDLIST` is a recording. For a main playlist, the core checks the first variant. A failure of that variant gives its name in the cause.
    - A DASH manifest is live when its `type` is `dynamic`.
    - An audio response is live when bytes arrive and the response has no `Content-Length`. A response with a `Content-Length` is a file. An audio response has an `audio/` type or the type `application/ogg`.
34. The core supplies HLS (`application/x-mpegURL`), MP3 (`audio/mpeg`), AAC (`audio/aac`), M4A (`audio/mp4`), Ogg (`audio/ogg`) and DASH (`application/dash+xml`) for "Stream type". **Other…** opens a text field. It shows the text of a type with no menu entry. The UI keeps no copy of the stream types.
35. The core suggests a type from the stream address extension in item 26. The check supplies the server type. If the server sends an alias, the check supplies the related menu type. For example, `application/vnd.apple.mpegurl` fills HLS.

    Studio fills the type until the user selects one. An empty type counts as no selection. Studio fills it when a type is available, also after an earlier selection on the page. The page remembers the selection while open. On load, a nonblank type counts as selected. A selected type stays, with the refusal of item 26 if it disagrees with the address.
36. The core compares the selected type with the server type. Two names of the same type in item 26 agree. A disagreement adds "The stream server sends SERVER TYPE, but the stream type is LABEL." and **Use LABEL**. The button sets the server type.

    The result and warning use the menu label. A server type without a label keeps the text from the server. A type change clears the warning. This field warning permits **Go Live** and the write. Review uses its own check for the write.
37. **Go Live** checks the stream before it changes the draft status to `live`. A stream that is not live or is unreachable gives 409 `stream_not_live` and "Studio cannot go live, because the stream is not live: REASON". The draft stays as it was. A granted start uses the same check and refusal. A change to `pending` or `ended` has no status-transition stream check.

### Review and writes

38. When Review opens, the core checks the stream of each live item that the draft adds or changes. Each check lasts a maximum of 8 seconds. The check of item 32 is independent of the feed validation. A stream can be offline before the show.
39. If the stream is live and the type disagrees, Review shows "The feed gives {label}, but the stream server sends {server label}. Apps cannot play this stream." The error shows at the item and stops the write. **Use {server label}** sets the type in the draft and gives a new diff.
40. When the stream is not live, or the check gets no answer, Review shows a warning at that item. The text is "Studio could not check the stream: {cause}." The warning permits the write. A live stream with matching types gives no line. Review uses the same label and type agreement rules as the stream check.
41. The core applies the same stream check and refusal to a direct write and to a granted write. A connected app can correct the stream type through its grant.
42. The Music Index warning in [ADR 0383](0383-catalog-and-overview.md) item 100 applies only to a `music` feed. A live item does not count as an `<item>` for this warning.
43. In "Simplified" Review, the row of an added or removed live item shows its status, start and end. The times follow [ADR 0369](0369-review-and-write.md) item 15. The current text is "Added: {status}, {start} to {end}" or "Removed: {status}, {start} to {end}". The row omits missing parts and uses " to " only between two times. A time that Studio cannot read keeps its source text. With no parts to show, the row says only "Added" or "Removed".

### Live values and grants

44. A live item can have more than one `podcast:liveValue` element. Each has its own `protocol`. Studio sets at most one for each protocol. It preserves duplicate values from an external feed and edits the first for that protocol. The draft keeps a list. The diff and Review show each value separately.
45. When Studio writes a live item, it puts `socket.io` first, then `musicindex`, then other values in draft sequence. Studio sets the sequence at each write. The user cannot set the sequence. This gives Socket.IO to apps that use the first value. A client that knows `musicindex` uses it first, with `socket.io` as the fallback. See musicindex ADR 0150 R-LIVEORDER-1 for client selection.
46. "Live value" has **Socket.IO address** for the `socket.io` URI and **Music Index address** for the `musicindex` URI. An empty field removes its value from the draft for the next write. The page shows one row for each value whose protocol differs from `socket.io` and `musicindex`. The row shows its protocol, its address and **Remove**. The page has no field to add a value for another protocol.

    When the user changes **Music Index address** and the show has no Socket.IO address, the core fills it. The Music Index address must have the form `https://HOST/v1/liveitems/EVENT_ID`. The filled address is `https://HOST/event?event_id=EVENT_ID` (musicindex-live-relay ADR 0015 R-MI-1). Studio does not change a Socket.IO address that is there, because it can be on a server that is not a Music Index relay. For the same reason, Studio does not compare the two addresses, and it does not fill **Music Index address** from the Socket.IO address. A change through a feed grant fills nothing.
47. A `musicindex` value without a `socket.io` value gets a warning at **Socket.IO address**. "Podcasting 2.0 apps use only the Socket.IO address. Add it too." A `musicindex` value without the form of item 46 gets a warning at **Music Index address**. "This is not the Music Index address of a live show. It must end with /v1/liveitems/ and the event ID." Each warning permits the write.
48. The core checks each value for control characters and length. The address has at most 2048 characters, and the protocol has at most 64. A draft save that fails this check gives 422 `invalid_live_value`. For grant limits, the required origin and 400 `live_value_invalid`, see [ADR 0364](0364-connected-apps-and-grants.md) item 36.
49. A feed grant lets an app set, change or remove live values. `PUT /app/v1/feeds/{grant_id}/live-items/{guid}/live-value` sets the value for the `protocol` in the body. The app sends two requests to set two values.

    `DELETE` on that route takes optional `protocol`. It removes the value of that protocol, or all values when the app omits the protocol. The `studio-app-client` call accepts the same option. See [ADR 0364](0364-connected-apps-and-grants.md) items 34 to 36 and 41 to 44.
50. Studio uses the protocol name `musicindex` independently of the payload. Musicindex-live-relay ADR 0015 R-MI-1 defines the endpoint URI. R-MI-2 defines the discovery document. Stophammer ADR 0125 sections 1 to 5 own storage and reads.

    HitIt ADR 0123 section 5 owns the Studio calls for the two live values. HitIt ADR 0113 gives two `podcast:liveValue` tags for "Copy feed tag", with Socket.IO first. Musicindex ADR 0140 R-LIVETAB-2 gives the Rainbrook podcast list from `/podcast/v1/live-items`. The musicindex glossary owns the shared field names.

### Stream alternate enclosures

51. When Studio saves a new live item or changes one of its elements, the core supplies a default alternate enclosure for the main stream. It has the main stream type. A new `podcast:alternateEnclosure` gets `default="true"` and one `podcast:source` with the stream address. Studio copies no `length`, `bitrate`, `title` or `rel`.
52. If the main address changes, the core sets each source at the previous address to the new address. Each affected alternate enclosure gets the new type. If only the main type changes, each alternate enclosure with a source at the stream address gets the new type.
53. After these updates, the core adds the alternate enclosure first if none has a source at the stream address. The first alternate enclosure with a matching source gets `default="true"`. All others lose `default`. The core preserves each other attribute and source outside these updates.
54. A save preserves the bytes of a live item that it does not change. A read changes nothing. A hosted item gets a missing alternate enclosure at its next change. The plain enclosure and content links stay. Review shows the new alternate enclosure in the live item's diff.
55. The editor save and a granted write use the same `studio-core` step. HitIt supplies the main stream fields. See [ADR 0364](0364-connected-apps-and-grants.md) item 35. Studio generates an alternate enclosure for the main stream only and preserves the other alternate enclosures from the feed. Clients follow musicindex ADR 0150 R-SOURCEORDER-1 for source sequence.

### The next show from an ended show

56. The page of an ended show has **Plan the Next Show…** in "Status". The button opens the sheet "Plan the next show". The sheet has the title of the ended show and an empty start time. **+ Add the Show** adds a planned show to the draft and opens its page. The ended show does not change. The core refuses this action for a show with a different status.
57. The core makes the new show with a new GUID. It copies the description, the explicit flag, the stream and its alternate enclosures, the images, the people, the support links, the license, the payments and the content links. It copies only the elements that Studio models. It writes the Nostr key of a credit in the `npub` form. It leaves out a key that it cannot convert, because the write refuses such a key in a new show.
58. The core does not copy what belongs to the event of the ended show. This is each live value, the end time, `pubDate`, the duration, the season and episode numbers, the transcripts, the `podcast:txt` elements and the value time splits. A Music Index live value address holds the event ID of one show. Thus a copied address can connect the new show to the old event. A payment block that has recipients only in its time splits is also not copied. The sheet says that Studio does not copy the live value addresses and the time splits.

## Rejected Options

- Music Index as the only playlist track source. New releases from the collection can be absent from the index.
- A third playlist track source for a pasted address or GUID. The two sources meet the need with fewer controls.
- A link from every track's feed back to its playlists. A playlist is independent of the artists of its tracks, and the namespace defines no such link.
- A menu **Start from** in "Add a live show" for the next show. Each new show would get one more field, also when the user copies nothing.
- Require a content link to write a live item. The examined apps use the enclosure for playback.
- Require a live response at every write. A stream can be offline before the show.
- Warn and permit a write when a live stream sends a different type. The published type can prevent playback.
- Put **Check** next to the stream address. The address field would be too short on a phone.
- Omit **Other…** from the type menu. The user needs to set types outside the menu.
- Replace every selected type with the server type. The user can select a type on purpose.
- Check stream availability only for a user's **Go Live**. The same rule applies to a granted start.
- Offer **Go Live Anyway**. Studio requires a live stream for a start.
- Keep space for the problem in Status. That leaves an empty line away from the field.
- Classify a live enclosure as a recording with a check. A recording belongs in a usual track.
- Put the Music Index address in `podcast:txt`. An address belongs in a live value with its own protocol.
- Use `protocol="sse"` for the Music Index value. An app could not identify the Music Index endpoint by protocol.
- Put the Music Index value first in the feed. Older apps would miss Socket.IO.
- Let a grant set only Socket.IO. A connected app needs to set the two protocols.
- Treat a podcast as `music` with episodes as tracks. The index and the release checks would treat it as an album.
- Edit a podcast through a podcast hosting company's API. Studio uses a file host that it can write.
- Add alternate enclosures to unchanged live items. The writer preserves their bytes.
- Ask HitIt to supply the alternate enclosure. The core already has the stream fields.

## Open Points

- A later decision with drawings can add a list of other streams to Stream and a feed grant field for them.
- A future app that sends its own stream needs a new ADR if it must go live before its stream answers.
- The editors for chapters and value time splits each need a decision. A subsequent phase addresses the gaps of the three podcasts in the later set. See items 19 and 20.
- Admission of a new podcast with only live shows remains a Stophammer matter. Stophammer ADR 0114 section 3.6 gives the exception `MUSIC_PODCAST_ALLOW_GUIDS`.
- Change a live show on each phase 1 podcast as an acceptance check. Each owner must supply a write path to the Apache host, for example SFTP. Report to the operator if an owner cannot supply one. See the [operator human checks](../runbooks/operator-human-checks.md).
- On the server, check and start a show with a real HLS stream.
- Examine the track count and its position in the release list. See [finding 229](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files), task 148.
- The operator must check the text of an added live item in Review. See [finding 229](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files), task 151.

## How This Decision Is Checked

- `crates/api/src/tests.rs` checks playlist creation, the collection track route and the written sequence of two remote items with no `<item>`. It checks the channel `pubDate` of a new playlist before the first write. It also checks live problems in drafts, the stream menu and check response, the **Go Live** refusal and writable podcast eligibility. It checks 422 `invalid_live_value` for a draft save with a live value address longer than 2048 characters.
- `crates/core/src/playlist.rs` checks that the collection picker excludes podcast episodes. `crates/core/tests/corpus.rs` checks round trips and the preservation of podcast episodes and GUIDs. The podcast fixtures have no publisher links. The corpus tests also check warnings for missing content links.
- `crates/core/src/live.rs` checks stream validation, type suggestions and labels, and alternate enclosure creation and updates. `crates/core/tests/stream_check.rs` checks HLS, DASH, audio, timeout, error and network policy cases.
- `crates/core/tests/pipeline.rs` checks stream refusals and warnings on write and refusal of a granted start. It checks alternate enclosures on editor and granted writes and episode preservation on a podcast write.
- `crates/core/tests/live_values.rs` checks value order, existing duplicates, separate Review changes, the address form of item 46 and its warning. `crates/api/src/tests.rs` checks the fill of an empty Socket.IO address. `crates/api/src/tests/apps.rs` checks changes and removals by protocol on music and podcast feeds and origin refusals.
- `crates/core/src/live.rs` checks what the next show copies and that only an ended show gives it. `crates/api/src/tests.rs` checks the route and the unchanged ended show.
- `crates/core/src/medium_problem.rs` checks the suggested podcast medium. `crates/core/src/feed_check.rs` checks that the old GUID repair keeps an existing podcast publisher link. It checks the stream problem for a podcast live item and the absence of release findings for a podcast. It checks the Music Index warning for a `music` feed with live items and without tracks or channel `podcast:value`.
- `crates/core/src/feed_reads.rs` checks the file status read for a podcast episode. `crates/core/src/missing_file.rs` checks that a missing episode file gives a warning with no repair button.
- Node tests in `crates/api/ui-tests/` cover picker order, duplicates and summaries in `playlist.test.mjs`. See `podcast.test.mjs` for podcast fields, tabs, episodes, Catalog, Overview and the medium option.
- `live.test.mjs` checks the type menu, fill, warnings, problem positions and live value fields. It guards the Stream section and the absence of recording controls. The recording guard names the decision and the correction. `review.test.mjs` checks stream rows and local times for added and removed shows.
- Walk the playlist page, the two picker sources and a new playlist. Examine each theme at 1280 px and 390 px. Make sure that **Find Tracks to Add** stays on one line.
- Examine the Stream controls and **Other…** at 1280 px and at 390 px with touch. Use each theme. Check a live result, a warning with **Use LABEL** and a **Go Live** refusal. Examine a stream refusal and a content link warning at their fields. Add a valid stream and make sure that only the content link warning stays.
- Use **Check** on a recording. Make sure that the recording warning shows. For a live MP3 stream with a different menu type, select **Use MP3**. Make sure that the menu shows MP3 and the type warning goes away.
- At 1100 px and 390 px, examine each theme. Use touch at 390 px. Use **Check** on a stream with an empty type. Make sure that Studio fills the type and shows its menu label in the result. Put a space before the address. Make sure that Studio marks the field and stops the write.
- At 1280 px and 390 px, examine Review in each theme with a warning for a stream that is not live. Also examine a refusal for a live stream with a different type. In simplified Review, check that the added show's status and local times fit.
- At 1100 px and at 390 px with touch, paste and delete a stream address with scroll anchoring off. The stream field stays in the same position. Use each theme for screenshots. Check the position on an iPhone.
- At 1280 px and 390 px, examine an ended MP3 show in each theme. It has Stream with its address and no "Recording" section. Check the two live value fields, the missing Socket.IO warning and a row of a different protocol with **Remove**.
- At 1280 px and 390 px, examine the podcast page, **Live Shows**, **Episodes**, the Catalog row and the Overview tiles.
- The operator uses **Check Stream** and **Go Live** with live HLS and Icecast on the desktop and server.
- On the server, select **Go Live** with a stream that is not live. Make sure that Studio refuses the change.
- In Review, use a real live Icecast mount with a different stream type. Make sure that the disagreement stops the write. Select **Use {server label}**. Make sure that the write becomes available.
- The acceptance checks of the two phase 1 podcasts remain open.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0053 | 1: 1. 2: 1, 2. 3: 3. 4: 4. 5: 5. 6: 6. 7: 8. 8: 9. 9: 9. Consequences and invariants: 1, 6, 8, 9. |
| ADR 0161 | 1: 25. 2: 25. 3: 26. 4: 27. 5: 27. 6: 28, 29. 7: 30. 8: 30. 9: 25, 26. Consequences: 26, 30. |
| ADR 0162 | 1: 31. 2: 32. 3: 33. 4: 34. 5: 35. 6: 37. 7: 37. 8: 38, 41. 9: 36, 39, 40. 10: 31, 35, 36, 39, 40. Consequences: 37 and Open Points. |
| ADR 0173 | 1: 29. 2: 29. 3: 23, 29. Consequences: 29. |
| ADR 0187 | 1: 38. 2: 39. 3: 39. 4: 40. 5: 40. 6: 41. 7: 41. 8: 36, 40. Consequences: 38, 41. |
| ADR 0308 | 1: 22. 2: 22. 3: 23. 4: 29. 5: 23. 6: 24. Invariants: 23, 28. |
| ADR 0323 | 1: 44. 2: 45. 3: 44. 4: 45. 5: 50. 6: 46. 7: 47. 8: 48. 9: 49. 10: 49. 11: 49. 12: 48, 49. 13: 45, 49, 50. Consequences: 44, 45, 47, 49. |
| ADR 0324 | 1: 10. 2: 11. 3: 12. 4: 13. 5: 14. 6: 15, 20. 7: 10. 8: 21. 9: 21. 10: 16. 11: 17. 12: 18. 13: 12, 13, 15, 19. 14: complete. 15: 21, 50 and Open Points. 16: 10. Consequences: 18, 21, 49, 50. |
| ADR 0353 | 1: 25, 26, 51. 2: 51. 3: 52. 4: 52. 5: 53. 6: 53. 7: 51, 53. 8: 54. 9: 54. 10: 55. 11: 55 and Open Points. Consequences: 51, 54, 55. |
