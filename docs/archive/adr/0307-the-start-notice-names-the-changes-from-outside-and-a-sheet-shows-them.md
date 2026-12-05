> Archived: superseded by [ADR 0315](../../adr/0315-only-a-conflict-from-outside-gives-a-notice.md) on 2026-12-05. No rule of this ADR stays live.

# ADR 0307: The Start Notice Names The Changes From Outside, And A Sheet Shows Them

- Status: Superseded by ADR 0315
- Date: 2026-12-04
- Owner: operator
- Accepted: 2026-12-04 by the operator. Findings 63 and 64 of the [UI findings](../../reviews/2026-11-23-ui-findings.md) give the operator choices of 2026-12-03 in words and the drawing of 2026-12-04.
- Technical choices: items 3, 6 to 9 and 14 are choices of the main session. The operator can change each of them.
- Revised: 2026-12-05. Items 11 and 13: a feed with no earlier copy has no count in its row and in its title (UI finding 104).
- Bar: crosses modules (the collection, the start step of the pipeline, the API and the notice of Overview). It is difficult to change later, because the collection keeps a new copy of each feed. It also prevents an opposite choice by mistake: without this record, an agent calculates the difference in the UI, against ADR 0278 item 70.
- Changes: [ADR 0288](../../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) items 9 and 10. The notice has new texts and the button **What Changed**, and the list shows the changes (items 1 to 5 and 10 to 13).
- Uses: [ADR 0269](../../adr/0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) for the name of the writer of a hosted file. [ADR 0274](../../adr/0274-a-text-names-a-music-feed-a-release.md) and `kindsText` for the count words. [ADR 0014](../../adr/0014-collection-in-sqlite.md) for the snapshots. [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) and the Review lines for the lines of a change. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md). [ADR 0278](../../adr/0278-people.md) item 70: the core calculates each difference.
- Uses: musicindex ADR 0085 R-MSG-1 for the text of a notice.

## Context

On 2026-12-03 the start notice said "Studio took 2 newer files from outside Studio. Your edits stay." with **Show the List**. The list named the feeds and opened each feed page, which then said "No changes". The person could not see what changed. The word "files" is a word of the file host, and "Your edits stay" showed also for a feed with no edits.

The collection does not keep the earlier file of a feed with no draft. A read records the version and the state, and a snapshot is made only before a write (ADR 0014). Thus no part of Studio can show the difference after a take.

## Decision

### The Notice (Finding 63)

1. After the start step, the notice of the taken and merged feeds names the feeds with the count words of `kindsText`, for example "1 release and 1 page".
2. With only taken feeds, the notice says "{KINDS} changed outside Studio. Studio now shows the new versions."
3. With only merged feeds, the notice says "{KINDS} changed outside Studio. Studio added the changes to your edits."
4. With taken and merged feeds, the notice says "{KINDS} changed outside Studio. Studio now shows the new versions, and your edits stay." This is a choice of the main session.
5. The button of the notice is **What Changed**. The notice tells the person that no selection is necessary. The notice of the feeds that wait for a choice (ADR 0288 item 9) does not change.

### The Copy Of The Earlier File

6. The collection keeps one copy of the last file that Studio read or wrote for each feed, with its version. Each read and each write replaces it. A schema migration adds it at the end of `MIGRATIONS`.
7. At a start step that gives `taken` or `merged`, the core records one change from outside: the feed, the earlier copy, the new file, the writer of ADR 0269, the count of changes and the time.
8. The count of changes is the count of the places that Review shows between the earlier copy and the new file, with the walk of `changed_places`.
9. The collection keeps the changes of the last start only. The next start step deletes the earlier records of the changes from outside.
10. A feed with no earlier copy, for example the first start after the update, gets a record with no lines. Its row says "Studio has no earlier copy". The sheet of item 13 then says that Studio cannot show the changes of this file.

### The List And The Sheet (Finding 64)

11. **What Changed** opens the sheet "What changed outside Studio". It has one row for each record of the last start. A row gives the name of the feed, the count of changes and the writer, for example "3 changes · Wavlake". A row with no writer gives only the count. A row with no earlier copy (item 10) gives no count, because Studio cannot count its changes. It gives only the writer.
12. The sheet replaces the list sheet of ADR 0269 item 16 for the notice of the start step. The banner of ADR 0269 item 17 keeps its own list.
13. A row opens a read-only sheet with the title "{feed}: {count} changes · {writer}". A feed with no earlier copy gets the title "{feed} · {writer}", or only "{feed}" with no writer. It shows the lines of a Review between the earlier copy and the new file, with "Before" and "After". The sheet has **Close** and no **Write**. It changes no draft.
14. The core gives the lines through one route for each record, and the UI calculates no difference (ADR 0278 item 70). This is a choice of the main session.

## Invariants

- The records of the changes from outside write nothing to a file host and change no draft.
- The UI calculates no difference between two files.

## Mechanical Guards

- A Rust test: a read and a write replace the copy of item 6. A take records the earlier copy, the new file, the writer and the count. A feed with no earlier copy gets a record with no lines.
- A Rust test: the next start step deletes the records of the earlier start.
- A Rust test of the route of item 14: the lines of a record with a changed title and a changed duration.
- A Node test of the texts of items 2 to 5, with the count words.
- A Node test of the row text of item 11, with and without a writer, and of item 10.

## Visual Checks

- The notice with **What Changed**, the sheet "What changed outside Studio" and the read-only sheet of one feed, in Light and in Dark, at 1280 px and at 390 px.

## Alternatives Considered

- The rows open the page of the feed, and the page shows the changes in a notice. Not chosen by the operator: the changes are then not in one place.
- A copy of each file in the snapshots of ADR 0014. Not chosen by the main session: a snapshot row does not change, and a copy for each read makes a new row at each start.
- The difference in the UI from two files. Rejected: ADR 0278 item 70 and ADR 0065.

## Consequences

- The collection keeps one more copy of each feed file. A release feed is small, so the size of the collection increases a little.
- The first start after the update cannot show the changes of a feed with no draft, because no earlier copy exists yet (item 10).
