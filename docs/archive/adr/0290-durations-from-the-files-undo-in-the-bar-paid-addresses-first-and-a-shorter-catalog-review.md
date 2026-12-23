> Archived: superseded by [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) on 2026-12-23. ADR 0377 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0290: Durations From The Files, Undo In The Bar, Paid Addresses First, And A Shorter Catalog Review

- Status: Superseded by ADR 0377
- Date: 2026-12-02
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-02 by the operator, in the conversation. The operator selected the recommended drawing of each of findings 49, 54, 56 and 59.
- Technical choices: items 4, 5, 9, 14 and 20 are choices of the main session.
- Changes: [ADR 0273](0273-feed-check-and-issues.md), the row `no_duration` of its table of findings. The group of these findings gets **Read the Durations** (items 1 to 6).
- Changes: [ADR 0282](0282-catalog-and-overview.md) item 95. A change of the Catalog shows no notice (items 7 to 10). Item 97: the list "What changes" (items 15 to 20).
- Changes: [ADR 0207](0207-recipients-change-sets-and-wallets.md) item 40. The lines of a wallet start with the addresses that the feeds pay (items 11 to 14).
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 59, [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md), [ADR 0375](../../adr/0375-undo-and-changed-fields.md), musicindex ADR 0026 (no toast).
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 49, 54, 56 and 59.
- Bar: crosses modules (the feed check of the core, the editor, the Catalog shell and the People pages). An agent can also put back the notice of ADR 0282 item 95 or the line sequence of ADR 0207 item 40 by mistake.

- Changed by: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 22, on 2026-12-23. It restates the change of the archived [ADR 0320](0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md) item 4, on 2026-12-05. The bar shows no **Redo** for a Catalog step.
- Changed by: [ADR 0322](../../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) item 22, on 2026-12-06. It changes item 15: a change of the artist of a release is a change of its place.
## Context

The walks of the White Triangles and TJ tutorials of 2026-12-02 found four problems:

- Finding 59: a feed with no `itunes:duration` gives one row "no duration" for each track. The user opens each track and types each duration. The browser can read the duration of an audio file, as the editor does after a new audio file (ADR 0130).
- Finding 54: after a change of the Catalog, the notice of ADR 0282 item 95 shows above the top bar and moves the page down. With three artists, it has three sentences. [ADR 0228](0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) moved the Undo of the other actions into the bar. On Overview, the Undo of a Catalog step has only the keys, and the bar shows no button for it.
- Finding 56: a wallet row shows "LNURL address {address}" first, because ADR 0207 item 40 puts the Lightning addresses first. When no feed pays that address, the row names an address that the feeds do not pay.
- Finding 49: "Changes in the Catalog" showed 38 rows after one change. A row of a feed that the change set writes shows also when its place does not change, with the same "Now" and "After" lines.

## Decision

### Read The Durations (Finding 59)

1. The feed check of a release or a playlist can have one or more findings `no_duration`. Then its sheet shows one row above them, with the button **Read the Durations**. The row says "{n} tracks have no duration", or "1 track has no duration". Each finding keeps its own row and its button **Open the Track**.
2. **Read the Durations** reads the duration of each of these tracks from its audio file in the browser. The browser loads only the metadata of the file. It uses the plain address of the enclosure, with no OP3 prefix ([ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 59).
3. Studio puts each duration that it read into the draft, in one edit. One **Undo** removes them all ([ADR 0375](../../adr/0375-undo-and-changed-fields.md)). Review shows them before the write.
4. A track whose file does not load, or that gives no finite duration, keeps its finding. After the read, the row says "Studio read {n} durations." and, when a file failed, "{m} files did not load."
5. A read file gives the duration in whole seconds, as the editor does after a new audio file. The core writes the value of `itunes:duration` (ADR 0065). The UI gives only the number of seconds.
6. Studio reads only after the button. It reads no file when the sheet opens.

### No Notice After A Catalog Change (Finding 54)

7. A change of the Catalog shows no notice. This replaces ADR 0282 item 95. The sheet closes, and the page does not move.
8. The Catalog can have a step to undo. Then the bar shows the buttons **Undo** and **Redo** of ADR 0228 on Overview, on each list page of the Catalog and on "Review the changes". **Undo** puts back the last Catalog step, as ADR 0345 item 99 says. The keys of ADR 0227 item 3 do the same.
9. On the page of a feed, the **Undo** of the draft already holds the Catalog step (ADR 0254 item 37 in ADR 0345 item 99). It does not change.
10. The bar keeps "{N} changes not written" and **Review** (ADR 0345 item 96).

### The Address That The Feeds Pay Comes First (Finding 56)

11. A wallet row has one line for each address that one or more feeds pay, first. The Lightning addresses come first in this group, as before.
12. Then the row has one line for each address that no feed pays. When the wallet also has an address that the feeds pay, a Lightning address that no feed pays reads "Can use {address}". A node that no feed pays keeps the words of ADR 0207 item 40. An address outside a wallet row keeps its words.
13. When a wallet has an address that no feed pays, each line of an address that the feeds pay ends with "· {n} feeds pay this", or "· 1 feed pays this".
14. The count of each address comes from the field `feeds` of each address of `GET /recipients`. The page of a wallet uses the same sequence in its head. The button **Use the LNURL Address** does not change.

### A Shorter "What Changes" (Finding 49)

15. The group "What changes" of the Review of the Catalog shows a page or a release only when its place changes. A page that is only a publisher has no place. It shows when the change set writes it, with only its name, as ADR 0345 item 97 says.
16. Each feed that the change set writes stays in the group "Feeds that Studio writes".
17. A release row goes below the row of its artist page when that page is also in "What changes". The release rows of one artist page go into one closed fold with the title "{n} releases of {artist}", or "1 release of {artist}".
18. A release with no artist page in "What changes" stays a row of its own.
19. Each row of a page names its type after the title, for example "The Doerfels · Artist". The type words are the screen words of the role ([ADR 0345](../../adr/0345-catalog-and-overview.md) items 5 to 26). The row of a release names its type label from `kind_shown`, for example "Neon Diner · Single" (musicindex ADR 0080 R-WORD-1). A release with no `kind_shown` shows only its title.
20. The core gives each row of `catalog_changes` its type and the ID of its artist page. The UI makes the groups from these fields and adds no feed rule.

## Alternatives Considered

- Finding 59: **Read the Duration** on each track page, or no change. Not selected by the operator. Five tracks need five clicks.
- Finding 54: the notice on top of the page, below the bar, or a shorter notice in the same place. Not selected by the operator. The first covers the page, and the second still moves it.
- Finding 56: keep the sequence and mark the Lightning line "found, not in the feeds", or no change. Not selected by the operator.
- Finding 49: the fold with each row, or a flat list with no rows that do not change. Not selected by the operator.

## Consequences

- The feed check of the White Triangles feed shows one button for five tracks.
- After **Publish** with three artists, the page does not move, and the bar has **Undo**.
- The row of "Middle Season" names the node that the 7 feeds pay first.
- After **Publish** with three artists, "What changes" shows the three artist rows with their folds.
- ADR 0273, ADR 0282 and ADR 0207 have a "Changed by" line that names this ADR.

## How This Decision Is Checked

- Items 1, 4 and 6: a Node test of the model of the duration row: the text for 1 and for 5 tracks, and the text after a read with a failed file.
- Item 3: a Node test that the model puts each read duration in one edit of the draft.
- Items 8 and 9: a Node test of the model that gives the buttons of the bar on Overview with and without a Catalog step.
- Items 11 to 13: a Node test of the lines of two wallets. One wallet has a paid node and a Lightning address that no feed pays. In the other wallet, the feeds pay each address.
- Items 15 and 20: an API test. A release whose place does not change has no row in `catalog_changes` and stays in `feeds`. Each row has its type and its artist page.
- Items 17 to 19: a Node test of the groups and the fold titles.
- Visual check (main session): screenshots of the four screens at 1280 px and 390 px, and the fit check at 390 px and 761 px.
