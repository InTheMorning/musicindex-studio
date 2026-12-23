> Archived: superseded by [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) on 2026-12-23. ADR 0382 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0299: Feed Moves And Retirement

- Status: Superseded by ADR 0382
- Date: 2026-12-03
- Owner: operator
- Accepted: 2026-12-03. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0283 had three "Changed by" lines, and the next change of the Retire block changes ADR 0283 and ADR 0284 again. Thus the rule applies to area 4, "Feed moves and retirement", of the [ADR consolidation plan](../../plans/adr-consolidation-plan.md). This ADR makes no new decision, and it restates each live rule of the ADRs that it supersedes, with their changes.
- Supersedes: [ADR 0283](0283-feed-moves-and-retirement.md), Feed Moves And Retirement.
- Supersedes: [ADR 0284](0284-the-buttons-of-the-retire-block-are-on-their-steps.md), The Buttons Of The Retire Block Are On Their Steps.
- Changed by: [ADR 0300](0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md) items 1 to 22, on 2026-12-03. Items 96 to 98: the rows of the first sheet. Items 109, 110 and 112: the steps and the head line before and after the write, and the check for 10 minutes. Items 113 and 114: the final sheet "Delete the Feed" and its file list. Item 140: the domain line is in the section "Retire and remove".
- Changed by: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 135 and 136, on 2026-12-23. It restates the change of the archived [ADR 0319](0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 1 to 3, on 2026-12-05. Items 145 and 147, for the notice after a write: **Send the Podping Again** is an item of the menu **⋯** of the actions row, not a button in the podping line. The notice after a move does not change.
- Changes: [ADR 0043](0043-phase-9-connectors-and-the-interface-change.md) item 9, for a move that stage 2 refuses (item 45).
- Changes: [ADR 0057](0057-the-private-network-guard-of-the-server.md) item 1. The read of a followed URL uses `Public` on the desktop too (item 34).
- Changes: [ADR 0211](0211-studio-follows-a-move-that-a-different-studio-made.md) items 11 and 16, the host of the media files after a follow (items 141 to 143).
- Changes: [ADR 0191](0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md) item 4, the button of a sent podping line (items 144 to 147).
- Changes: [ADR 0228](0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) item 9, the button of a sent podping line (items 144 to 147).
- Changes: [ADR 0184](0184-after-a-move-studio-shows-the-podping-of-the-move.md) item 7, the button of a sent line of the move notice (item 146).
- Changes: [ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 27. A feed with a done delete does not show the Retire block, and its notice has only **Put the File Back** (items 123, 124 and 127).
- Uses: [ADR 0369](../../adr/0369-review-and-write.md) for the draft, the diff and the write. [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) for the feed identity. [ADR 0365](../../adr/0365-file-host-connectors.md) for the write pipeline. [ADR 0384](../../adr/0384-library-and-file-operations.md) items 1 to 3 for the library.
- Uses: [ADR 0384](../../adr/0384-library-and-file-operations.md) items 30 to 38, 120, 121 and 123 for the host operations. [ADR 0373](../../adr/0373-editor-pages-and-fields.md) for "Hide from apps". [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the rules in the core.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the time request. [ADR 0384](../../adr/0384-library-and-file-operations.md) items 43 to 58 for the Files page. [ADR 0184](0184-after-a-move-studio-shows-the-podping-of-the-move.md), [ADR 0189](0189-a-move-sends-one-podping-of-the-old-address.md), [ADR 0190](0190-review-gives-the-return-wait-of-music-index.md) and [ADR 0191](0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md) for the podping of a move and the return warning. [ADR 0374](../../adr/0374-interface-components.md) for a destructive button.
- Uses: [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) items 85 to 89 for a feed move and its pointer file. [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) items 67 to 77 for a change set. [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) for a follow. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 45 for the height of the notice. [ADR 0384](../../adr/0384-library-and-file-operations.md) items 97 and 98 for the notice of a deleted feed.
- Uses: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) for links, announcements and grants. [ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) items 23, 24 and 28 to 30. They give the hold of a move plan, the first delete sheet and the remote records of a deleted feed. [ADR 0277](0277-shell-and-navigation.md) items 22 to 25 for the words "file host".
- Uses: [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 19 to 22 and [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) items 10, 27, 29 and 30. Items 12, 22, 24, 64, 68, 76, 80, 108, 112 and 162 restate their changes of this area. These two ADRs stay current for their other areas.
- Uses: [ADR 0369](../../adr/0369-review-and-write.md) item 50 for a feed that was never written (item 95). [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) for the outside check (item 12).
- Uses: Stophammer ADR 0052, ADR 0056, ADR 0057, ADR 0067, ADR 0079, ADR 0083 and ADR 0097 own the rules of the index. This ADR cites them and does not restate them as rules of Studio. musicindex ADR 0068 R-STATUS-1 for the warning style.
- Source: the archived ADRs keep their context, their sources, their alternatives and the operator selection of each rule. ADR 0284 keeps the source of its changes: finding 41 of the [UI findings](../../reviews/2026-11-23-ui-findings.md).

## Context

ADR 0283 restated eleven ADRs of the feed moves and the retirement on 2026-12-01. Then three subsequent ADRs changed it:

- ADR 0284 changed items 95, 98, 109 to 111, 123, 124, 127 and 140. Each button of the Retire block is on the row of its step, and the head line gives the state. During a retire, **Delete from File Host…** does not show. After the delete, only the notice below the page head shows.
- ADR 0291 items 19 to 22 changed item 12. Studio reads a feed at the two addresses when only `www.` is different.
- ADR 0293 items 9 to 11, 29 and 33 to 35 changed items 64 and 162, and the moves, the retire and the delete of a feed on a `manual` file host.

ADR 0283 then had three "Changed by" lines, the limit of the global decision of 2026-11-14. The next change of the Retire block changes ADR 0283 and ADR 0284 again. Thus this ADR restates ADR 0283 and ADR 0284 in one document.

Item N of this ADR is item N of ADR 0283, with each change in it. A citation "ADR 0283 item N" in an earlier record thus finds its rule at item N of this ADR. Each rule of ADR 0284 is in the item that it changed, and the item map gives that item. Item 170 is a point that this consolidation found open.

ADR 0291 and ADR 0293 stay current, because they have items in other areas. Item 12 restates ADR 0291 items 19 to 22. Items 22, 24, 64, 68, 76, 80, 108, 112 and 162 restate ADR 0293 items 9 to 11, 29 and 33 to 35.

ADR 0285 item 2 changed item 95 with no "Changed by" line. A feed that was never written does not show **Delete from File Host…**. Item 95 restates this change, and ADR 0285 stays current. ADR 0284 item 8 moved **Put the File Back** into the notice of item 124. Thus item 129 names that notice as the place of an error of the route.

ADR 0283 superseded eleven ADRs, from ADR 0009 to ADR 0229. The second table of the item map names them, and it keeps the map of ADR 0283 for them. Each of their items maps to the item of this ADR with the same number as in ADR 0283.

ADR 0229 has its second area in "Review, write and announcements". This ADR restates each rule of ADR 0229 (items 141 to 151). The ADR of area 13 cites this ADR for these rules.

This ADR keeps each "Changes" line of ADR 0283 and ADR 0284 that names a current ADR. ADR 0283 also changed ADR 0035 items 19 and 20 and ADR 0036 item 12. ADR 0287 superseded these two ADRs, and its items 38, 42, 60 and 61 restate their changes. Thus this ADR has no "Changes" line for them. The "Changes" line of ADR 0284 that named ADR 0283 is now in the items that it changed.

## Decision

### Studio Connects To File Hosts

1. Studio does not host files, and it does not give files to the public. It keeps a library on the computer of the user ([ADR 0384](../../adr/0384-library-and-file-operations.md) item 1), and it connects to file hosts through connectors. A server with `--hold-assets off` keeps an asset only until its write ([ADR 0384](../../adr/0384-library-and-file-operations.md) items 66 to 83).
2. One optional connector is a basic self-hosted file host. Studio sets it up and configures it for the user. It is a convenience. The user can select a different file host.
3. Each file host is a module. No part of Studio depends on one file host.
4. The user can move some or all files from one file host to a different file host. This includes feed files, audio and art. A move of a file is a change of its placement in the library (ADR 0287 items 18 to 23).

### The Sources Of The Public Address

5. A feed has one public address in the collection. Studio takes it from the first source in this list that gives one:
   1. The address where Studio read the feed, after each redirect: a pasted address, a search result, a publisher link or an MSP 2.0 backup.
   2. The `href` of the first `atom:link` with `rel="self"` in the feed.
   3. The public address of the folder connector, with the file path added.
6. The collection records which source gave the address.
7. When two sources give different addresses, Studio keeps the address of the first source. The collection records the difference. The UI shows it on the feed and on the file host card. Item 12 gives the case of a difference of only `www.`.
8. When a feed has `itunes:new-feed-url`, Studio records it as a difference. Studio does not use it as the address without a user action. The collection gives the value of the tag, and the core compares it with the public address. The Feed facts show the tag when the feed has it. The Files page shows a line for the tag only when the tag of the draft differs from the tag of the hosted file (ADR 0184 items 1 and 2).
9. Studio does not change a feed file because of a difference. The user decides.

### The Public Address Of A Folder

10. After a folder match, Studio examines each linked feed with a public address. When the address ends with the file path of the feed, the start of the address is a candidate. The candidate is a possible folder address.
11. When all candidates are the same, and the folder has no public address, Studio sets the folder address to that candidate. The UI tells the user that Studio found the address from the feeds.
12. When the candidates are different, Studio sets no folder address. The file host card lists each feed with an address that does not agree with the folder. These rules apply to that list ([ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 19 to 22):
    - A feed address and the folder address can be different only in the start `www.` of the host name. Then the outside check reads the feed at the two addresses ([ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md)).
    - When the two reads give the same bytes, the core records that the addresses agree. The file host card shows no row for that feed, and the feed has no mark of a difference.
    - When the bytes are different, or a read fails, the row stays. Each feed of the row gives the lines "Feed: {address}" and "Folder: {address}", and the text "The two addresses give different files. Open the release and examine its address." A failed read gives "Studio could not read {address}." in place of the first sentence.
    - A difference of more than `www.` gives the same two lines and the text "Open the release and examine its address."
    - The check writes nothing and needs no vault (ADR 0259). The core makes the comparison.
13. Studio does not replace a folder address that the user typed.
14. A feed with no address from source 1 or 2 then gets its address from source 3.

### A Read-Only Feed Opens In The Editor

15. A read-only feed of a type that the editor opens, an album, a publisher feed or a playlist, opens in the editor. A feed of a different type keeps the read-only view, with the large hero.
16. The editor of a read-only feed has the same pages, fields and outline as for a feed with a connector. The eyebrow of the compact header shows "read-only".
17. The core keeps a draft for a read-only feed. The base of the draft is the XML of the last public read, and its version is the SHA-256 of those bytes.
18. "Read again" reads the public address. When the public file changed after the start of the draft, the draft keeps its base. The write then shows a conflict (ADR 0007 item 3).

### The Write Of A Read-Only Feed

19. The draft of a read-only feed has no file host. Review shows the diff, and the write needs a file host first. Review gives two choices: **Connect the File Host of This File** and "Move to a file host" ([ADR 0277](0277-shell-and-navigation.md) item 23).
20. **Connect the File Host of This File** opens File hosts. When a connector links the feed by its `podcast:guid` ([ADR 0020](../../adr/0020-first-run-asks-one-question.md)), the feed gets that connector and keeps its address. The draft stays. When the SHA-256 of the file on the file host is not the base of the draft, the write shows a conflict.
21. "Move to a file host" selects a connected file host. That file host becomes the host of the feed XML and the default host of new files (ADR 0287 item 19). A read-only feed has no path. On the new file host, the path of the feed XML is the release folder, then the file name of the public address (ADR 0287 item 20). The feed keeps its `podcast:guid` and each item GUID (ADR 0325).
22. A move from a read-only feed sets no redirect and writes no pointer file, because Studio cannot write the first file host. This changes the archived ADR 0035 items 19 and 20 only for a move from a read-only feed. ADR 0287 items 60 and 61 restate them with this change. **Use the New Address** on a `manual` file host records a move to the new address in the same way. Studio cannot change the file at the address before that move, so that file gets no `itunes:new-feed-url` ([ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) item 27).
23. Before the write of such a move, Review tells the user that the file at the address before the move stays and does not change. An app that reads that address continues to receive the feed from before the move.
24. The write announces the address before the move. A move with no address before the move announces the new address ([ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) item 22, from [ADR 0189](0189-a-move-sends-one-podping-of-the-old-address.md) items 1 and 2). After **Use the New Address** on a `manual` file host, the write announces the new address (ADR 0293 item 29).
25. Each file of the feed keeps its address after the move. The user can move the files on the Files page (items 76 to 90, ADR 0287 items 38 to 42).

### What Does Not Change For A Read-Only Feed

26. A link between a publisher feed and a release needs a connector for each feed (ADR 0327 item 5). A read-only feed has no link until it has a file host.
27. No write occurs without a diff that the user saw. The write occurs only through `pipeline::write_draft` (ADR 0015).

### The Names Of A Body

28. A body names the URL in `itunes:new-feed-url` and the URL in the `href` of the first `atom:link` with `rel="self"`.
29. The core compares two URLs as exact text, as Stophammer does today. A different spelling is a different URL.
30. The URL of a read body is the address after each redirect. A chain visits the requested address and that address.
31. The URL of a draft is the address that the write gives: the destination of the move, otherwise the public address. A draft on a file host with no public address has no URL. A body that names only its own URL, or names nothing, is the end of a chain.

### What The Core Follows

32. The core follows the tag of a draft when the tag names a different URL, also when the draft does not change the tag. The core follows the self link of a draft when it names a different URL and the draft changes it from the base. The operator accepted this narrower rule. A self link that the draft does not change gets item 33, and no refusal.
33. Review gives a notice for a self link that names a different URL and that the draft does not change. The core does not read that URL. Items 7 and 9 stay in force for that difference.
34. The core reads each URL with `NetPolicy::Public`, in both shells. A move to a private address thus fails on the desktop too. The test exception of ADR 0057 item 7 stays the only exception.
35. A write with no followed URL and no move reads no feed. Review and a granted write can send the time request of ADR 0127 items 7, 8, 13 and 21. That request reads no feed.

### The Refusal Of A Bad Move Link

36. The core refuses the write in each of these conditions:

| # | Condition | Stage |
|---|---|---|
| 1 | The chain comes back to a URL that it visited, or has more than 10 hops | 1 |
| 2 | A followed URL or the destination does not answer with an RSS feed, or the read fails | 1 and 2 |
| 3 | The body has a `podcast:guid` different from the draft, or has none when the draft has one | 1 and 2 |
| 4 | A body names two different URLs, other than its own URL | 1 |
| 5 | The index holds the destination or a followed URL as the source of a different GUID | 1 |
| 6 | The draft changes the self link, and the self link differs from the URL of the draft | 1 |
| 7 | A followed URL or the destination is not a global address (item 34) | 1 |

37. The refusal gives the condition and each hop with its URL and its result. Studio has no override.
38. A failed read of the index gives a notice and no refusal.
39. Condition 5 does not run until Stophammer has a lookup of a feed by URL. When that route exists, a stale row can stop a correct move until the index operator acts, because Studio has no override. The text of the refusal says this.

### The Two Stages

40. Stage 1 runs before any file changes on a file host. It runs when Review opens, and again at the start of the write, because a destination can change after Review. For a move, stage 1 reads the destination only for condition 7, because the destination has no feed yet.
41. Stage 2 runs for each move after the feed XML is on the new file host. It runs before the redirect, the pointer file, the snapshot and the new location of the feed. This also applies to a move from a read-only feed and from an expired temporary area, which write no pointer.
42. Stage 2 reads the destination. It passes when the body is an RSS feed, with the `podcast:guid` of the draft and the names of the draft. It makes a maximum of 3 reads, with 10 seconds between them, because a file host or a CDN can serve an earlier result.
43. A move writes in this sequence:
    1. The uploads and the copies.
    2. The feed XML on the new file host.
    3. Stage 2.
    4. The redirect or the pointer file.
    5. The new location of the feed.
    6. The check of ADR 0043 items 7 and 8.
    7. The deletions.

### After A Refusal

44. After a refusal in stage 1, no file changes. The draft does not change.
45. After a refusal in stage 2, the address before the move does not change. Studio writes no pointer and does no deletion, and the feed keeps its location. The draft keeps its move. The uploads and the copies get a confirmation, as in ADR 0043 item 9.
46. The collection records the feed XML that stage 2 refused as a placed file of the feed. The next write replaces a placed file when the file on the file host has the `podcast:guid` of the draft. Otherwise the write gives `FileExists`. `set_feed_host` accepts a placed file of the feed. A placed file is not a pointer file, so the user can delete it. Items 56 to 63 give a file at the feed path with no record.
47. The core gives two repairs for one user action, through the draft and the diff. "Use the Public Address" sets the self link to the URL of the draft. "Remove the Tag" removes `itunes:new-feed-url`.

### A Return To An Earlier File Host

48. `set_feed_host` accepts a file host with a pointer file of this feed at the path. The write replaces that file when it has the `podcast:guid` of the draft. Otherwise the write gives `FileExists`. The diff says that the pointer file becomes the feed. Items 56 to 63 give a file at the feed path with no record.
49. After that write, the path is no longer a pointer file in the collection. The file host from before gets its own pointer file (ADR 0204 item 20).
50. No v1 connector can set a redirect. A connector that adds it needs a record that gives the removal of a redirect.

### Other Writes

51. A published feed with a bad link stays readable. Studio refuses only a write, and an import or a read gives no refusal.
52. A change set applies items 28 to 50 to each feed. A refused feed keeps its draft, and the refusal does not stop the other feeds.
53. A granted write reads no feed and gets no refusal from items 28 to 50, because it changes no link (ADR 0364 items 34 and 47). The time request of ADR 0127 item 21 can go out, and it reads no feed. The write that records the grant is a normal write. This rule keeps a host failure or a stale link from a stop of a live show.
54. A feed with no connector gets the same check when it gets a write.
55. A refusal gives the source of its first address: the tag, the self link or the move. The box says where the address came from, what is wrong and what can occur. It also says what changed on a file host and what the user can do. The self link notice and the return warning also say why they show and what the user can do.

### A Copy Of The Same Feed At The Feed Path

56. The new file host can have a file at the feed path that the collection has no record of. Then `set_feed_host` reads that file from the new file host.
57. When the file is a feed with the `podcast:guid` of the draft, the move continues. The collection records the file as a placed file of the feed. The write then replaces it, as item 46 gives.
58. Review shows "Replaces an old copy of this feed" on the row of the feed file.

### A Different File At The Feed Path

59. When the file has a different `podcast:guid`, or it is not a feed, `set_feed_host` refuses with `FileExists`. The refusal gives the path, the file host, the title of the file when it is a feed, and its `podcast:guid` when it has one.
60. The move sheet shows this refusal with **Replace the File**. It does not show "Something went wrong."
61. **Replace the File** puts the move in the draft with a mark on that path. The core reads the file again at that time, and it stores the title, the GUID and the size of the file. Review shows the row with a warning that gives the title or the path. Nothing changes on a file host before the write.
62. The write replaces the file only when the file on the file host still has the GUID and the size that the core stored. Otherwise the write gives `FileExists`, and the sheet asks again.

### The Move Sheet With A Refusal

63. **Add to the Draft** is not available while the sheet shows a refusal.

### The Tag Of A Moved Feed

64. Each move gives the draft an `itunes:new-feed-url` with the URL of the destination, in the exact text of `FeedMove::url`. This also applies to a feed with no self link. It applies to a move from a read-only feed and from an expired temporary area. On a `manual` file host, this item applies only as ADR 0293 items 9 to 11 give:
    - When the check box "This site keeps the address when I replace a file" is off, the feed has no self link and no `itunes:new-feed-url` that names its own address. A new upload can get a different address, and a self link would then name the old address.
    - When the check box is on and Studio knows the address of the feed, the next upload has the self link with that address. The core sets it.
65. The diff shows the tag as each other change (ADR 0007).
66. A tag that the draft had before the move gets the new value. The diff shows that change, and stage 1 then has no URL to follow.
67. Undo of a move puts back the tag of the base, or removes the tag when the base has none.
68. The pointer file keeps its form. It names the destination with `itunes:new-feed-url` (ADR 0204 item 18). A move from a `manual` file host writes no pointer file. Review offers **Save the Pointer File**: the old feed with an `itunes:new-feed-url` that names the new address. The person uploads it in place of the old file when the site can replace it (ADR 0293 item 33).
69. A feed that never moved gets no tag from items 64 to 70. A later edit keeps a tag that names the address of the feed. A copy keeps no tag (`copy_feed`).

### The Position Of The Tag

70. When Studio adds the tag, the tag goes directly after `<channel>`. A tag that the feed already has stays in its position, and a tag of the hosted file gets its hosted position ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) items 28 and 29).

### The Return Warning

71. A return shows a warning at the top of the Review body, directly below the status line (ADR 0191 item 6). The text says that this is a return to an earlier address. ADR 0190 items 1 to 4 give the rest of the text from `return_wait_until` of Music Index. ADR 0191 items 1 to 3 give its style.
72. The warning does not stop the write, and it is not an error. It gives no table of waits, because Stophammer owns the values, and a server variable can change them (ADR 0190 item 5).
73. `FeedMove::replaces_pointer` from the core selects the warning. The UI calculates no condition (ADR 0065).

### The Index

74. Stophammer owns how the index reads a feed. Studio cites Stophammer ADR 0083 and ADR 0097, and does not restate their rules as rules of Studio. Studio reads only the field `return_wait_until` of the index for a return (ADR 0190 items 1, 6 and 8).
75. If the rule of Stophammer ADR 0083 changes, items 64 to 74 change in the same commit as the code.

### Move One Release

76. The section "File hosts" of the Files page has the button "Move This Release…". It is the only control on the page that moves the feed file or the media files (ADR 0287 item 44). It opens one sheet with the select menu "What moves", a select of the file host and the plan. The sheet also has the waiting time and the check box of the deletion. "What moves" has the values "Feed and media files", "Feed file only" and "Media files only". It starts at "Feed and media files", and the plan and the check box follow the value (ADR 0180 item 2, ADR 0177 item 3).

    A move of a release to a `manual` file host uses the upload sheet of ADR 0293 items 12 to 26 (ADR 0293 item 33).
77. The plan gives the feed file and the count and the size of the audio files and the images. It also gives the files that Studio must download first, and the files that do not move.
78. A file that is not in the library does not move, and the plan names it. A file that is already on the file host does not change. A Blossom host takes no feed file, so the feed file stays and the plan says so.
79. "Add to the Draft" puts each change in the draft. Review shows them, and nothing changes on a file host before the write. "Add to the Draft" keeps the earlier value of `files_connector_id` with the draft, and then it changes the value. A discard of the draft puts back the earlier value. A write clears the kept value (ADR 0261 items 20 and 21).

### The Old Files Of A Move

80. The check box "Delete the files on {host} when the move is complete" starts on. With the box off, the old files stay, and Studio does not ask again. The plan counts the old copies of each media file that the move uses on the target file host. This includes a file that is there ("Already on {host}"). The sheet then shows "Old files" and the check box for these copies (ADR 0261 item 22).

    A move from a `manual` file host keeps the old files. Review says that Studio cannot change or delete them (ADR 0293 item 33).
81. The waiting time is a select menu with 7, 30 and 90 days. It starts at 30 days.
82. A write that moves a file deletes no old copy. Studio records the old copy, the file host, the time and the waiting time. A file row has no **Move to {host}**. A move of one file is **Copy to {host}**, then **Use This Copy**. The row of a pending copy also has **Use This Copy**, so the two steps can go in one draft and one write. The copy from before then stays on its file host with **Delete**, and it is not in "Old files to delete" (ADR 0180 items 15 and 16).
83. The Files page lists a move that waits in the section "Old files to delete" (ADR 0180 item 3), with three lines: the new files, Music Index and the days.
84. A move is ready when its days are complete and Music Index does not give a different feed address. With no answer from Music Index, or with no entry for this feed, the days decide.
85. A ready move shows a notice with "Review the Deletion". This button puts a deletion for each old copy in the draft. The user reviews the diff and writes it.
86. "Delete Now…" does the same before the move is ready, after a confirmation sheet. "Keep the Files" removes the record, and the files stay.
87. Studio deletes an old copy only through `pipeline::write_draft`, with the ID of a diff that the user approved. It never deletes by itself.
88. A write that puts a file again at the path of a recorded old copy removes that record. The refusal of a deletion of a file that a feed uses still applies (ADR 0287 item 34).
89. The pointer file of a feed stays, as before.

### A Part Of A Release Moves

90. A draft can move the feed file when other files of the release stay on the old file host. The Files page then shows a notice with the count and "Move the Files Too".

### Move All Releases

91. The page of a file host has "Move All Releases…". Its sheet has the select of the file host, the waiting time and the check box.
92. The result is a change set, with one row and one diff for each feed on that file host, also a publisher feed. Only the files on that file host move. Each feed writes through `pipeline::write_draft` with the ID of its own diff (ADR 0207 item 52).
93. Discard puts back the draft of each feed from before the change, and removes the host operations of the move.
94. A release that has an open change set, or that Studio cannot start, stays out of the change set, and its row gives the cause. A draft that already moves its feed file also stays out, because Discard could not put that move back.

### The First Sheet Of A Delete

95. The action "Delete from File Host" is on the page of a feed with a connector. It does not show for a feed that was never written ([ADR 0369](../../adr/0369-review-and-write.md) item 50). It also does not show while the Retire block shows (item 109). Step 3 of the Retire block is then the only way to the delete, and **Move This Release…** does not change (ADR 0284 item 6).

    The action opens a sheet with the title "What do you want to do?". The sheet has no paragraph before its rows. Each row is a goal with one line of text. Only the last row is destructive. No row has the tag "Recommended".
96. The first row is "Put the feed on a different file host", with "Apps and Music Index follow. Nothing is lost." It opens the sheet "Move This Release…" (item 76).
97. The second row is "Take the feed out of the apps", with "The file stays. You can stop this later." It starts the retire.
98. The third row is "Delete the file", with "Music Index does not hold this feed." (ADR 0261 item 25, ADR 0284 item 7). It opens the sheet of item 113, which keeps the title "Delete the Feed File". The domain line of item 136 is below the rows.
99. When the sheet opens, it reads `POST /feeds/{id}/retire/state` one time. The third row shows only when the answer has `removal_done: true`. Until the answer arrives, the sheet shows the first two rows.
100. For a feed that Music Index holds, the sheet has the first two rows. The sheet gets no new text.

### Music Index Holds The Feed

101. A feed that Music Index holds has no delete in Studio. The user can delete its file only with the tools of the file host, outside Studio.
102. "Music Index holds the feed" means each answer that is not `removed`: `not_yet`, `held_with_other_guid`, `not_known_failed`, `not_known_no_guid` and `not_read`. When Studio cannot read Music Index, or the feed has no GUID, Studio cannot prove that Music Index does not hold it.
103. Music Index can hold the GUID of the feed at an address that is not the address of this file. Then the file is a leftover copy. The core gives `removal_done: true` for it. The sheet then shows the row of the delete, with the text "Music Index reads this feed from {address}. This file is a leftover copy." (ADR 0228 item 20).
104. Item 103 does not apply when Studio moved the feed from the address of Music Index to this file. Music Index then reads the earlier address until it follows the move (ADR 0184), and this file is the current feed (ADR 0228 item 21).
105. The core compares the two addresses after the same normalization that the core uses for a feed address (ADR 0228 item 22).
106. The core refuses a delete draft when Music Index holds the feed. The route `POST /feeds/{id}/delete/draft` reads Music Index one time with no lock of the workspace (ADR 0015), as the route of the retire state does. Each answer other than `removed` and other than a leftover copy of item 103 gives `409` with the code `index_holds_feed`. The UI does not repeat this rule. It uses `removal_done` from the core.
107. Thus two routes send a request to Music Index: the retire state and the delete draft.

### Retire

108. A retire sets "Hide from apps" (ADR 0063) in the draft, and the user reviews and writes it. It is a usual write, with its announcement. On a `manual` file host, the hide update is an upload by hand with the upload sheet (ADR 0293 item 34).
109. The Retire block shows when `ask` of the retire state is not `no` and the feed has no done delete (ADR 0284 item 1). The page shows three steps: the feed asks to be removed, Music Index removes the entry, and the delete of the file. Each button of the Retire block is on the row of its step, at the right. No row of buttons is below the steps (ADR 0284 item 2):
     - Step 1 has **Stop Retiring** (item 111).
     - Step 2 has **Check Again**. The line "Checked at {time}" is below the text of step 2.
     - Step 3 has **Delete the File** after `removal_done` is true (item 112).

     The second step reads `GET /v1/feeds/{guid}` when the page opens and when the user selects **Check Again**. Items 99 and 106 give the other times of a request to Music Index.
110. The head row of the Retire block has the label "Retire" and one state line. The UI selects the line from the retire state, in this sequence (ADR 0284 item 4):
     1. `ask` is `written_cleared`: "Write the draft to stop".
     2. `ask` is `draft_only`: "Write the draft to start".
     3. `removal_done` is true: "Ready to delete the file".
     4. Each other state: "Waiting for Music Index".

     The text of step 2 ends with the line "Studio cannot check Podcast Index." The domain line of item 136 stays below the head row (ADR 0284 item 5).
111. **Stop Retiring** shows only when `ask` is `draft_only` or `written`. With `written_cleared`, the draft already shows the feed, so the button does not show. The UI reads `ask` from the core and adds no feed rule (ADR 0065, ADR 0284 item 3). **Stop Retiring** clears the switch in the draft, and the user reviews and writes it. Item 123 gives a feed with a done delete.
112. Step 3 of the Retire block shows no button before `removal_done` is true. Its text is "Wait until Music Index removes the entry." After `removal_done` is true, step 3 has **Delete the File** on its row. It opens the sheet of item 113.

     On a `manual` file host, the step "Delete the file" gives the list of the files to delete by hand. Its text is "Delete these files by hand on {host}." A file that a different feed uses, and a pointer file, are not in the list (items 114 to 116). Studio reads each address after the person confirms. A file that still answers keeps its row. Studio does not say that it deleted a file (ADR 0293 item 35).

### The Delete

113. A final sheet, "Delete the Feed File", names the file host and the path. It shows three state points, and the domain line of item 136 below them. Its button stays off until the user types the exact title of the feed. A feed with no title uses its file name. The points are (ADR 0261 item 26):
     - "✓ Music Index does not hold this feed"
     - "✓ Studio keeps a copy of the feed"
     - "↺ You can put the file back later with **Put the File Back** on this feed"
114. One check box, off at the start, adds the audio and the image files of the release. A file that a different feed uses, or a pointer file, stays. The sheet counts each of them.
115. The delete goes through `pipeline::write_draft`, with the ID of a diff that the user approved (ADR 0007). A snapshot of the file comes first. Studio reads the file before the delete, and the conflict check of ADR 0007 stops a delete when the file changed.
116. The core refuses the delete of a pointer file of a move. A publisher feed in the collection that links to this feed gets a line in the sheet.
117. After the delete, the feed stays in the collection as read-only, with its last copy. A write to the same address brings the file back. The text says that a different address does not give the entry back.

### The Review Of A Delete

118. When the diff has an operation with `deletes_feed_file`, the write button of the review is destructive. Its label gives the count of the delete operations: **Delete the Feed File** for one, and **Delete N Files** for more than one. During the write, the button shows the usual progress label.
119. The destructive write button is the first button of the footer, at its left edge (ADR 0193 items 1 and 4).
120. In a delete review, **Discard the Draft** becomes **Cancel the Delete**, in the normal style, at the right edge. It does the same action. A delete draft holds no edit, so this button removes no work of the user. The footer thus has one destructive button.
121. A review with no delete keeps its footer. The count and the marker come from the diff of the core. The UI adds no rule about which file is the feed file.

### A Feed With A Done Delete

122. `retire_facts` gives `Written` when the feed has a done delete and its draft hides the feed. The snapshot of the delete is the last write. Step 1 thus shows the existing text "Hide from apps is on in the last write." The UI keeps no copy of this rule. Item 170 gives an open point about this item.
123. A feed with a done delete does not show the Retire block, also when its draft hides the feed. It thus does not show **Stop Retiring** (ADR 0284 item 1). The notice of item 124 gives its action, and the section "Feed" shows the domain line in the place of the Retire block (item 140). This changes ADR 0261 item 27.
124. A notice below the page head of a feed with a done delete shows on each tab (the archived [ADR 0231](0231-a-new-release-writes-its-artist-page-and-the-files-of-a-restored-release.md) items 1 and 2). It says "The feed file of this release is deleted from its file host." It has only **Put the File Back** (items 127 to 129). It has no **Check Again**, because no step shows the answer of a check after the delete (ADR 0284 items 8 and 9).
125. A feed with a done delete does not show the select menu "Link to an artist or label page" and **Link to This Page**. The rows of the linked pages stay. The API gives the done delete on the feed row, so that the section does not need the retire state.
126. A different read-only feed (items 15 to 27) keeps these controls. Item 125 applies only to a done delete.

### Put The File Back

127. Each feed with a done delete shows the button **Put the File Back** in the notice of item 124. This also applies when the feed is not hidden (ADR 0261 item 27). The notice is the only place of the button (ADR 0284 item 8).
128. The button calls `POST /feeds/{id}/delete/restore`, shows the draft of the answer and opens Review. The user writes the draft as a usual write (ADR 0007). A discard of the draft gives the state after the delete again.
129. The file comes back as it was at the delete, with "Hide from apps" on. The UI adds no rule. An error of the route, for example a file at the path, shows next to **Put the File Back**. ADR 0284 item 8 moved that button into the notice of item 124, so the error shows in that notice.

### A Write Of Only Deletions

130. When each operation of the diff is a deletion, and the feed file does not change and does not move, the write button is destructive. Its label is **Delete 1 File** or **Delete N Files**, with the count of the delete operations.
131. The destructive write button is the first button of the footer (ADR 0193 items 1 and 4). **Discard the Draft** then has the normal style, at the right edge. The footer thus has one destructive button.
132. A refused deletion (ADR 0287 item 34) does not count. A diff with only refused deletions has no write.
133. A write that changes the feed and also deletes a file keeps **Write to the File Host**. Items 118 to 120 do not change.
134. A write of only deletions (item 130) sends no podping. The feed file does not change, so an index has nothing new to read. `plan_announcements` (`crates/core/src/pipeline.rs`) plans no announcement and gives the skip cause `feed_unchanged`.
135. The review footer shows the line "No podping: this write does not change the feed." in the position of the check box (ADR 0327 item 19). The UI shows the cause from the core and adds no rule about the operations.

### The Domain Line

136. The domain line is one warning with these words: "Keep the domain {host}. If it expires, its new owner can take over this feed and its payments." `{host}` is the host of the public address of the feed.
137. For a feed with a done delete, the words are: "Keep the domain {host}. If it expires, its new owner can publish a feed with the same GUID and collect the payments that apps still send to it." The user has no feed at the address then, so the words of item 136 do not give the danger.
138. The domain line has the style of a warning: the triangle icon and the Warning color (ADR 0191 item 1, musicindex ADR 0068 R-STATUS-1).
139. The core gives the host as `address_host` on the feed row of the API. The UI does not get a host from an address. A feed with no public address, or with a placeholder address, has no `address_host`, and the line does not show.
140. The domain line shows in four places: the first sheet, the final sheet, the section "Feed" and the move sheet. In the section "Feed", it is in the Retire block. After a done delete, it is in the place of the Retire block, with the words of item 137 (ADR 0284 item 10). The sheet "Move This Release…" (item 76) shows it below the plan when the plan moves the feed file (`plan.feed.moves`). The host there is the host of the address before the move.

### The Media Host After A Follow

141. **Follow the Move** and **Use This File Host** can give the feed a connected file host. Then Studio also examines the media addresses of the feed that it read. When one connected file host gives each media address, the release files host becomes that file host.
142. When no connected file host gives each media address, the release files host does not change.
143. Items 141 and 142 change only the collection, as ADR 0211 item 9 gives. They write nothing to a file host.

### Send The Podping Again

144. A podping line with the state "Sent" has no button while Music Index has not answered.
145. In the notice after a write, a line with the state "Failed" has **Send the Podping Again**. A sent line gets it in the state "no reply" of [ADR 0388](../../adr/0388-feed-check.md) items 24 and 25.
146. In the notice after a move, a failed line always has **Send the Podping Again**. A sent line gets it after the wait of the write notice (`WRITE_NOTICE_AGE`, 5 minutes) from the time of the podping.
147. The button is in the podping line, at its right. The address in the line becomes shorter to give the button its space. The button does not add a row, so the notice keeps its height when the button comes or goes (ADR 0228 item 10).

### Empty Folders On A File Host

148. After Studio deletes a file from a file host with folders, it removes each folder that the delete left empty. It starts at the folder of the file and goes up.
149. Studio never removes a folder that holds a file or a folder. Studio never removes the root folder of the file host.
150. The SFTP connector and the local connector remove an empty folder. A connector with no folders (S3, Blossom and nsite) does nothing.
151. A failure to remove a folder does not stop the delete and gives no error to the user. The core logs it.

### Invariants

152. A move does not remove a file from the file host from before until the new feed is written and the new URLs are reachable.
153. The feed GUID and each item GUID do not change in a move, also in a move from a read-only feed (ADR 0325).
154. Studio does not select silently between two different addresses for one feed.
155. An inferred folder address does not replace an address that the user typed.
156. The write of a draft with no file host does not occur.
157. No write and no delete occurs without a diff that the user approved (ADR 0007).
158. No pointer file and no redirect occurs before the destination passes stage 2.
159. A refusal in stage 1 changes no file on a file host.
160. Each repair goes through the draft and the diff (ADR 0007).
161. The rules of items 28 to 75 are in the core (ADR 0065).
162. After a move, the feed on the new file host has a tag that names its own URL. On a `manual` file host, this applies only as item 64 gives (ADR 0293 items 9 to 11).
163. The pointer file names the destination.
164. A warning never stops a write.
165. Studio makes no request to Music Index for a retire or a delete at other times than the times of items 99, 106 and 109.
166. A text about Podcast Index states only what the sources show.

### Points That Stay Open

167. Does the self-hosted file host of item 2 run in the desktop and server shells, or as a separate program? The question stays open.
168. Which file host types can give a redirect from a previous URL? The question stays open. No v1 connector can set a redirect (item 50), and the local folder connector cannot (ADR 0204 item 17).
169. ADR 0261 item 21 is open for a review by the operator: a value that only the write sets, in place of the kept value of item 79. ADR 0261 owns that point.
170. Item 122 says that step 1 of a feed with a done delete shows "Hide from apps is on in the last write.". ADR 0284 item 11 kept item 122. But ADR 0284 item 1 removed the Retire block of such a feed (item 123), so no page shows that step 1. The rule of `retire_facts` in item 122 stays in force. The operator decides if item 122 keeps its second and third sentences. This consolidation does not decide it.

The third open question of ADR 0009, about the old copies after a move, has its answer in items 80 to 89.

## Alternatives Considered

The archived ADRs give the alternatives of each rule. These are the important alternatives:

- Studio hosts files for its users, as MSP 2.0 does. Rejected: Studio connects to file hosts and does not become one.
- Use only the address where Studio read the feed, or put the `self` link before the read address. Rejected: a feed from a folder has no read address, and the only difference in the corpus of 2026-10-22 was a stale `self` link.
- Select one address silently when sources are different. Rejected: an incorrect address makes the announcements fail without a sign.
- An editor with disabled fields and no draft for a read-only feed. Not chosen by the operator: the user cannot try an edit.
- Only one of the two choices of item 19. Not chosen by the operator. A feed on a service with no connector stays a draft. A user who controls the first file host gets a new address with no need.
- One check before the write, or a read after the pointer. Rejected: the new file host has no feed before the write, and a bad link after the pointer is on the old file host.
- A refusal for each self link that differs from the public address. Not chosen by the operator: it refuses a correct feed behind a `301`.
- An override for the user. Not chosen: the operator asked for a refusal.
- A delete of the file on the new file host after stage 2 refuses it. Rejected: the file can help the next try, and a delete is a host operation that the user did not see.
- Refuse a different file at the feed path with a clear cause, or replace it with no question. Not chosen: the user then cannot continue in Studio, or Studio can replace the feed of a different release.
- A tag in each new feed, or a tag only at a return. Not chosen: the index needs nothing for a feed that never moved, and a tag at each move is the form that Apple describes.
- A refusal of a second return. Rejected: the wait is in the index, and it ends.
- A deletion at the write, or an automatic deletion after the waiting time. Not chosen by the operator: an active feed must not lose its files abruptly, and the user sees no diff.
- The rows of the first sheet keep their action names (**Move It to a Different File Host**, **Retire It**, **Delete the File Only**). Not chosen: "Retire" is a word that the user must learn.
- A check box as the final check of a delete. Not chosen by the operator: people select it with no thought.
- Studio forgets the feed after the delete. Not chosen by the operator: Studio then has no copy to put back.
- Remove the delete for each feed, or count a failed read of Music Index as "not held". Not chosen: a feed that no index holds then has no delete, or a failed network read opens a delete.
- Hide the delete row only in the UI. Rejected: a different client of the API could still start the delete.
- **Write to the File Host** in the destructive style for a delete. Rejected by the operator: the label does not say that the write deletes files.
- Show **Stop Retiring** and **Link to This Page** dimmed for a deleted feed. Rejected by the operator: a dimmed button is hard to read.
- **Stop Retiring** in the head row of the Retire block. Not chosen: the button undoes step 1, so it is on step 1.
- The row of buttons below the steps, with only the change of item 111. Not chosen: the buttons stay far from their steps.
- The head line "Step 2 of 3". Not chosen: it does not tell the user what to do.
- During a retire, **Delete from File Host…** with no retire row in its sheet. Not chosen: two ways to the delete stay.
- After the delete, the notice keeps **Check Again**. Not chosen: the button shows no result.
- **Send the Podping Again** only on a failed line. Not chosen: a sent podping that Music Index does not follow then has no button.
- A folder removal only after the delete of a leftover copy. Not chosen: the delete of old files after a move leaves the same empty folders.

## Consequences

- A connector writes media files and feed files. The self-hosted file host obeys the same connector interface as each other file host.
- A move of a media file changes its URL. Studio updates each feed that refers to that file, through the write pipeline (ADR 0007).
- A move of a feed file writes `itunes:new-feed-url` (ADR 0325). Studio gives a redirect from the previous URL when the previous file host can do it (ADR 0204 items 17 and 18).
- The collection schema has the address source and the recorded difference ([ADR 0385](../../adr/0385-collections-and-account-transfer.md)). A feed without `atom:link rel="self"` depends on discovery or on the folder address.
- `isEditable` opens the editor with a draft with no file host. The core starts a draft with no connector, and the write refuses that draft until it has a file host.
- The large hero stays only in the read-only view of the other feed types. The task of ADR 0067 corrects its cover and its "File" text.
- After a move from a read-only feed, the address before the move continues to give the feed from before the move. Studio cannot stop that.
- A host failure stops a write with a followed URL until the host answers.
- A move can take 20 seconds more when the destination is slow to serve the new file.
- A refused move leaves files on the new file host until the next write or a deletion by the user.
- Studio needs a body read through the network policy in `write_draft`. The pipeline tests need a test double that serves the bodies.
- Condition 5 needs a route in Stophammer. That change needs a request and a decision in that repository.
- A tool other than Studio can still write a loop. The Stophammer request covers this.
- A move to a file host with an old copy of the same feed needs no other tool.
- A move reads one file from the new file host before the draft gets the move. With no answer from the file host, the refusal `FileExists` of item 46 stays.
- The diff of each move has one more line.
- A return in a wait completes only when Music Index reads the destination after the wait. ADR 0190 items 6 and 7 give the podping after the wait.
- A tag stays in a feed after its move. A copy of that file by hand then names the earlier address. Stophammer ADR 0083 section 2 item 3 examines this case.
- The file host from before keeps the old files for the waiting time, so a user can pay for two file hosts during that time.
- A check of Music Index does not prove that each app follows the move. The waiting time covers the other apps, and no measurement supports a specific number of days.
- A deletion is a second write, so a user must return to Studio to complete a move.
- The user reads one sentence about the one risk that stays, with the name of the domain.
- The words of items 136 and 137 give a conclusion that no test has shown.
- A `404` on a usual file host leaves an entry in Music Index. Studio cannot change this.
- The text of a sheet can become wrong when a rule of an index changes. A change of the Stophammer records needs an examination of these texts.
- A user who wants to delete an indexed feed must first retire it, or delete the file outside Studio.
- A feed with no GUID cannot be deleted in Studio.
- The sheet can show its third row a short time after it opens.
- The delete draft needs a network read. With no network, the delete stays off.
- The user sees in the button what the write deletes.
- Each button of the retire is on the row of the step that it changes.
- A retire has one way to the delete, and the delete has two names: "Delete the file" for the row and the step, and "Delete the Feed File" for the last sheet and its write.
- A deleted feed has one place for **Put the File Back**: the notice below the page head. It has a way back in the UI.
- Task 271 deleted the event `RETIRE_STATE` and the function `checkDeletedAgain`, because they had no caller.
- A user who deletes the old files of a move sees a red button with the count.
- A write of only deletions announces nothing, also when the announcements are on.
- The feed row of the API has the field of the done delete.
- The tab **Files** names the file host that holds the media files after a follow.
- The notice shows **Send the Podping Again** only when Music Index did not follow the podping or the podping failed.
- A delete leaves no empty folder on an SFTP host. A folder that a different app uses stays, because it holds files.
- The code comments, the test names and the failure messages in `crates/` that name an archived ADR of this area stay. The item map resolves them. A subsequent task changes them to the items of this ADR.

## Non-goals

- The feed check, the build date and the index view: items F1 to F6 of the [research request on a feed check with repairs](../../plans/research-feed-check-request.md). The display of the stored source URL is F3.
- An update of an older pointer after a second move.
- A lookup route in Stophammer (condition 5 of item 36).
- The form of the refusal in Review. A mockup comes before its UI packet.

## How This Decision Is Checked

Mechanical. Each test below comes from the check section of an archived ADR, of ADR 0291 or of ADR 0293. Its name or its message can name an archived ADR, and the item map gives the new item.

- A core test starts a draft for a feed with no connector, and the write refuses it (items 17 and 156).
- A core test links a connector to a read-only feed with a draft, and a different file on the file host gives a conflict (item 20).
- A core test moves a read-only feed to a file host, with no redirect and no pointer file, and the feed keeps its GUIDs (items 21 and 22).
- A Node test: the editor model opens a read-only album, publisher feed and playlist, and does not open a podcast feed (item 15).
- Core tests give each condition of item 36, except condition 5, with a scripted reader (`crates/core/tests/move_link.rs`). Each test proves that stage 1 changes no file. The archived ADR 0126 asked for a local test server. No test with a local test server exists, and this check stays open.
- A core test: a draft with a tag that names its own URL passes, with no read (item 31).
- A core test: chains with an end pass (scenarios S13 and S16). A loop of two URLs and of three URLs fails (scenarios S3 and S12).
- A core test: a self link that the draft does not change gives a notice and no read. The same self link, when the draft changes it, is refused (items 32 and 33).
- A core test: a destination that fails stage 2 gets no pointer. The feed keeps its location, and the draft keeps its move (item 45).
- A core test: after that refusal, a repair changes the bytes, and the next write completes the move (items 46 and 47).
- A core test: a slow destination passes on the second read (item 42).
- A core test: a move from A to B and then back to A completes. A has the feed, B has a pointer that names A, and A is not a pointer file in the collection (items 48 and 49).
- A core test: a file at a pointer path with a different `podcast:guid` gives `FileExists`, and the file does not change (item 48).
- A core test: a granted write passes with a tag that names a URL that nothing serves. `pipeline::write_granted` takes no reader. A subsequent write of the user reads that URL and refuses it (item 53).
- A core test: each repair changes only its link in the draft. The diff after the repair also keeps the earlier edits of the draft (item 47).
- A Rust test: a file with the GUID of the draft and with no record at the feed path gives a move. The write replaces the file (items 56 and 57).
- A Rust test: a file with a different GUID gives `FileExists` with the title and the GUID. With the mark of item 61, the write replaces it. When the file changed after the mark, the write gives `FileExists` (items 59 to 62).
- A Node test: the UI model of the move sheet gives **Replace the File** for that refusal, and **Add to the Draft** is not available (items 60 and 63).
- A core test: after a move, the feed on the new file host has a tag with the exact text of its URL. The failure message names Stophammer ADR 0083 section 2 and the record of the tag (item 64).
- A core test: the same after a return, and after two returns in sequence.
- A core test: the same for a feed with no self link, and for a draft with a different tag before the move (items 64 and 66).
- A core test: Undo of a move gives the tag of the base, and it gives no tag when the base has none (item 67).
- A core test: the diff of a move shows the tag (item 65).
- A core test: a new tag is the first child of the channel. A tag of the base does not move to the first child. No test examines its exact position (item 70).
- A core test: a new feed on a `manual` file host has no self link while Studio does not know its address. A feed with a placeholder GUID that moves to such a host also has none (item 64, ADR 0293 item 9). No test examines the self link with the check box on.
- An API test: **Use the New Address** sets the new address. It records the address before as the source of the move, and it queues the new address. The bytes that the test serves at the new address have no `itunes:new-feed-url`. No test examines the old file (items 22 and 24, ADR 0293 item 29).
- A core test: **Save the Pointer File** gives the file name of the feed, and its `itunes:new-feed-url` names the new address. No test compares the other content with the last written feed (item 68, ADR 0293 item 33).
- A Node test: the model module gives the warning only when `replaces_pointer` is true (item 73).
- A core test of `outside::folder_result` gives `same` for equal reads and `different_files` for different bytes. It gives `read_failed` for a failed read and `different_address` for a difference of more than `www.`. An API test proves that a recorded `same` hides the feed from the file host card. An API test proves that a difference of more than `www.` lists the feed with the cause `different_address` (item 12, ADR 0291 items 19 to 21).
- A core test: a delete needs an approved diff, keeps a snapshot, and stops when the file changed (item 115).
- A core test: the delete refuses a pointer file, and keeps a file that a different feed uses (items 114 and 116).
- A core test: after the delete, the feed is read-only with its last copy, and a write to the same address brings the file back (item 117).
- A Node test: the model gives the steps of a retire from the state of the core. The button of the final sheet waits for the exact title (items 109 and 113).
- A Node test: the rows of the first sheet have the titles and texts of items 96 to 98. With `removal_done: true`, they are three rows, and no row has a tag. With `removal_done: false`, with no answer and with each answer of item 102, they are the first two rows (items 95 and 98 to 102).
- A Node test: the domain line has the words of item 136 for a host and the words of item 137 for a done delete. It gives no line for no host. The three points of item 113 are there, and the UI has no "You lose these things".
- A Node scan test: the first sheet, the final sheet, the Retire block and the move sheet use the domain line function. The scan does not examine the domain line in the place of the Retire block after a done delete (item 140).
- A Rust test: the feed row gives `address_host` for a public address, and none for a placeholder address (item 139).
- A Node test proves that step 3 has no button before `removal_done`, and has **Delete the File** after it (item 112).
- A Node test: the view of the steps gives **Stop Retiring** on step 1 for `draft_only` and `written`, and no button on step 1 for `written_cleared` (items 109 and 111).
- A Node test: the view of the steps gives **Check Again** on step 2, with the line "Checked at {time}" as its note. The text of step 2 ends with "Studio cannot check Podcast Index." (items 109 and 110).
- A Node test: the head line function gives each of the four lines of item 110.
- A Node test: `retireBlockShown` gives false with no retire state and for `ask: 'no'`, with and without a done delete. It gives true for `ask: 'written'` with no done delete (items 109 and 123). No test gives a done delete with an other value of `ask`.
- A Node scan test: **Check Again** on step 2 reads the retire state again through `loadRetire` (item 109).
- A Node scan test: in `editor.js`, the condition of **Delete from File Host…** has five terms: a feed that was written, a file host, no done delete, no retire and no active retire (item 95).
- A core test proves that the guard of the delete draft refuses each answer of item 102 with `IndexHoldsFeed`. The guard accepts `removed` and a leftover copy. An API test proves that the route gives `409` with `index_holds_feed` for a held feed and for a failed read. A `removed` answer gives a draft (item 106).
- A Node test: a leftover copy shows the row of the delete and the line of item 103.
- A Node test proves the label of item 118 for one and for three delete operations. A Node scan test proves that the destructive button comes before **Cancel the Delete**. **Write to the File Host** stays in the primary path for a review with no delete (items 119 to 121).
- A core test proves that `retire_facts` gives `Written` for a feed with a done delete and a hidden snapshot. It gives `No` for a done delete with a visible snapshot. An API test gives `draft_only` for a retire in the draft of a feed with no delete (item 122).
- An API test proves that the feed row gives `host_deleted` for a feed with a done delete. A Node scan test finds the guard `!feed.host_deleted` before the linked page picker and before its hint. It does not find the end of the guard (item 125).
- A Node test: `deletedNotice` gives the text of item 124 and only the action `restore` for a feed with a done delete. It gives no notice for a different feed. `app.js` calls `deletedNotice(feed)`. The test does not examine the position of the call (items 124 and 127).
- A Node test proves the write view of only deletions: **Delete 1 File** and **Delete N Files**. It proves no destructive view with a feed change, a feed move, an upload or no operation. A core test proves that a refused deletion is in `blocked` and does not give `feed_unchanged` (items 130 to 133).
- A Rust test proves that the diff of a write of only deletions gives no announcement and the skip cause `feed_unchanged`. It also proves that the diff of a write that changes the feed and deletes a file keeps its announcement. No test examines the announcement queue after the write (item 134).
- A Node test proves the footer line of item 135 for the skip cause `feed_unchanged`.
- An API test: a retire of a feed on a `manual` file host starts the upload session for its hide update (item 108, ADR 0293 item 34).
- A core test: the delete list of a feed on a `manual` file host leaves out a file that a different feed uses. An API test: an address that still answers keeps its row, and the delete is done only after each address stops to answer. A Node test gives the text of the list. No test puts a pointer file in the list (item 112, ADR 0293 item 35).
- Core test: a follow to a file host that gives each media address changes the release files host. A follow with a media address on no connected file host keeps it (items 141 and 142).
- UI test: the waiting notice has no podping action. The no reply notice and a failed line have **Send the Podping Again**. A move line gets it only after the wait (items 144 to 146).
- Connector tests of the local connector and of the SFTP connector: a delete removes the empty folders below the root, and keeps a folder that holds a different file (items 148 to 150).
- The commit checks pass.

Some tests examine parts of these items: the address tests in `crates/core/src/address.rs` (items 5 to 14), `crates/api/ui-tests/feedfacts.test.mjs` (item 8) and `crates/api/ui-tests/movelink.test.mjs` (the texts of item 55). No test examines the text of item 23 or items 76 to 94 as one set. The archived ADR 0009, ADR 0021 and ADR 0148 had no check section.

Visual (the agent session with screenshots, then the operator):

- The editor of a read-only album shows its cover, its tracks and "read-only" in the eyebrow (item 16).
- Review of a read-only draft shows the two choices and the warning of item 23.
- Review shows a refusal with each hop, and the notice of item 33, at 1280 px and at 390 px with touch.
- Review shows the warning of a return at the top of its body (item 71), at 1280 px and at 390 px with touch. A move that is not a return has no warning.
- The move sheet with the refusal and **Replace the File**, at 1280 px and at 390 px. The Review row of items 58 and 61 at the same widths.
- The file host card of a feed with a difference of only `www.`, at 1280 px and 390 px (item 12).
- Each sheet of a delete and the retire page, at 1280 px and at 390 px with touch.
- The sheet of a held feed and of a feed that Music Index does not hold, at 1280 px light and 390 px dark. The Retire block of a held feed: step 3 has no button.
- The Retire block of a written retire that Music Index holds, at 1280 px and at 390 px, in the two themes. The head says "Waiting for Music Index". Each button is on its step. **Delete from File Host…** does not show (items 95 and 109 to 111).
- The Retire block after `removal_done`. The head says "Ready to delete the file", and step 3 has **Delete the File** (items 110 and 112).
- The Retire block with `written_cleared`. Step 1 has no button, and the head says "Write the draft to stop" (items 110 and 111).
- The review of a delete with the audio and image files, at 1280 px light and 390 px dark. **Delete N Files** is red and first, and **Cancel the Delete** is at the right edge.
- The page of a deleted feed. The notice has only **Put the File Back**. The section "Feed" has the domain line and no Retire block. **Stop Retiring** and **Link to This Page** are not on the page (items 123 to 127 and 140).
- Walk screenshots of the notice after a write in the waiting and no reply states, at 1280 px and 390 px. The notice keeps one height.

Human, by the operator. The review files and the [operator human checks](../../runbooks/operator-human-checks.md) give the state of each gate:

- A move between two real file hosts, and a return. A second app reads the feed at the new address after each move.
- After a release of Stophammer holds ADR 0083: a move and a return between two real file hosts. After each step, `GET /v1/feeds/{guid}` of the index gives the new address.
- In the desktop app, move only the feed file of "HeyCitizen's Test Album" to `heycitizen`. The old copy at `TestAlbum/test.xml` becomes the feed. This gate stays open until it runs.
- Retire and delete a test feed on a real file host. Read the index before and after each step.
- Retire a test feed on a real file host, and examine the Retire block at each step.
- In the desktop app, open **Delete from File Host…** of a feed that Music Index holds. The sheet has only the rows of items 96 and 97. This gate passed on 2026-11-14, with the row names of that date.
- In the desktop app, start a delete of a test feed on a file host. The review shows the red **Delete N Files** first. **Cancel the Delete** stops the delete. This gate passed on 2026-11-14 in the [human check walk of 2026-11-14](../../reviews/2026-11-14-human-check-walk.md), check 1. The examination of the deleted test feed on that date also passed.
- Delete a test file on the real SFTP host, and make sure that its empty folder goes (items 148 to 150).

## Item Map

### The Items Of ADR 0283, ADR 0284 And The Changes After Them

The map gives the item of this ADR for each item of ADR 0283 and ADR 0284, and for each change of a subsequent ADR. "None" gives the cause.

| Item | New item |
| --- | --- |
| ADR 0283 items 1 to 169 | 1 to 169, with the changes of the rows below |
| ADR 0284 item 1 | 109 and 123 |
| ADR 0284 item 2 | 109 (step 3: 112) |
| ADR 0284 item 3 | 111 |
| ADR 0284 items 4 and 5 | 110 |
| ADR 0284 item 6 | 95 |
| ADR 0284 item 7 | 98 |
| ADR 0284 item 8 | 124 and 127. Item 129 names the notice as the place of an error |
| ADR 0284 item 9 | 124 |
| ADR 0284 item 10 | 123 and 140 |
| ADR 0284 item 11 | None. It keeps items 122, 125 and 126. Item 170 gives an open point about item 122 |
| ADR 0284 "Changes" line of ADR 0261 item 27 | The "Changes" line of ADR 0261 item 27, and item 123 |
| ADR 0291 items 19 to 22 | 12. Item 7 points to item 12. ADR 0291 stays current |
| ADR 0293 items 9 to 11 | 64 and 162. ADR 0293 stays current |
| ADR 0293 item 29 | 22 and 24 |
| ADR 0293 item 33 | 68, 76 and 80 |
| ADR 0293 item 34 | 108 |
| ADR 0293 item 35 | 112 |
| ADR 0285 item 2, with no "Changed by" line | 95. ADR 0285 stays current |

### The Items Of The ADRs That ADR 0283 Superseded

ADR 0283 gave this map of the eleven ADRs that it superseded. Each new item is the item of this ADR with the same number. "Changed" names the subsequent ADR that gave a change to the item. "None" gives the cause and the owner of a rule that is not live.

| Archived item | New item |
| --- | --- |
| ADR 0009 item 1 | 1 (changed: ADR 0035, "Rules That This ADR Replaces") |
| ADR 0009 items 2 and 3 | 2 and 3 |
| ADR 0009 item 4 | 4 |
| ADR 0009 Consequences | Consequences, the first three entries |
| ADR 0009 invariants | 152 and 153 |
| ADR 0009 open questions 1 and 2 | 167 and 168 |
| ADR 0009 open question 3 | None. ADR 0148 answered it, in items 80 to 89 |
| ADR 0021 items 1 to 3 | 5 to 7 |
| ADR 0021 item 4 | 8 (changed: ADR 0184 items 1 and 2, for the Files page) |
| ADR 0021 item 5 | 9 |
| ADR 0021 items 6 to 10 | 10 to 14 |
| ADR 0021 invariants | 154 and 155 |
| ADR 0067 items 1 to 4 | 15 to 18 |
| ADR 0067 item 5 | 19 (changed: ADR 0277 item 23, the words "file host") |
| ADR 0067 item 6 | 20 (changed: ADR 0277 items 22 and 23, File hosts) |
| ADR 0067 items 7 to 9 | 21 to 23 |
| ADR 0067 item 10 | 24 (changed: ADR 0189 items 1 and 2, which ADR 0255 item 22 restates: one address) |
| ADR 0067 item 11 | 25 (changed: ADR 0180 items 15 and 16, the move of one file) |
| ADR 0067 item 12 | 26 (archived ADR 0041 item 5 is ADR 0255 item 5) |
| ADR 0067 item 13 | 27 |
| ADR 0067 invariants | 153, 156 and 157 |
| ADR 0126 items 1 to 4 | 28 to 31 |
| ADR 0126 items 5 to 7 | 32 to 34 |
| ADR 0126 item 8 | 35 (changed: ADR 0127, the time request) |
| ADR 0126 items 9 to 12 | 36 to 39 |
| ADR 0126 items 13 to 15 | 40 to 42 |
| ADR 0126 item 16 | 43 (archived ADR 0038 item 19 is ADR 0204 item 19) |
| ADR 0126 items 17 and 18 | 44 and 45 |
| ADR 0126 item 19 | 46 (changed: ADR 0178, a file with no record) |
| ADR 0126 item 20 | 47 |
| ADR 0126 item 21 | 48 (changed: ADR 0178, a file with no record) |
| ADR 0126 items 22 and 23 | 49 and 50 |
| ADR 0126 items 24 and 25 | 51 and 52 |
| ADR 0126 item 26 | 53 (changed: ADR 0127, the time request. Archived ADR 0054 items 13 and 15 are ADR 0255 items 48 and 50) |
| ADR 0126 items 27 and 28 | 54 and 55 |
| ADR 0126 invariants | 153 and 158 to 161 |
| ADR 0126 "Alternatives Considered", the tag in the new feed | 64 (ADR 0128 decided it) |
| ADR 0178 items 1 to 3 | 56 to 58 |
| ADR 0178 items 4 to 7 | 59 to 62 |
| ADR 0178 item 8 | 63 |
| ADR 0128 items 1 to 4 | 64 to 67 |
| ADR 0128 item 5 | 68 (archived ADR 0038 is ADR 0204 item 18) |
| ADR 0128 item 6 | 69 |
| ADR 0128 item 7 | 71 (changed: ADR 0190 items 1 to 4, the text, and ADR 0191 items 1 to 3 and 6, the style and the position) |
| ADR 0128 item 8 | 72 (changed: ADR 0190 items 1 to 5, the time from the index) |
| ADR 0128 item 9 | 73 |
| ADR 0128 item 10 | 74 (changed: ADR 0190, the field `return_wait_until`) |
| ADR 0128 item 11 | 75 |
| ADR 0128 item 12 | 70 |
| ADR 0128 invariants | 153 and 162 to 164 |
| ADR 0148 item 1 | 76 (changed: ADR 0177 items 1 to 3, and ADR 0180 item 2) |
| ADR 0148 items 2 and 3 | 77 and 78 |
| ADR 0148 item 4 | 79 (changed: archived ADR 0230 items 20 and 21, which ADR 0261 items 20 and 21 restate) |
| ADR 0148 item 5 | 80 (changed: archived ADR 0230 item 22, which ADR 0261 item 22 restates) |
| ADR 0148 item 6 | 81 |
| ADR 0148 item 7 | 82 (changed: ADR 0180 items 15 and 16, no **Move to** on one file) |
| ADR 0148 item 8 | 83 (changed: ADR 0180 item 3, the name of the section) |
| ADR 0148 items 9 to 14 | 84 to 89 |
| ADR 0148 item 15 | 90 |
| ADR 0148 items 16 to 19 | 91 to 94 (item 17: archived ADR 0091 is ADR 0207 item 52) |
| ADR 0131 item 1 | 95 |
| ADR 0131 items 2 and 3 | 96 and 97 (item 2: archived ADR 0038 is ADR 0204, and the move is "Move This Release…" of ADR 0177 item 2) |
| ADR 0131 item 4 | 98 and 99 (changed: ADR 0200 item 4, and archived ADR 0230 item 25, which ADR 0261 item 25 restates) |
| ADR 0131 item 5 | 108 |
| ADR 0131 item 6 | 109 (changed: ADR 0200 items 6 and 7, two more requests) |
| ADR 0131 item 7 | 110 |
| ADR 0131 item 8 | 111 (changed: ADR 0198 item 6, a done delete) |
| ADR 0131 item 9 | 112 (changed: ADR 0200 item 5, no **Delete Anyway**) |
| ADR 0131 item 10 | 113 (changed: archived ADR 0230 item 26, which ADR 0261 item 26 restates) |
| ADR 0131 item 11 | 114 |
| ADR 0131 item 12 | 115 (changed: ADR 0198 items 1 to 3, the review of a delete) |
| ADR 0131 items 13 and 14 | 116 and 117 |
| ADR 0131 items 15 to 19 | 136 to 140 (item 19: "Move This Release…" is item 76) |
| ADR 0131 invariants | 157, 165 and 166 (the request invariant changed: ADR 0200 item 7) |
| ADR 0200 item 1 | 101 |
| ADR 0200 item 2 | 100 (changed: the revision of ADR 0131 of 2026-11-15, the goal rows) |
| ADR 0200 item 3 | 102 |
| ADR 0200 item 4 | 99 (changed: ADR 0228 items 20 to 22, a leftover copy. The tag "Recommended" is gone, by the revision of ADR 0131 of 2026-11-15) |
| ADR 0200 item 5 | 112 |
| ADR 0200 item 6 | 106 (changed: ADR 0228 items 20 to 22, a leftover copy) |
| ADR 0200 item 7 | 107 and 165 |
| ADR 0200 item 8 | 117 (the restore does not change) |
| ADR 0228 items 20 to 22, the change of ADR 0200 | 103 to 105 |
| ADR 0198 items 1 to 4 | 118 to 121 |
| ADR 0198 item 5 | 122 |
| ADR 0198 item 6 | 123 and 124 (changed: archived ADR 0230 item 27, which ADR 0261 item 27 restates) |
| ADR 0198 item 7 | 125 |
| ADR 0198 item 8 | 126 |
| ADR 0198 item 9 | 127 (changed: archived ADR 0230 item 27, which ADR 0261 item 27 restates) |
| ADR 0198 items 10 and 11 | 128 and 129 |
| ADR 0198 items 12 to 15 | 130 to 133 |
| ADR 0198 items 16 and 17 | 134 and 135 (item 17: archived ADR 0205 item 19 is ADR 0255 item 19) |
| ADR 0229 items 1 to 3 | 141 to 143 |
| ADR 0229 items 4 to 7 | 144 to 147 (item 5: archived ADR 0175 item 1 is ADR 0273 items 24 and 25) |
| ADR 0229 items 8 to 11 | 148 to 151 |
