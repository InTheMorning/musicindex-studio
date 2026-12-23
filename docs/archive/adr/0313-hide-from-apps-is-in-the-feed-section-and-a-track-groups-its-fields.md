> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0313: Hide From Apps Is In The Feed Section, And A Track Groups Its Fields

- Status: Superseded by ADR 0373
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05. The operator selected each decision from drawings in a questionnaire: "Feed section, all pages" and "Track, then files".
- Changed by: [ADR 0314](0314-each-group-is-its-own-block.md) items 1 to 3, on 2026-12-05. Items 6 and 8: each group of the tab Track is its own block, with its heading above the block. The section has no heading "Track".
- Source: the screenshots of the artist page, the playlist page and the track page in Dark, 2026-12-05, and the operator questions "should we move 'hide' and 'explicit' to 'Feed' section?" and "Should track artwork come before alternate enclosure and pubdate?".
- Bar: crosses modules. The rule applies to four page kinds. Without this record, an agent can put "Hide from apps" back next to "Explicit", because ADR 0311 item 22 gave that sequence.
- Changes: [ADR 0311](0311-the-shell-and-the-editor-pages.md) items 22, 32, 33 and 38. "Hide from apps" is in the section "Feed", and "Explicit" is the last field of the first section (items 1 to 4). The tab Track has two groups (items 6 to 8).
- Changes: [ADR 0312](0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md) item 1. The first section of a release has two groups. The group "This feed" goes, and its two fields are in the section "Feed" (item 2).
- Uses: [ADR 0063](0063-one-switch-hides-a-feed-from-apps.md) item 3 (the switch), [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) items 2 and 32 (the key of a feed), [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 61 to 66 (the tiers) and UI finding 111 (the date on the tab Track).

## Context

ADR 0312 grouped the first tab of a release by the thing that each field describes. On 2026-12-05 the operator examined the artist page, the playlist page and the track page with the same method.

- "Hide from apps" writes `itunes:block` and `podcast:block` (ADR 0063 item 3). These tags tell apps to show the feed file in their lists or not. They do not describe the music. On the artist page and the playlist page, the switch is between "Website" and "Explicit", in the first section.
- "Explicit" writes `itunes:explicit`. This tag describes the content.
- Each feed page has a section "Feed" with "Feed facts" (the GUID, the file, the version and the announcement). The section has the tier `setup`.
- On a release, "Nostr profile" is the key of the release feed (ADR 0312 item 6). On an artist page or a label page, the key of the feed is the key of the artist or the label (ADR 0074 item 2).
- The tab Track has Title, the audio file with its player and "Properties", the music video (`podcast:alternateEnclosure`), Publication date, Artwork and Description, in that sequence. Artwork and Description describe the track, but they come after the files.

## Decision

### The Section Feed

1. On each feed page, the first row of the section "Feed" is "Hide from apps". "Feed facts" comes after it. This applies to a release, an album that is not a release, a publisher page and a playlist.
2. On a release, the section "Feed" starts with "Nostr profile", then "Hide from apps", then "Feed facts". The first section of a release has the groups "This release" and "Artist and label" of ADR 0312 item 1. It has no group "This feed".
3. On a publisher page, a playlist and an album that is not a release, "Nostr profile" stays in the first section. Operator choice, 2026-12-05: it stays there. The key of a publisher page and a credit is more important than the key of a release.
4. "Explicit" is the last field of the first section on each feed page. On a release, it is the last field of the group "This release".
5. The section "Feed" keeps the tier `setup`. The first section keeps the tier `identity`. The tier sequence of each page does not change (ADR 0305 items 61 to 66). "Nostr profile" stays after the field of the artist on a release, as ADR 0074 item 19 requires.

### The Tab Track

6. The tab Track has two groups, in this sequence. Each group has a heading, with the markup of the group headings of ADR 0312.
   1. "This track": Title, Artwork, Description, Publication date.
   2. "Files": the audio file with its player and "Properties", then the music video.
7. "Publication date" keeps **Use the Release Date** and the hint of ADR 0311 item 39. It stays on the tab Track (UI finding 111).
8. The two groups are in the one section of the tab Track, with the tier `identity`. The other tabs of a track do not change.

## Consequences

- Each feed page has one area for the settings of its feed file.
- The first section of each feed page holds only fields that describe the page or its content.
- A track page starts with the fields that say what the track is, as a release does.

## Alternatives

- Move "Hide from apps" only on the publisher page and the playlist. Not chosen: a release then has a group "This feed" and a section "Feed", and the pages differ.
- Keep "Hide from apps" in the first section. Not chosen: it describes the feed file, not the page.
- Move "Explicit" to the section "Feed". Not chosen: `itunes:explicit` describes the content.
- On a track, move only Artwork after Title. Not chosen: the files then divide the fields that describe the track.

## Verification

Mechanical:

- A Node test of `pages.js`: the section `feed` of each feed page has the rows of items 1 and 2, in that sequence. The first section of each feed page has no `listing`, and its last field is `explicit`. The first section of a release has the two groups of item 2.
- A Node test of `pages.js`: the section `track` has the two groups of item 6, with their fields in that sequence.

Visual (a person judges these):

- A screenshot of a release, an artist page and a playlist at 1280 px in Dark: "Hide from apps" is the first row of the section "Feed" on the two pages, and the release has "Nostr profile" above it.
- A screenshot of the tab Track at 1280 px and at 390 px in Dark: the headings "This track" and "Files", in that sequence.
