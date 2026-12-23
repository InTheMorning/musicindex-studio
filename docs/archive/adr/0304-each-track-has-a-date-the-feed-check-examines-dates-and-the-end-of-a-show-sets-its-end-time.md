> Archived: superseded by [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) on 2026-12-23. ADR 0371 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0304: Each Track Has A Date, The Feed Check Examines Dates, And The End Of A Show Sets Its End Time

- Status: Superseded by ADR 0371
- Date: 2026-12-04
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-04 by the operator, through the questionnaire. The operator selected "Track 1 newest" for the dates of tracks that Studio adds together, and "Correct the text" for a date that the core cannot read.
- Source: the research note `research_notes/studio/rss-dates-and-live-items.md` of musicindex-research, commit `e5493b3`, with its capture `sources/captures/2026-12-04-test-album-in-apps/`. Recommendations R1 to R4.
- Technical choices: items 2, 3, 7, 12 and 16, and the `lastBuildDate` sentence of item 10, are choices of the main session. The operator can change each of them.
- Bar: crosses modules (the add forms, the core write of a date, the feed check, the live rules and the show grants). It also prevents an opposite choice by mistake: without this record, an agent keeps a new track with no `pubDate`, and "End the show" keeps an end time in the future.
- Changes: [ADR 0302](0302-feed-check.md) items 5 and 11. Two new finding kinds, and a missing item `pubDate` is not an absent optional element (items 5 to 12).
- Changes: [ADR 0303](0303-publisher-feeds-announcements-and-show-grants.md) items 40 and 48. "End the show" also sets the end time, and a show grant covers that change (items 13 to 15).
- Uses: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md), [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md), [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0093](0093-dates-and-times-use-a-picker-in-local-time.md) and [ADR 0375](../../adr/0375-undo-and-changed-fields.md). ADR 0326 items 80 to 85 give the row of the findings `no_duration`, which item 7 follows.

## Context

On 2026-12-04 the operator opened one feed that Studio wrote in four podcast apps on an iPhone. The apps showed four different dates and sequences for the same tracks. The research note gives the evidence:

- Three tracks had no `pubDate`. Each app put a different date in its place: the time of the first read, the channel date, or a fixed default date.
- Both forms that add a track send no date (`crates/api/ui/editor.js`, the add by address and the add of files). The core then writes no `pubDate`.
- The channel `pubDate` was "Sat, 26 Sep 2026 4:20:00 GMT". RFC 822 requires two digits for the hour, so the core cannot read it. A release page has no field for the channel date, so nothing showed the problem.
- The feed check has no finding for a missing date or for a date that the core cannot read.
- "End the show" changes only the status. The end time of the show stayed one year in the future, and one app showed the ended show as upcoming.

## Decision

### A New Track Gets A Date (R1)

1. Each form that adds a track gives the new track a date. The core writes it as the `pubDate` of the item (ADR 0065).
2. The tracks of one add get the time of the add and the times before it, one second apart. The first track in the sequence of the release gets the time of the add, and each next track is one second older. Thus no track has a date in the future. An app that lists the newest track first then shows the tracks in the sequence of the release. This is the choice of the operator, and the main session put the newest time at the time of the add. (Corrected 2026-12-04: the first text also said that the last track gets the time of the add. That text did not agree with the rest of this item.)
3. A track that the form adds to a release with tracks follows the same rule from the time of the add. The dates of the existing tracks do not change. This is a choice of the main session.
4. The date field of a track keeps ADR 0093. It shows the minute, and the user can change each date.

### The Feed Check Examines Dates (R2 And R3)

5. A missing `pubDate` of an item is not an "absent optional element" of ADR 0326 item 5. The research shows that each examined app then shows a different date and sequence.
6. A new finding kind `no_pub_date`, with the level Notice, applies to each track and episode with no `pubDate`. Its title is "{track} has no date". Its reason is "Each app shows a different date, and the sequence of the tracks can change."
7. The sheet shows one row above the findings `no_pub_date`, as ADR 0326 item 80 does for `no_duration`. The row says "{n} tracks have no date" or "1 track has no date". When the release has a release date, the row has the button **Use the Release Date**. Each finding keeps its own row with **Open the Track**. This is a choice of the main session.
8. **Use the Release Date** gives the first track with no date the release date, and each next track with no date is one second older, as in item 2. The core makes the change in the draft, in one edit, and one **Undo** removes it (ADR 0227). Review shows it before the write (ADR 0326 item 4). With no release date, the row has no button.
9. A new finding kind `date_not_read`, with the level Notice, applies to a channel `pubDate`, an item `pubDate` or a `lastBuildDate` whose text the core cannot read. Its reason gives the source text, as ADR 0093 item 8 does.
10. When the core can read the text after one small correction, such as a one-digit hour, the finding has the button **Correct the Date**. The repair writes the same time in the RFC 2822 form of the core. Review shows the change. The UI gets no new field for the channel date of a release. This is the choice of the operator. A `lastBuildDate` gets no button, because each write gives a new build date ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)). Its reason says that the next write corrects it. This is a choice of the main session (2026-12-04).
11. When the core cannot correct the text, a finding of an item has **Open the Track**, and the date field of ADR 0093 item 8 replaces it. A finding of the channel has no button.
12. The core gives each finding, the release date, the correction and each repair. The UI shows them and calculates no date (ADR 0065). The correction is the only text change that the core makes to a date, and it makes it only after the button. A read and a write with no edit keep the bytes (ADR 0325).

### The End Of A Show (R4)

13. When "End the show" changes the status to `ended`, and the end time is empty or later than the time of the change, the core sets the end time to the time of the change. The change is in the same draft, and Review shows it. This changes ADR 0303 item 40.
14. A show grant also covers the end time of item 13, in the same granted write as the status. This changes ADR 0303 item 48. The grant covers no other change of the end time.
15. `live::problems` gives two warnings. They do not stop a write, because the namespace makes `end` recommended and approximate:
    - The end time is earlier than the start time: "The show ends before it starts."
    - The status is `ended` and the end time is later than the time of the check: "The show has ended, but its end time is in the future."
16. A warning of item 15 shows at the field of the end time, as ADR 0173 gives for each live problem. This is a choice of the main session.

## Invariants

- No new track is written with no `pubDate`.
- No feed rule in the UI (ADR 0065). The core gives the dates, the findings, the corrections and the end time.
- The check changes no feed. Each repair changes the draft only after its button (ADR 0326 item 4).

## Mechanical Guards

- A Rust test: an add of three tracks gives three dates, one second apart, the first track at the time of the add, and no date in the future. A track added to a release with tracks keeps the dates of the other tracks.
- A Rust test: `no_pub_date` for a track with no `pubDate`, and **Use the Release Date** gives each such track a date with the rule of item 2, in one draft edit.
- A Rust test: `date_not_read` for an item date, a channel date and a `lastBuildDate` that the core cannot read; the correction of "Sat, 26 Sep 2026 4:20:00 GMT" gives "Sat, 26 Sep 2026 04:20:00 GMT"; a text that the core cannot correct gives no button.
- A Rust test: "End the show" with a future end time sets the end time to the time of the change; a past end time does not change; a granted end gives the same result.
- A Rust test of the two warnings of item 15.
- A Node test: the sheet row of item 7 with and without a release date.

## Visual Checks

- The feed check sheet of a release with three tracks with no date, with the row and **Use the Release Date**, and the same sheet after the repair in Review.
- A finding `date_not_read` of the channel with **Correct the Date**.
- A live show after **End the Show**, in Review, with the end time.
- In Light and in Dark, at 1280 px and at 390 px.

## Open Points

1. The research did not test the sequence of tracks with dates one second apart in the four apps. The operator check of the task after the build opens the release in each app again.
2. The add form of files can give one date field for all new tracks (R1 of the note). This record gives no new field. A subsequent decision can add it.

## Alternatives Considered

- The same date for each new track. Not chosen by the operator: each app then selects its own sequence.
- The first track oldest. Not chosen by the operator: an app that lists the newest track first then shows the last track at the top.
- The channel `pubDate` of a release as its release date, as for a playlist. Not chosen by the operator: it adds a field and a second source of the release date.

## Consequences

- The release date of a release, which is the earliest date of an item, is a few seconds before the time of the add.
- A release that Studio adds with no date in older versions gets the findings `no_pub_date` at the next check.
