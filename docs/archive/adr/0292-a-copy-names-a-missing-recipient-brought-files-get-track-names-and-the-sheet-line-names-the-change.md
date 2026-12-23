> Archived: superseded by [ADR 0297](../../adr/0297-find-on-music-index-in-an-add-form.md) and [ADR 0345](../../adr/0345-catalog-and-overview.md) on 2026-12-22. ADR 0297 items 9 and 11 restate items 1 to 7. ADR 0345 items 87 and 97 restate items 8 to 10.

# ADR 0292: A Copy Names A Missing Recipient, Brought Files Get Track Names, And The Sheet Line Names The Change

- Status: Superseded by ADR 0297 and ADR 0345
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, in the conversation. The operator selected the recommended drawing of finding 61, of the names of brought files and of the line "After:" of a Catalog sheet.
- Technical choices: items 2, 5 and 9 are choices of the main session.
- Changes: [ADR 0291](../../adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 2 and 15, and its open question. Brought files get names from their tracks (items 4 to 7). The line "After:" of a Catalog sheet names only the parts that change (items 8 to 10).
- Uses: [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md), [ADR 0287](../../adr/0287-library-and-file-operations.md) items 6 to 9 and 32.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), finding 61, and the walk of task 276 on 2026-12-03.
- Bar: opposite choice by mistake. Without this record, an agent keeps the file name of the source host or the place sentence of ADR 0254 item 25 in the sheet.
- Changed by: [ADR 0342](../../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 8, on 2026-12-15. Items 4 to 7 also apply to a file that the person imports.

## Context

The walk of task 276 copied "Sink or Swim (EP)" from Wavlake:

- Finding 61: the Wavlake node is the only recipient of each track and of the channel. With the selected checkbox of ADR 0291 item 9, the copy has no payment recipient, and the form does not say so.
- The brought files keep the names of the source host, for example `02-b9471140-0674-4884-bbb5-39ce9c4a000f.mp3`.
- Review names only the parts of a place that change (ADR 0291 items 12 to 14). The sheets of the Catalog still give the full sentence, for example "After: The Doerfels is independent, published by Doerfel-Verse."

## Decision

### A Copy With No Recipient Left (Finding 61)

1. When the selection of the copy form leaves no payment recipient in the channel and in each track, the form shows one hint line below the group of ADR 0291 item 9: "The release then has no payment recipient. Add your address on Value Routes after the make."
2. The copy preview gives the number of recipients that are not in the group of ADR 0291 item 7. The UI shows the line when that number is 0 and each recipient of the group is selected.
3. The line does not stop the make. The release checklist asks for a recipient after the make, as before.

### The Names Of Brought Files

4. An audio file that a copy brings (ADR 0291 items 1 to 3) gets the name `{nn}-{title}.{ext}`. `{nn}` is the position of its track with two digits. `{title}` is the title of the track in lower case, with each run of other characters than letters and digits replaced by one `-`.
5. The image of the channel gets the name `cover.{ext}`. Each other image gets `image-{n}.{ext}`, in the sequence of the feed.
6. `{ext}` is the extension of the source address. With no extension, the media type gives it.
7. When two names are the same, the second name gets `-2`, the third `-3`, and so on.

### The Line "After:" Of A Catalog Sheet

8. The result of a sheet of the Catalog shows the parts of the place that change, in the words of ADR 0291 items 12 and 13. Each part has one line, for example "After: Publisher: self-published → Doerfel-Verse".
9. The core gives the parts in the preview of the sheet, as it gives them in `catalog_changes`. The UI makes the words only.
10. The lines "Changes {n} releases." and the line of the releases that keep their place do not change.

## Alternatives Considered

- Finding 61: an address field in the copy form, or no change. Not selected by the operator.
- The names: keep the name of the source host. Not selected by the operator.
- The sheet line: keep the place sentence. Not selected by the operator.

## Consequences

- A copy of "Sink or Swim (EP)" with the Wavlake node left out shows the hint line.
- The brought files of "Sink or Swim (EP)" are `01-all-apology.mp3` to `05-hell-of-a-season-acoustic-rendition.mp3` and `cover.jpg`.
- The sheet of **＋ Publish an artist** says "After: Publisher: self-published → Doerfel-Verse".
- ADR 0291 has a "Changed by" line that names this ADR, and its open question is closed.

## How This Decision Is Checked

- Items 1 and 2: a Node test of the model of the hint line.
- Items 4 to 7: a test of the name function with two tracks of the same title and a cover.
- Items 8 and 9: an API test of the parts in the preview of a sheet, and a Node test of the lines.
- Visual check (main session): screenshots of the copy form and of a Catalog sheet at 1280 px and 390 px, and the sheet check at 390 px and 761 px.
