> Archived: superseded by [ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) on 2026-12-23. ADR 0380 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0308: A Live Show Has No Recording

- Status: Superseded by ADR 0380
- Date: 2026-12-04
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-04. The operator selected option A for finding 102: a live show has no recording.
- Source: finding 102 of the [UI findings](../../reviews/2026-11-23-ui-findings.md).
- Technical choices: items 3 and 5 are choices of the main session. The operator can change each of them.
- Bar: crosses modules: the live page, the file picker, the API tests and the user guide. It also prevents an opposite choice by mistake. Without this record, an agent can read the "Recording" field of an earlier version as a feature that is missing.
- Changes: [ADR 0303](0303-publisher-feeds-announcements-and-show-grants.md) item 41. An `ended` live item gets no recording (item 1).
- Changes: [ADR 0173](0173-a-live-show-problem-shows-at-its-field.md) item 3. The page of a show always has the Stream section (item 4).
- Changes: [ADR 0130](../../adr/0130-the-facts-of-an-audio-file-stay-locked.md) item 6. The page of a show does not use the component of the audio facts (item 6).
- Uses: [ADR 0026](../../adr/0026-import-music-files-through-the-draft.md), [ADR 0033](../../adr/0033-a-lossless-import-gives-an-mp3-enclosure.md), [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) and [ADR 0162](0162-studio-fills-and-checks-the-stream-of-a-live-show.md).

## Context

ADR 0303 item 41 let an `ended` live item get a recording. The user imported an audio file, and the enclosure of the live item pointed to it. The stream address went out of the draft. The UI found a recording from the type of the enclosure: each `audio/` type was a recording.

On 2026-12-04 the operator ended a show with an MP3 stream. The type of that stream is `audio/mpeg`, as the type of a recorded file is. The page thus showed the stream address in the section "Recording", with a player and "Properties", and it had no Stream section (finding 102).

The operator examined the specification and two apps. The live item specification (`podcast-namespace/docs/tags/live-item.md`) gives no recording for an ended live item. Boostmebitch (`docs/downloads.md`) and Podverse refuse to download an ended live item. A publisher puts a recording in a usual `<item>`.

## Decision

1. A live show has no recording. An `ended` live item keeps its stream enclosure, its start time, its end time and its status. Studio gives no control that puts an audio file in the enclosure of a live item. This changes ADR 0303 item 41.
2. A recording of a show is a usual track. The person adds it to a release, as each other track (ADR 0026, ADR 0033).
3. The page of a show has the Stream section for each status, also `ended`. The section keeps its fields and **Check Stream**.
4. A `stream` problem always shows at the end of the Stream group. This changes ADR 0173 item 3.
5. A live item that has an audio file in its enclosure from an earlier version of Studio keeps it. The Stream section shows its address. Studio does not change the feed.
6. The file picker has no field kind for a recording. The audio facts component of ADR 0130 item 6 is thus not on the page of a show. The track page and the sheet "Add a track from an address" keep it.

## Invariants

- No feed rule in the UI (ADR 0065). The UI does not find the kind of an enclosure from its type.

## Mechanical Guards

- A Node test: the source of the page of a show has no section "Recording" and no file picker of the kind `recording`. Its failure message names this record and the fix.
- The Node test of ADR 0173 gives the Stream group for each `stream` problem.
- The API test of the recording upload of an ended show is deleted with the rule of ADR 0303 item 41.

## Visual Checks

- The page of an ended show with an MP3 stream: the Stream section shows the stream address, and the page has no section "Recording". In Light and in Dark, at 1280 px and at 390 px.

## Open Points

1. ADR 0062 item 1 names "the recording of a live item" as a field of the picker. That field no longer exists. ADR 0062 has three "Changed by" lines, the limit. The consolidation of area 6 in the [ADR consolidation plan](../../plans/adr-consolidation-plan.md) removes the entry. Until then, item 6 of this record applies.

## Alternatives Considered

- The core tells a recording from a stream by the stream check of ADR 0162, and the UI shows the value of the core. Not chosen by the operator: the specification gives no recording for a live item, and the apps do not play one.
- A button that copies an ended show into a new planned show. This record does not include it. It needs a drawing and a decision.

## Consequences

- An ended show shows the same Stream section as a planned show.
- A person who wants the recording in the feed adds a track to a release.
