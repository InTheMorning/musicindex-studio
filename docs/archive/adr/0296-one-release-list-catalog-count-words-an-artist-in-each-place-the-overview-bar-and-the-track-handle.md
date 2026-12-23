> Archived: superseded by [ADR 0383](../../adr/0383-catalog-and-overview.md) on 2026-12-23. ADR 0383 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0296: One Release List, Catalog Count Words, An Artist In Each Place, The Overview Bar And The Track Handle

- Status: Superseded by ADR 0383
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, through two questionnaires. The operator selected the recommended drawing of five questions. They are one release list on a page (finding 65) and the words of a Catalog count (finding 75). They are also the track rows (finding 76), an artist below a label and below "Artists" (finding 91), and the bar of Overview (finding 97).
- Source: findings 65, 75, 76, 91 and 97 of the [UI findings](../../reviews/2026-11-23-ui-findings.md), with their operator choices.
- Technical choices: each item that the drawings do not give is a choice of the main session. Items 6, 9, 16, 22 and 30 are such choices.
- Bar: crosses modules. They are the core feed list, the Catalog tree, the page of a publisher feed, the bar of Overview and the album page. It also prevents an opposite choice by mistake. Without this record, an agent keeps the section "Linked releases" by ADR 0295 item 118. An agent also keeps the position menu of the tracks by ADR 0081 item 3.
- Changes: [ADR 0295](0295-catalog-and-overview.md) items 72 to 76 and 118. A page has one release list, the group **Releases** (items 1 to 9).
- Changes: [ADR 0295](0295-catalog-and-overview.md) items 44 and 48. A Catalog row gives its count in words, and an artist page is a row in each place of its releases (items 10 to 21).
- Changes: [ADR 0295](0295-catalog-and-overview.md) items 29 and 96. The bar of Overview counts each draft that is not written, and the notice opens a list (items 22 to 26).
- Changes: [ADR 0081](0081-a-position-menu-sets-the-sequence-of-a-list.md) items 1 and 3. A track row has a drag handle and a menu of moves, not a position menu (items 27 to 31).
- Uses: [ADR 0373](../../adr/0373-editor-pages-and-fields.md), [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0369](../../adr/0369-review-and-write.md) for the write of the two sides of a link, [ADR 0375](../../adr/0375-undo-and-changed-fields.md) for Undo, and [ADR 0374](../../adr/0374-interface-components.md) for the keyboard.
- Uses: musicindex ADR 0085 R-WORD-9 and R-CASE-1, musicindex ADR 0064 (the destructive value of a menu), and musicindex ADR 0080 R-LIST-2 and R-LIST-3 (the drag handle and the insertion line).

## Context

The operator check of rc.35 and of rc.33 on 2026-12-03 found five problems in the Catalog area:

- A publisher page shows its release links two times: in the group **Releases** and in the section "Linked releases". Two controls change one sequence (finding 65, ADR 0295 open point 118).
- A Catalog row shows numbers with no words, for example "3 · 0" (finding 75).
- A track row has a position menu and no art (finding 76).
- An artist with one release on a label and two independent releases shows only below the label in the Catalog. Overview shows it below the label and below "Independent" (finding 91).
- After a Catalog **Undo**, Overview says "1 page or release is not written.", but the bar has no count and no **Review** (finding 97).

## Decision

### One Release List On A Page (Finding 65)

1. A publisher page has no section "Linked releases". The group **Releases** of ADR 0345 item 69 is the only list of the releases of the page. `pages.js` has no section `releases`.
2. A release row of the channel keeps the drag handle of ADR 0345 item 72. Its menu **⋯** has, in this sequence: **Move to the Top**, **Move Up**, **Move Down**, **Move to the Bottom**, a divider, **Change Roles…** and **Remove from This Page**. A move that does not move the row is not available, as ADR 0345 item 73 says. This changes ADR 0295 item 73.
3. **Change Roles…** opens the sheet of the roles of the link (ADR 0345 items 22 to 26). **Change…** of "Linked releases" opened the same sheet. It shows only when the release is in the collection and Studio can write the page feed.
4. **Remove from This Page** removes the link from the draft of the page, as **Remove** of "Linked releases" did. Review writes the two sides (ADR 0251). It is the last value of the menu, after a divider (musicindex ADR 0064).
5. A release that names the page but is not in the channel of the page keeps its line "⚠ {page} does not list it yet" (ADR 0345 item 73). Its menu **⋯** has one value: **Add to the List**. It puts the release first in the channel of the page (ADR 0345 item 75).
6. A release entry of the channel that is not in the collection is a row of the group, in its place in the sequence. The row shows a blank cover, the title of the entry or its address, and the line "Not in your collection". It has the drag handle, the moves of item 2 and **Remove from This Page**. It has no **Change Roles…** and does not open a page.
6a. A move changes the sequence of each release entry of the channel, also an entry that is not in the collection. Each entry that is not a release entry keeps its position. This changes ADR 0295 item 74.
7. The last rows of the group are the add rows. **＋ Add a Release** of ADR 0345 item 71 stays on an artist page. **＋ Link a Release** opens, in place, the menu "Release" and the button **Add the Release**. They are the controls of "Linked releases", with the same releases. With no such release, the row does not show.
8. The notice of the addresses with a space, and its button, go to the top of the group. The error of a link action shows below the group.
9. With no release, the group shows its empty text of ADR 0345 item 70. This closes ADR 0295 item 118.

### The Count Of A Catalog Row (Finding 75)

10. The count of a Catalog row is a second line below the title, in the size and color of a summary line. It has words. The row has no number with no words. This changes ADR 0295 item 48.
11. A count of releases follows musicindex ADR 0085 R-WORD-9: the kinds in the sequence albums, EPs, singles, playlists, two kinds at most, then "· {n} more". Examples are "1 album · 5 singles" and "21 singles". When one release has no known kind, the text gives the total, for example "2 releases" (R-WORD-9 item 5).
12. A count of pages names each type with the screen word of its role (ADR 0345 items 5 to 26), in the rank of ADR 0345 item 17. Examples are "2 artists" and "1 label · 2 artists".
13. A row with the two counts gives the pages first, then the releases: "1 artist · 1 album".
14. A count of zero does not show. A row with no page and no release below it says "no pages" for the role `hosting`, "no playlists" for a curator, and "no releases" for each other role.
15. The rows "No artist yet", "No curator yet" and "Other feeds" also give their count in words: "9 releases", "2 playlists" and "1 feed". These rows keep the count on the line of the title.
16. The text for a screen reader of a row is the title, then the count line. The hover text of the count is the same as the count line. The words are a display aid: the core gives the kind and the track count of each release in the feed list (ADR 0065).

### An Artist In Each Place (Finding 91)

17. An artist page can have a feed above it in the Catalog. It is also a top row in the heading "Artists" when one or more of its releases link to no feed directly above the artist page. When only label pages are above the artist page, these are the releases that Overview shows below "Independent" (ADR 0345 item 32). This changes ADR 0295 item 44.
18. The count of an artist row below a feed counts only the releases that link to the artist page and to that feed. The count of the top row counts only the releases of item 17.
19. The two rows open the same page. When the page is open, the two rows show the selection.
20. The core gives the IDs of the releases of item 17 for each artist page. It also gives, for each feed directly above the artist page, the IDs of the releases that the two feeds share. The UI shows these lists and has no copy of the rule (ADR 0345 item 45, ADR 0065).
21. Items 17 to 20 apply to an artist page only. A label or a curator below a publisher keeps the rule of ADR 0345 item 44. See open point 1.

### The Bar Of Overview (Finding 97)

22. The bar of Overview can show "{N} not written" and the button **Review**. It shows them when no change set is open and one or more pages and releases are not written. N is the count of the notice of Overview "{N} pages and releases are not written." The two counts come from one model, so they always agree. This changes ADR 0295 item 96.
23. **Review** of the bar and the notice open the list page "Not written ({N})". This changes the notice of ADR 0295 item 29, which opened the first draft.
24. The list page shows each page and each release that is not written. A page row is the page row of ADR 0345 item 76, with its type: "Elijah Lied · Artist". A release row is the release row of ADR 0345 item 76. The pages come first, in the sequence of the Catalog tree, then the releases, in the sequence of ADR 0345 item 35. Each row opens its page, where **Review** writes it.
25. While a change set is open, ADR 0345 item 96 applies, and items 22 and 23 do not.
26. The list page "Not written" is a list page of ADR 0345 item 43, and the bar of ADR 0290 item 8 applies to it.

### The Track Rows Of An Album (Finding 76)

27. A track row of the section "Tracks" of an album has these parts, in this sequence: a drag handle, the track number as text, a small art, the title and the duration. Then it has the button that opens the track and the menu **⋯**. It has no position menu. This changes ADR 0081 item 3.
28. The drag follows musicindex ADR 0080 R-LIST-2 and R-LIST-3, as the group **Releases** does (ADR 0345 item 72): the drag starts only from the handle, and an insertion line shows the place of the drop. Wider than 760 px, the row has the handle.
29. The menu **⋯** has **Move to the Top**, **Move Up**, **Move Down** and **Move to the Bottom**. A move that does not move the row is not available. The phone and the keyboard use this menu (ADR 0010).
30. The small art is the art of the track. A track with no art of its own shows the release cover with the opacity of a disabled control.
31. A move is one edit of the draft, through the draft save. The core sets the track numbers after the move (ADR 0081 item 7). Undo removes the move (ADR 0227). The field "Position" of a track page does not change (ADR 0081 item 4).

## Invariants

- No feed rule in the UI (ADR 0065). The core gives the kinds and the track counts of item 11 and the releases of items 17 to 20. It also gives the draft condition of item 22 and the track numbers of item 31.
- Each function works from the keyboard. Each drag has the same moves in a menu.
- The bar of Overview and its notice give the same count.

## Mechanical Guards

- A Node test of the model of the group **Releases**. It examines the menu values of item 2 and the menu of item 5. It also examines the row of item 6, with its moves and with no **Change Roles…**, and the add rows of item 7.
- A Node test that `pages.js` gives no section `releases` for a publisher page (item 1).
- A Node test of the count line of items 10 to 15: the kinds of R-WORD-9 with "· n more", the page words, the two counts, "no pages", "no playlists" and "no releases", and no zero.
- A Rust test of the feed list: an artist with one release on a label and two releases with no feed above gives the two lists of item 20.
- A Node test of the Catalog tree: the artist of item 17 is a top row and a row below the label, with the counts of item 18. An artist with each release on the label is only below the label.
- A Node test of the bar model of Overview: "{N} not written" and **Review** with no change set, the count of the notice, and item 25.
- A Node test of the list page "Not written": the pages first, then the releases, and the destination of **Review** and of the notice.
- A Node test of the track row model: the moves of item 29 and the art of item 30.

## Visual Checks

- The page of an artist with the group **Releases** and the menu **⋯** open. The group has a release that does not list the page and a release that is not in the collection. In Light and in Dark, at 1280 px and at 390 px.
- The Catalog with the count lines, an artist below a label and below "Artists", and "No artist yet". In Light and in Dark, at 1280 px and at 390 px.
- Overview with the bar "{N} not written", and the list page "Not written". In Light and in Dark, at 1280 px and at 390 px.
- The tracks of an album with the handles, the art, a track with no art, and a drag with the insertion line at 1280 px. The menu **⋯** at 390 px.

## Alternatives Considered

- A closed fold "Link details" below the group (finding 65). Not chosen: two places stay.
- The count on the line of the title (finding 75). Not chosen: a long title is cut sooner.
- One artist row with the note "Also on {label}" (finding 91). Not chosen: Overview shows two places, and the Catalog must agree.
- **Review** of the bar opens the first draft (finding 97). Not chosen: the operator wants the list of the drafts.
- A track row with no number (finding 76). Not chosen: the number gives the place in the album.

## Consequences

- The page of a publisher feed is shorter, and the sequence of its releases has one control.
- A Catalog row is one line taller. The panel shows fewer rows in a small window.
- The core feed list gives more fields for an artist page. The UI keeps no rule for them.
- The album page uses the drag code of the group **Releases**.

## Open Points

1. A label below a publisher, with releases that do not link to the publisher, shows only below the publisher. A subsequent decision can apply items 17 to 20 to a label and to a curator.

## Non-Goals

- No change of the release form, of the fields of a release (ADR 0257) or of the role sheet of a link.
- No change of the field "Position" of a track page.
- No change of the tiles of Overview.
