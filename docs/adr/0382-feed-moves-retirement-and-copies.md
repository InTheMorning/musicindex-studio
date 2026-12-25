# ADR 0382: Feed Moves, Retirement And Copies

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0184](../archive/adr/0184-after-a-move-studio-shows-the-podping-of-the-move.md), Notice after a move.
- Supersedes: [ADR 0189](../archive/adr/0189-a-move-sends-one-podping-of-the-old-address.md), One podping for a move.
- Supersedes: [ADR 0190](../archive/adr/0190-review-gives-the-return-wait-of-music-index.md), Return wait in Review.
- Supersedes: [ADR 0191](../archive/adr/0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md), Return warning and podping resend.
- Supersedes: [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md), Copy files and source host values.
- Supersedes: [ADR 0299](../archive/adr/0299-feed-moves-and-retirement.md), Feed moves and retirement.
- Supersedes: [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md), Retire steps and delete file list.
- Supersedes: [ADR 0346](../archive/adr/0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md), Copy fees, hidden writes and library cleanup.
- Supersedes: [ADR 0349](../archive/adr/0349-retire-and-remove-is-the-last-section-of-settings-and-the-row-menu-opens-it.md), Retire and remove in Settings.

## Context

Studio connects a collection to file hosts. A user can move a feed or its media files, return to an earlier address, or copy a release. A user can also retire a feed, delete its hosted files or remove it from the collection. Studio uses Review for changes on a file host. Music Index reads feed updates and moves after a podping.

## Decision

### Studio Connects To File Hosts

1. Studio does not host files, and it does not give files to the public. It keeps a library on the computer of the user ([ADR 0384](0384-library-and-file-operations.md) item 1), and it connects to file hosts through connectors. A server with `--hold-assets off` keeps an asset only until its write ([ADR 0384](0384-library-and-file-operations.md) items 66 to 83).
2. An optional basic self-hosted file host uses the same connector interface as each other file host.
   Studio sets up and configures this file host for the user. The user can select a different file host.
3. Each file host is a module. No part of Studio depends on one file host.
4. The user can move some or all files between file hosts. This includes feed files, audio and art.
   A move changes the placement of a file in the library. A move of a media file changes its URL.
   Studio uses the write pipeline to update each feed that refers to that media file.
   See [ADR 0384](0384-library-and-file-operations.md) items 18 to 23.

### The Sources Of The Public Address

5. A feed has one public address in the collection. Studio takes it from the first source in this list that gives one:
   1. The address where Studio read the feed, after each redirect: a pasted address, a search result, a publisher link or an MSP 2.0 backup.
   2. The `href` of the first `atom:link` with `rel="self"` in the feed.
   3. The public address of the folder connector, with the file path added.
6. The collection records which source gave the address.
7. When two sources give different addresses, Studio keeps the address of the first source. The collection records the difference. The UI shows it on the feed and on the file host card. Item 12 gives the case of a difference of only `www.`.
8. Studio records the value of `itunes:new-feed-url` and the core compares it with the public address.
   Studio records the tag as a difference. Studio uses the tag as the address only after a selection by the user.

   "Feed facts" shows the tag when the feed has it.
   The Files page shows "The feed file names the new feed address {address}." only when the draft adds a value that the hosted file does not have.
   When the tags have the same value, the line stays hidden. The feed file row in "File hosts" gives the address.
9. Studio does not change a feed file because of a difference. The user decides.

### The Public Address Of A Folder

10. After a folder match, Studio examines each linked feed with a public address. When the address ends with the file path of the feed, the start of the address is a candidate. The candidate is a possible folder address.
11. When all candidates are the same, and the folder has no public address, Studio sets the folder address to that candidate. The UI tells the user that Studio found the address from the feeds.
12. When the candidates differ, Studio sets no folder address. The file host card lists each feed whose address differs from the folder address.

    - When the only difference is `www.` at the start of the host name, the outside check reads the feed at both addresses.
    - When both reads give the same bytes, the core records that the addresses agree. The card hides the row, and the feed has no difference mark.
    - When the bytes differ or a read fails, the row stays. It shows "Feed: {address}" and "Folder: {address}".
    - Different bytes give "The two addresses give different files. Open the release and examine its address." A failed read gives "Studio could not read {address}." in place of the first sentence.
    - A difference of more than `www.` gives the two addresses and "Open the release and examine its address."
    - The core compares the addresses. The check writes nothing and needs no vault. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 6 and 9.
13. Studio does not replace a folder address that the user typed.
14. A feed with no address from source 1 or 2 then gets its address from source 3.

### A Read-Only Feed Opens In The Editor

15. A read-only feed of a type that the editor opens, an album, a publisher feed or a playlist, opens in the editor. A feed of a different type keeps the read-only view, with the large hero.
16. The editor of a read-only feed has the same pages, fields and outline as for a feed with a connector. The eyebrow of the compact header shows "read-only".
17. The core keeps a draft for a read-only feed. The base of the draft is the XML of the last public read, and its version is the SHA-256 of those bytes.
18. **Read Again** reads the public address. If the hosted file changed after a draft with edits started, the draft keeps its base.
    See [ADR 0369](0369-review-and-write.md) items 2 and 3 for the write conflict.

### The Write Of A Read-Only Feed

19. The draft of a read-only feed has no file host. Review shows the diff, and the write needs a file host first. Review gives two choices: **Connect the File Host of This File** and "Move to a file host" ([ADR 0376](0376-shell-navigation-and-page-fit.md) items 22 to 25).
20. **Connect the File Host of This File** opens File hosts. When a connector links the feed by its `podcast:guid` ([ADR 0381](0381-the-start-and-the-add-pages.md)), the feed gets that connector and keeps its address. The draft stays. When the SHA-256 of the file on the file host is not the base of the draft, the write shows a conflict.
21. "Move to a file host" selects a connected file host. It becomes the host of the feed XML and the default host of new files.
    A read-only feed has no path. The new path is the release folder, then the file name from the public address.
    See [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 85 to 89 for feed moves and [ADR 0368](0368-feed-types-and-feed-identity.md) item 8 for identity.
22. For a move from a read-only feed, Studio sets no redirect and writes no pointer file. Studio cannot write to the original file host.
    **Use the New Address** on a `manual` file host also records a move without a change to the earlier file.
    See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 27.
23. Before the write of such a move, Review tells the user that the file at the address before the move stays and does not change. An app that reads that address continues to receive the feed from before the move.
24. The diff and the write of a move of the feed file give one announcement. It names the address before the move.
    A podping of the old address lets an index find the pointer or redirect. A podping of the new address can cause a duplicate entry.
    If the move has no earlier address, it announces the new address.
    
    An earlier queued announcement of the new address stays in the queue. The move notice omits it.
    For **Use the New Address** and uploads with an address that Studio learns after Review, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 22 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 89.
    For a folder with a public address, the announcement waits for **Check the Addresses**. See [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) item 21.
25. Each file of the feed keeps its address after the move. The user can move the files on the Files page (items 76 to 90).

### Links And Writes Of A Read-Only Feed

26. For file host requirements on publisher links, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 5.
27. A read-only draft uses the approved diff and `pipeline::write_draft` when it gets a file host. See [ADR 0369](0369-review-and-write.md) items 1 to 4.

### The Names Of A Body

28. A body names the URL in `itunes:new-feed-url` and the URL in the `href` of the first `atom:link` with `rel="self"`.
29. The core compares two URLs as exact text, as Stophammer does. Each spelling gives a different URL.
30. The URL of a read body is the address after each redirect. A chain visits the requested address and that address.
31. The URL of a draft is the address that the write gives: the destination of the move, otherwise the public address. A draft on a file host with no public address has no URL. A body that names only its own URL, or names nothing, is the end of a chain.

### What The Core Follows

32. The core follows the tag of a draft when it names a different URL, even when the draft keeps the tag.
    It follows a self link to a different URL only when the draft changes that link from its base.
    Item 33 applies to a self link that the draft keeps.
33. Review gives a notice for a self link that names a different URL and that the draft does not change. The core does not read that URL. Items 7 and 9 stay in force for that difference.
34. The core reads each followed URL with `NetPolicy::Public` in both shells. A private address fails on the desktop too.
    For the test exception, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 66.
35. With no move and no followed URL, the move-link check reads no feed.
    For the time request in Review and on a granted write, see [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 54 to 58 and 63.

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

37. The refusal gives the condition and each hop with its URL and result. The write gives the code `bad_move_link`. Studio has no override.
38. A failed read of the index gives a notice in Review and no refusal. A read that fails at the write gives no second notice.
39. Condition 5 requires the index lookup by URL. A stale row can stop a correct move until the index operator acts.
    The refusal explains this limit. For the lookup, see [ADR 0368](0368-feed-types-and-feed-identity.md) item 18.
    A move with **Replace the File** has the typed confirmation of [ADR 0368](0368-feed-types-and-feed-identity.md) item 17.
    Thus condition 5 does not refuse its destination when the index gives the GUID of the replaced file.
    Operator choice (made by the main session on 2026-12-24, open for a reversal).

### The Two Stages

40. Stage 1 runs before file changes on a file host. It runs when Review opens and again at the start of the write.
    The destination can change after Review. Stage 1 reads the destination and uses its answer only for condition 7.
    The destination does not contain the new feed yet.
41. Stage 2 runs after the new feed XML is on the destination host. It runs before the redirect, pointer file, snapshot and new feed location.
    A move from a read-only feed or an expired temporary area also runs stage 2. These moves write no pointer.
    For two addresses that serve one stored file, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 87.
    For the public check after a folder write, see [ADR 0365](0365-file-host-connectors.md) item 20 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 45.
42. Stage 2 reads the destination. It passes when the body is an RSS feed, with the `podcast:guid` of the draft and the names of the draft. It makes a maximum of 3 reads, with 10 seconds between them, because a file host or a CDN can serve an earlier result.
43. A move writes in this sequence. See [ADR 0365](0365-file-host-connectors.md) items 16 to 20 for the pipeline and file confirmation.

    1. Uploads and copies.
    2. Feed XML on the new file host.
    3. Stage 2.
    4. Redirect or pointer file.
    5. New feed location.
    6. Confirmation of the placed files.
    7. Deletions.

### After A Refusal

44. After a refusal in stage 1, no file changes. The draft does not change.
45. After a refusal in stage 2, the feed keeps its address and location. Studio writes no pointer and does no deletion.
    The draft keeps its move. Studio confirms the uploads and copies under [ADR 0365](0365-file-host-connectors.md) items 19 and 20.
46. The collection records the feed XML that stage 2 refused as a placed file of the feed. The next write replaces a placed file when the file on the file host has the `podcast:guid` of the draft. Otherwise the write gives `FileExists`. `set_feed_host` accepts a placed file of the feed. A placed file is not a pointer file, so the user can delete it. Items 56 to 63 give a file at the feed path with no record.

    For an SFTP or S3 replacement at the same host and path, Studio restores the earlier bytes after a stage 2 refusal.
    Studio records no placed file at that path. See [ADR 0365](0365-file-host-connectors.md) item 23.
47. The core gives two repairs for one user action, through the draft and the diff. "Use the Public Address" sets the self link to the URL of the draft. "Remove the Tag" removes `itunes:new-feed-url`.

### A Return To An Earlier File Host

48. `set_feed_host` accepts a file host with a pointer file of this feed at the path. The write replaces that file when it has the `podcast:guid` of the draft. Otherwise the write gives `FileExists`. The diff says "The pointer file at the new address becomes the feed." Items 56 to 63 give a file at the feed path with no record.
49. After that write, the path is no longer a pointer file in the collection. The file host from before gets its own pointer file ([ADR 0363](0363-the-server-sign-in-and-sessions.md) item 88).
50. No v1 connector can set a redirect. A connector that adds it needs a record that gives the removal of a redirect.

### Other Writes

51. A published feed with a bad link stays readable. Studio refuses only a write, and an import or a read gives no refusal.
52. A change set applies items 28 to 50 to each feed. A refused feed keeps its draft. The other feeds can still write.
53. A granted write skips the move-link reads and refusals. It reads the hosted file and changes no link.
    This lets a live show update proceed when a link is stale or its destination gives no answer.

    The time request of item 35 can still go out. The write that records the grant is a normal write.
    See [ADR 0364](0364-connected-apps-and-grants.md) items 34 and 47.
54. A feed with no connector gets the same check when it gets a write.
55. A refusal identifies the source of its first address. The source is the tag, the self link or the move. The box says where the address came from, what is wrong and what can occur. It also says what changed on a file host and what the user can do. The self link notice and the return warning also say why they show and what the user can do.

### A Copy Of The Same Feed At The Feed Path

56. The new file host can have a file at the feed path that the collection has no record of. Then `set_feed_host` reads that file from the new file host.
    If the file host gives no answer, `set_feed_host` refuses the move with `FileExists`.
57. When the file is a feed with the `podcast:guid` of the draft, the move continues. The collection records the file as a placed file of the feed. The write then replaces it, as item 46 gives.
58. Review shows "Replaces an old copy of this feed" on the row of the feed file.

### A Different File At The Feed Path

59. When the file has a different `podcast:guid`, or it is not a feed, `set_feed_host` refuses with `FileExists`. The refusal gives the path, the file host, the title of the file when it is a feed, and its `podcast:guid` when it has one.
60. The move sheet shows this refusal with **Replace the File**. It does not show "Something went wrong."
61. **Replace the File** puts the move in the draft with a mark on that path. The core reads the file again at that time, and it stores the title, the GUID and the size of the file. Review shows the row with a warning that gives the title or the path. Nothing changes on a file host before the write.
    For a feed with a different GUID, Review shows the Stop panel and requires the typed title before the write.
    See [ADR 0368](0368-feed-types-and-feed-identity.md) items 11, 12 and 17.
62. The write replaces the file only when the file on the file host still has the GUID and the size that the core stored. Otherwise the write gives `FileExists`, and the sheet asks again.

### The Move Sheet With A Refusal

63. **Add to the Draft** is not available while the sheet shows a refusal.

### The Tag Of A Moved Feed

64. A move gives the draft an `itunes:new-feed-url` with the exact text of `FeedMove::url`.
    This includes a feed with no self link and a move from a read-only feed or an expired temporary area.
    The rules for self links and tags on a `manual` file host follow [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 10.
65. The diff shows the tag as each other change. See [ADR 0369](0369-review-and-write.md) item 5.
66. A tag that the draft had before the move gets the new value. The diff shows that change, and stage 1 then has no URL to follow.
67. Undo of a move puts back the tag of the base, or removes the tag when the base has none.
68. The pointer file names the destination with `itunes:new-feed-url`. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 87 and [ADR 0384](0384-library-and-file-operations.md) items 60 and 61.

    For a move from a `manual` file host, Studio does not write the pointer file. Review offers **Save the Pointer File**.
    It saves the earlier feed with the new address in `itunes:new-feed-url`. The user uploads it if the site can replace the earlier file.
    See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 29.
69. A feed that never moved gets no tag from items 64 to 70. A later edit keeps a tag that names the address of the feed. A copy keeps no tag (`copy_feed`).

### The Position Of The Tag

70. When Studio adds the tag, the tag goes directly after `<channel>`. A tag that the feed already has stays in its position, and a tag of the hosted file gets its hosted position ([ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 28 and 29).

### The Return Warning

71. Review shows "This is a return to an earlier address." directly below the status line at the top of its body.
    Review calls `GET /feeds/{id}/return-wait` to read the wait from the Music Index API of the workspace. The notice adds one of these texts.

    | Answer | Text |
    | --- | --- |
    | Time in the future, with the proposed send time at most 23 hours after the write | "Music Index waits until {time} before it follows this return. Studio sends the podping after that time." |
    | Time in the future, with the proposed send time more than 23 hours after the write | "Music Index waits until {time} before it follows this return. Send the podping again after that time." |
    | `null` or a time at or before the current time | "Music Index follows this return at once. Each return in one day makes the wait for the next return longer." |
    | No key, failed read or read in progress | "Music Index can wait before it follows a return, and the wait grows with each return. After the wait, send the podping again." |

    The time is local. The notice for a return that Music Index follows at once uses the plain style. Warnings for a wait or an unknown answer use the style of item 138.
72. The return warning does not stop the write. It gives no table of waits because Stophammer owns the values and a server variable can change them.
73. `FeedMove::replaces_pointer` from the core selects the warning. The UI uses that flag. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 13.

### The Index

74. Studio uses only the Music Index API of the workspace to read the wait. It reads `data.return_wait_until` from `GET /v1/feeds/{guid}`.
    The field holds Unix seconds or `null`. A community node gives `null` even when the primary node has a wait.
    An older server can omit the key. See Stophammer ADR 0083, ADR 0096 and ADR 0097.
75. If the rule of Stophammer ADR 0083 changes, items 64 to 74 change in the same commit as the code.
    When a Stophammer decision changes, examine each sheet text that depends on that decision.

### Move One Release

76. **Move This Release…** in "File hosts" on the Files page opens one sheet for the feed file and the media files.
    The sheet has the select menu "What moves" and a select menu for the file host.
    It also has the plan, the waiting time and the delete check box.
    "What moves" has "Feed and media files", "Feed file only" and "Media files only".
    It starts at "Feed and media files". The plan and the delete check box follow the selection.
    For the only move control on Files, see [ADR 0384](0384-library-and-file-operations.md) item 44.

    A move to a `manual` file host uses the upload sheet under [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 12 to 26 and 29.
77. The plan gives the feed file and the count and the size of the audio files and the images. It also gives the files that Studio must download first, and the files that do not move.
78. A file that is not in the library does not move, and the plan names it. A file that is already on the file host does not change. A Blossom host takes no feed file, so the feed file stays and the plan says so.
79. **Add to the Draft** puts the changes in the draft. Review shows them. A file host changes only at the write.

    Studio keeps the earlier `files_connector_id` with the draft before it sets the new value. Discard restores the earlier value. A write clears the kept value.
    See [ADR 0381](0381-the-start-and-the-add-pages.md) item 78.
    For a move with no host operation or feed move, see [ADR 0369](0369-review-and-write.md) item 53.

### The Old Files Of A Move

80. The check box "Delete the files on {host} when the move is complete" starts on. With the check box off, the old files stay, and Studio does not ask again. The plan counts the old copies of each media file that the move uses on the target file host. This includes a file that is there ("Already on {host}"). The sheet then shows "Old files" and the check box for these copies ([ADR 0381](0381-the-start-and-the-add-pages.md) item 78).

    A move from a `manual` file host keeps the old files. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 29 for the Review text.
    Review also says "Studio cannot change or delete them."
    For the row "Old files" with "None. No waiting time." and its exception, see [ADR 0384](0384-library-and-file-operations.md) item 90.
    For a move plan with no old copy, see [ADR 0381](0381-the-start-and-the-add-pages.md) item 78.
81. The waiting time is a select menu with 7, 30 and 90 days. It starts at 30 days.
82. A write that moves a release keeps each old copy. Studio records the old copy, its file host, the time and the waiting time.

    A file row on the release Files page has no **Move to {host}**.
    For **Move the File** next to a changed address, see [ADR 0384](0384-library-and-file-operations.md) items 129 to 133.
    For **Move to Folder…** in the file host Files sheet, see [ADR 0384](0384-library-and-file-operations.md) items 139 to 147.

    The release Files page moves one file with **Copy to {host}**, then **Use This Copy**. A pending copy also has **Use This Copy**.
    The two steps can go in one draft and one write. The earlier copy stays with **Delete**, outside "Old files to delete".
83. The Files page lists a move that waits in the section "Old files to delete" with three lines for the new files, Music Index and the days.
    The Files page reads the moves again at 20-second intervals when Music Index gives a different feed address.
    It makes a maximum of 15 interval requests. An unknown answer for a move does not cause another read.
84. A move is ready when its days are complete and Music Index does not give a different feed address. With no answer from Music Index, or with no entry for this feed, the days decide.
85. A ready move shows a notice with "Review the Deletion". This button puts a deletion for each old copy in the draft. The user reviews the diff and writes it.
86. Before the move is ready, **Delete Now…** opens a confirmation sheet. Its **Review the Deletion** button adds the deletions to the draft and opens Review.
    "Keep the Files" removes the record, and the files stay.
87. Studio deletes an old copy only through `pipeline::write_draft`, with the ID of a diff that the user approved. It never deletes by itself.
88. A write that puts a file again at the path of a recorded old copy removes that record. The refusal of a deletion of a file that a feed uses still applies ([ADR 0384](0384-library-and-file-operations.md) items 33 and 34).
89. The pointer file of a feed stays, as before.

### A Part Of A Release Moves

90. A draft can move the feed file when other files of the release stay on the old file host. The Files page then shows a notice with the count and "Move the Files Too".

### Move All Releases

91. The page of a file host has "Move All Releases…". Its sheet has the select of the file host, the waiting time and the check box.
92. The result is a change set, with one row and one diff for each feed on that file host, also a publisher feed. Only the files on that file host move. Each feed writes through `pipeline::write_draft` with the ID of its own diff ([ADR 0377](0377-recipients-wallets-and-splits.md) items 67 to 77).
93. Discard puts back the draft of each feed from before the change, and removes the host operations of the move.
94. A release that has an open change set, or that Studio cannot start, stays out of the change set, and its row gives the cause. A draft that already moves its feed file also stays out, because Discard could not put that move back.

### The First Sheet Of A Delete

95. **Delete from File Host…** is in "Retire and remove". Its eligibility follows [ADR 0369](0369-review-and-write.md) item 50.
    During an active retire, step 3 is the only way to start the delete. **Move This Release…** stays available under item 76.

    The action opens "What do you want to do?". The sheet starts with the rows. Each row has a goal and one line of text.
    Only the last row is destructive. No row has the tag "Recommended". See [ADR 0381](0381-the-start-and-the-add-pages.md) item 79 for the earlier error.
96. The first row is "Move the feed to a different file host", with "Apps and Music Index follow. Nothing is lost."
    It opens the sheet "Move This Release…" (item 76).
97. The second row is "Take the feed out of the apps", with "The file stays. You can stop this later."
    It starts the retire. Studio hides the row when the hosted file already has "Hide from apps" on.
    The core gives this fact as `hosted_hides` in the retire state (item 109).
98. The third row is "Delete the feed", with "The feed stops working in each app."
    The leftover copy line of item 103 stays below the row when applicable. The row opens "Delete the Feed" (item 113).
    The domain line of item 136 is below the rows.
99. When the sheet opens, it calls `POST /feeds/{id}/retire/state` one time.
    The third row shows only when the answer has `removal_done: true`. Before the answer, the sheet shows the first two rows.
100. For a feed that Music Index holds, the sheet omits the delete row. Item 97 still controls the retire row.
     The sheet adds no text for a held feed.

### Music Index Holds The Feed

101. A feed that Music Index holds has no delete in Studio. The user can delete its file only with the tools of the file host, outside Studio.
102. "Music Index holds the feed" means each answer that is not `removed`: `not_yet`, `held_with_other_guid`, `not_known_failed`, `not_known_no_guid` and `not_read`. When Studio cannot read Music Index, or the feed has no GUID, Studio cannot prove that Music Index does not hold it.
103. When Music Index holds the GUID at a different address, the file is a leftover copy unless item 104 applies.
     The core gives `removal_done: true`. Below the delete row, the sheet shows "Music Index reads this feed from {address}. This file is a leftover copy."
104. Item 103 does not apply if Studio moved the feed from the address at Music Index to this file.
     The file is the current feed. Music Index reads the earlier address until it follows the move (item 171).
105. The core compares the two addresses with its feed address normalization.
106. `POST /feeds/{id}/delete/draft` reads Music Index one time without a workspace lock, as the retire state route does.
     Each answer other than `removed` or a leftover copy gives HTTP 409 `index_holds_feed`.
     The UI uses `removal_done` from the core.
107. Thus two routes send a request to Music Index: the retire state and the delete draft.

### Retire

108. A retire sets "Hide from apps" in the draft. The user reviews and writes it.
     The write sends a podping under item 188. On a `manual` file host, the user uploads the hide update.
     See [ADR 0373](0373-editor-pages-and-fields.md) items 31 to 33 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 30.
109. The Retire block shows when `ask` is different from `no` and the feed has no done delete.
     The page shows three steps. Each button is on its step, at the right. The block has no separate button row.
     The retire state reads the last written copy through `pipeline::written_copy` to get the hosted hide state.
     This also applies when the feed has no release folder.

     - Step 1 is "The feed asks to be removed". When `ask` is `draft_only`, it says "Not written yet." and has no done mark.
       **Stop Retiring** comes first. **Review** is last and is primary. It opens Review as the top bar does.
     - When `ask` is `written`, step 1 has the done mark. It says "Written at {time}, with a podping." when the hub accepts the podping.
       It says "Written at {time}." while the podping waits or when it did not go out. With no time, it says "Written."

       The core records `hide_written_at` at the write that sets "Hide from apps" and clears it at the write that clears the switch.
       The core gives that time and `hide_podping`. Later writes that keep the switch keep the time.
     - Step 2 is "Music Index removes the entry". Before step 1 completes, it says "Waits for step 1."
       After the write, it shows the check information and **Check Again** (item 187).
     - Step 3 is "Delete the feed" (item 112).

     No step shows a done mark before an app can know about the change. The UI uses the state from the core.
110. The head row of the Retire block shows "Retire" and one state line. The UI uses the first applicable entry below.

     1. `ask` is `written_cleared`: "Review and write to stop."
     2. `ask` is `draft_only`: "Review and write to start."
     3. `removal_done` is true: "Ready to delete the file".
     4. Other states: "Waiting for Music Index".
111. **Stop Retiring** shows only when `ask` is `draft_only` or `written`. It clears the switch in the draft.
     The user reviews and writes the draft. Item 123 applies after a done delete.
112. Step 3 says "Wait until Music Index removes the entry." and has no button until `removal_done` is true.
     It then has **Delete the Feed**, which opens the sheet of item 113.

     On a `manual` file host, the step gives the selected addresses.
     It excludes a file that a different feed uses and a pointer file.
     The step says "Delete these files by hand on {host}."
     Studio reads each address after **I Deleted These Files**. A file that still answers keeps its row.
     Studio does not say that it deleted a file. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 30.

### The Delete

113. The final sheet "Delete the Feed" names the file host and path. The domain line of item 136 is below these three points.

     - "✓ Music Index does not hold this feed"
     - "✓ Studio keeps a copy of the feed"
     - "↺ You can put the file back later with **Put the File Back** on this feed"

     The confirmation button stays off until the user types the exact feed title. A feed with no title uses its file name.
     The button is **Delete the Feed**, or **I Deleted These Files** on a `manual` file host.
     Review uses the file operation label in item 118.
114. The check box "Also delete the audio and image files" starts off. The fold "Show the files ({n})" lists each candidate below it.
     Each file has a check box, its type and its size. The fold has **Select All** and **Deselect All**.
     The main check box is on for all files, off for no files and mixed for some files.

     The sheet counts the files that stay. The list below gives each file and its reason.
     A file that a different feed uses and a pointer file stay.

     The core gives the candidates, type, size and reasons. `POST /feeds/{id}/delete/draft` takes the selected file IDs in `files`.
     An invalid ID gives HTTP 400. `with_files: true` with no `files` selects all candidates for an older client.

     A selection change reads the delete draft again. The core refuses a file that must stay. Review names only the selected files.
115. The feed delete uses `pipeline::write_draft` and the ID of an approved diff.
     The pipeline reads the live file, stops on a version conflict and keeps a snapshot before the delete.
     See [ADR 0369](0369-review-and-write.md) items 2 to 4.
116. The core refuses the delete of a pointer file of a move. A publisher feed in the collection that links to this feed gets a line in the sheet.
117. After the delete, the feed stays in the collection as read-only, with its last copy. A write to the same address brings the file back. The text says that a different address does not give the entry back.

### The Review Of A Delete

118. When the diff has an operation with `deletes_feed_file`, the write button of the review is destructive. Its label gives the count of the delete operations: **Delete the Feed File** for one, and **Delete N Files** for more than one. During the write, the button shows the usual progress label.
119. The destructive write button is the first button of the footer, at its left edge (musicindex ADR 0064 R-ACT-8 to R-ACT-12).
120. In a delete review, **Discard the Draft** becomes **Cancel the Delete**, in the normal style, at the right edge. It does the same action. A delete draft holds no edit, so this button removes no work of the user. The footer thus has one destructive button.
121. A review with no delete keeps its footer. The count and the marker come from the diff of the core. The UI adds no rule about which file is the feed file.

### A Feed With A Done Delete

122. `retire_facts` gives `Written` for a feed with a done delete and a draft that hides the feed. The snapshot is the last write.
     The UI keeps no copy of this rule. Item 170 identifies the open point about the step text.
123. A feed with a done delete hides the Retire block and **Stop Retiring**, even when its draft hides the feed.
     The notice of item 124 gives its action. "Retire and remove" shows the domain line for a done delete (item 140).
     For the host notice and remote records of a deleted or restored feed, see [ADR 0381](0381-the-start-and-the-add-pages.md) item 80.
124. A notice below the page head shows on each tab of a feed with a done delete.
     It says "The feed file of this release is deleted from its file host." Its only action is **Put the File Back** (items 127 to 129).
     **Check Again** is absent because there is no step to show the result.
125. A feed with a done delete does not show the select menu "Link to an artist or label page" and **Link to This Page**. The rows of the linked pages stay. The API gives the done delete on the feed row, so that the section does not need the retire state.
126. A different read-only feed (items 15 to 27) keeps these controls. Item 125 applies only to a done delete.

### Put The File Back

127. The notice of item 124 is the only place for **Put the File Back**. It also shows for a feed that is visible.
128. **Put the File Back** calls `POST /feeds/{id}/delete/restore`, shows the returned draft and opens Review.
     The user writes the draft under [ADR 0369](0369-review-and-write.md) items 1 to 4. A discard returns to the state after the delete.
129. The file comes back as it was at the delete. The switch "Hide from apps" keeps its value from that file.
     The UI uses the returned draft. A route error, such as a file already at the path, shows by **Put the File Back** in the notice.

### A Write Of Only Deletions

130. When each operation of the diff is a deletion, and the feed file does not change and does not move, the write button is destructive. Its label is **Delete 1 File** or **Delete N Files**, with the count of the delete operations.
131. The destructive write button is the first button of the footer (musicindex ADR 0064 R-ACT-8 to R-ACT-12). **Discard the Draft** then has the normal style, at the right edge. The footer thus has one destructive button.
132. A refused deletion ([ADR 0384](0384-library-and-file-operations.md) items 33 and 34) does not count. A diff with only refused deletions has no write.
133. A write that changes the feed and also deletes a file keeps **Write to the File Host**. Items 118 to 120 do not change.
134. A write of only deletions (item 130) sends no podping. The feed file does not change, so an index has nothing new to read. `plan_announcements` (`crates/core/src/pipeline.rs`) plans no announcement and gives the skip cause `feed_unchanged`.
135. The review footer shows the line "No podping: this write does not change the feed." in the position of the check box ([ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 19). The UI shows the cause from the core and adds no rule about the operations.

### The Domain Line

136. The domain line is one warning with these words: "Keep the domain {host}. If it expires, its new owner can take over this feed and its payments." `{host}` is the host of the public address of the feed.
137. For a feed with a done delete, the words are: "Keep the domain {host}. If it expires, its new owner can publish a feed with the same GUID and collect the payments that apps still send to it." The user has no feed at the address then, so the words of item 136 do not give the danger.
138. The domain line uses the warning style. The title of each warning notice starts with the triangle icon (`alert`).
     The icon and title use the Warning color.
     The icon shape and title show the status. The notice keeps its fill and has no border.
     See musicindex ADR 0068 R-STATUS-1 and R-ELEVATION-1.
139. The core gives the host as `address_host` on the feed row of the API. The UI does not get a host from an address. A feed with no public address, or with a placeholder address, has no `address_host`, and the line does not show.
140. The domain line shows in the first delete sheet, the final delete sheet, "Retire and remove" and the move sheet.
     In Settings it comes before the retire or remove controls. After a done delete it uses the text of item 137.
     "Move This Release…" shows it below the plan when `plan.feed.moves` is true. It uses the host of the address before the move.

### The Media Host After A Follow

141. **Follow the Move** and **Use This File Host** can give the feed a connected file host. Then Studio also examines the media addresses of the feed that it read. When one connected file host gives each media address, the release files host becomes that file host.
     After a follow, the "Media files" row on the Files tab names the file host that holds the media files.
142. When no connected file host gives each media address, the release files host does not change.
143. Items 141 and 142 change only the collection. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 14 to 19.

### Send The Podping Again

144. A waiting podping has no send action. A sent podping in the write notice has no resend action while the notice waits for Music Index.
     The confirmation has no podping line or resend action. See [ADR 0375](0375-undo-and-changed-fields.md) item 44.
145. In the write notice, a failed line gives **Send the Podping Again**. A sent line gives it only in the no-reply state.
     A line for a podping that did not go out gives **Send the Podping**. Item 147 gives the location of these actions.
146. In the move notice, a failed line gives **Send the Podping Again**. A sent line gives it only after 5 minutes (`WRITE_NOTICE_AGE`) from the time of the podping.
     The notice updates when this wait ends. A podping that did not go out gives **Send the Podping**.
     A feed with no public address has no send action. A sent state means that the hub accepted the podping.
147. The move notice puts the send button at the right of its podping line. The address becomes shorter to keep the button on the same row.
     At 760 px or less, a line with the button omits the address. A sent line with the button also omits the tag time.

     A failed line wraps to show the full error. The line keeps its height when the action comes or goes.
     For the write notice menu and fixed height, see [ADR 0376](0376-shell-navigation-and-page-fit.md) items 135 and 136 and [ADR 0375](0375-undo-and-changed-fields.md) item 45.

### Empty Folders On A File Host

148. After Studio deletes a file from a file host with folders, it removes each folder that the delete left empty. It starts at the folder of the file and goes up.
149. Studio never removes a folder that holds a file or a folder. Studio never removes the root folder of the file host.
150. The SFTP connector and the local connector remove an empty folder. A connector with no folders (S3, Blossom and nsite) does nothing.
151. A failure to remove a folder does not stop the delete and gives no error to the user. The core logs it.

### Invariants

152. A move does not remove a file from the file host from before until the new feed is written and the new URLs are reachable.
153. A move keeps the feed and item GUIDs, also for a read-only feed.
     The placeholder GUID exception follows [ADR 0381](0381-the-start-and-the-add-pages.md) item 19 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 9.
154. Studio does not select silently between two different addresses for one feed.
155. An inferred folder address does not replace an address that the user typed.
156. The write of a draft with no file host does not occur.
157. For the approved diff and the exception for a feed grant, see [ADR 0365](0365-file-host-connectors.md) items 11 to 17 and [ADR 0364](0364-connected-apps-and-grants.md) item 48.
158. No pointer file and no redirect occurs before the destination passes stage 2.
159. A refusal in stage 1 changes no file on a file host.
160. Each repair goes through the draft and the diff. See [ADR 0369](0369-review-and-write.md) items 1 to 3.
161. The core applies the feed rules in items 28 to 75. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 13.
162. After a move, the new feed names its own URL in `itunes:new-feed-url`. Item 64 gives the exception for a `manual` file host.
163. The pointer file names the destination.
164. A warning never stops a write.
165. For a retire or delete, the only Music Index reads are the ones in items 99, 106 and 187.
166. A text about Podcast Index states only what the sources show.

### Rules With Open Points

167. The shell of the self-hosted file host (item 2) remains an open point.
168. No v1 connector can set a redirect. This includes the local folder connector. See item 50.
169. For the review of the kept value in item 79, see [ADR 0381](0381-the-start-and-the-add-pages.md) item 78.
170. The core result in item 122 stays in force. The page hides the Retire block after a done delete (item 123).
     The operator must decide if item 122 keeps the statement that the snapshot is the last write.
     The decision also applies to the step 1 text "Hide from apps is on in the last write."

### The Notice After A Move

171. The core gives the source address and time of the last written move in this collection, with its podping state from the queue.
     When Music Index gives that source address, the feed page uses a plain information notice.
     It starts with "You moved this feed at {time}. Music Index reads the new address after it gets the podping."
     The time is local. The move notice replaces the usual write notice and the notice of a different address.

     It goes when Music Index gives the new address or the check gives no different address.
     For a different address that is not the source of the last written move, see [ADR 0370](0370-changes-from-outside-and-merges.md) items 10 and 11.
     That notice ends with "A different collection or a different tool can hold this feed."

172. The move notice has one podping line for the address in item 24. The status tag comes before the address.
     The tag says "Waiting" with the send time, "Sent" with the finish time, "Failed" with the finish time or "Not sent".
     A failed line also shows the error. The tag shows the hour and minute on the same day and a short date and time on a different day.

     The waiting tag is orange with a turning ring. The sent tag uses the green Success color and a check.
     The failed tag has the danger color. The tag text gives the status. The ring stops with Reduce Motion.
     See musicindex ADR 0068 R-STATUS-1 and musicindex ADR 0026 R-LOADING-1.

173. A waiting line reloads its state some seconds after the send time. **Read Again** also reloads the move notice.
     In the editor, **Refresh** reloads the move notice. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 26.
     The notice can then show "Sent" without a new page load.

174. A send action in the move notice queues one announcement of the address in its line, without a feed write.
     The action uses `POST /feeds/{id}/announcements`. The user's selection approves the announcement.
     A send without a public address gives HTTP 422 `no_public_address`.

     For the queue wait and retries, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 27 to 35.
     The write notice can also send an announcement under items 144 to 147. These notices are the only places for a send action without a write.

175. The write of a return reads the wait again. A future wait gives a proposed send time of `return_wait_until` plus 30 seconds.
     Studio uses that time if it is at most 23 hours after the write. The move notice shows the adjusted send time.

     For a wait beyond that limit, Studio keeps the usual send time because of the queue's age limit. Item 71 gives the Review text.
     A return during a wait is complete only when Music Index reads the destination after the wait.
     The wait stays out of the diff ID. A change to the wait leaves the diff current.
     See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 28 and 32.

### A Copy And Its Files

176. The copy form shows "Bring the {n} audio files and the cover to my file host" when the new release has a file host and the source has enclosures or images.
     The check box starts selected. The line below names the file host. It gives the total size when each enclosure gives a `length`.
     See [ADR 0381](0381-the-start-and-the-add-pages.md) items 60 and 61 for the identity of the copy.

177. With the check box selected, Studio downloads each file to the release folder of the library after it makes the feed.
     The names of the files follow [ADR 0381](0381-the-start-and-the-add-pages.md) items 60 and 61.
     After the downloads, Studio puts the file operations and the new addresses in the draft.
     Review shows each new address. The first write puts the downloaded files on the destination host before it writes the feed.

178. A file that does not download keeps its source address. The Files page names it, and the user can drop the file there.
     With the check box cleared, the copy keeps the source addresses. The source feed and its hosted files stay in place.

179. The core finds these values that point to the source host.

     - An OP3 prefix with the GUID of the source feed. See [ADR 0372](0372-artwork-and-file-fields.md) items 57 to 62.
     - A website whose host name equals the host name of the source feed address.
     - A recipient with the same address and `customKey` in each track and a different `customValue` in each track.
       A recipient with one `customValue` across the tracks does not match this pattern.
     - A recipient with an address of the form `name@domain` when the domain is the source host name or a parent domain.
       The domain needs one or more dots. The address `wavlake@wavlake.com` matches `feeds.wavlake.com`.
       A recipient that matches both rules appears once. A shared domain can also match a recipient that the user wants to keep.

180. The copy puts the new feed GUID in each OP3 prefix. The form says "Play counter: OP3 counts the plays of the new release."

181. The form shows "{n} values point to {host}" with a selected check box for each website and recipient that it found.
     With one value, the heading is "1 value points to {host}". The source host name omits `www.`.

     The label starts with "Leave out …". The fee row says "Leave out the fee" and gives its name, split and address.
     The website address uses `breakableText` so that it wraps without going under the check box.
     For the hint when the copy has no payment recipient, see [ADR 0381](0381-the-start-and-the-add-pages.md) items 59 and 60.

182. The UI sends only the selection. The core leaves out the selected values when it makes the copy and keeps the other recipient splits.
     Review shows a kept value as it shows each other copied value.

### Review Of A Catalog Change Or A Generator Replacement

183. For the changed parts of "What changes", the names and before-and-after lines, see [ADR 0383](0383-catalog-and-overview.md) items 97 and 153.
     For the line "After:" and for the place lines that keep their music words, see items 87 and 97 of that ADR.

184. When the diff replaces a generator that does not name Studio, Review shows one information notice above the changes of that feed.
     The notice text is "Studio replaces the generator "{old text}". Copy it into the description if you want to keep the credit."

     The core identifies the generator and gives its old text with the diff. Review keeps the "Generator" change line.
     See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 47, 53 and 67 and [ADR 0370](0370-changes-from-outside-and-merges.md) items 27 to 29.

### Retire And Remove In Settings

185. The "Feed facts" fold contains only feed facts. "Feed address" is its first row at each width.
     It also contains the address source, new feed address, feed GUID, file, version and announcement.
     See [ADR 0373](0373-editor-pages-and-fields.md) item 29.

     "Feed" is the last section of the feed page. "Retire and remove" is the last section of the Settings page.
     This applies to a release, a podcast, a publisher page and a playlist.
     In `pages.js`, the section uses tier `limits`, after "License". The Delete section of a person uses the same tier.

     The section starts with the domain line, followed by the Retire block or **Delete from File Host…** when applicable.
     It ends with **Remove from Collection** or **Discard the {Type}…** under [ADR 0369](0369-review-and-write.md) item 50.
     A destructive button is first in its row. See musicindex ADR 0064 R-ACT-8 to R-ACT-12 and musicindex ADR 0085 R-CONFIRM-1.

186. The **⋯** menu of a Catalog row starts with **Open**. Then it shows the page actions in [ADR 0383](0383-catalog-and-overview.md) item 86 in their sequence.
     After a separator, the last item is **Retire or Remove…** in the destructive style.
     The item opens Settings, scrolls to "Retire and remove" and puts the focus on its heading.
     The user sees the choices and the domain line before starting either operation.

187. For the retire status, Studio reads `GET /v1/feeds/{guid}` when the page opens and when the user selects **Check Again**.
     After the hide write, Studio also reads the retire state every 30 seconds while the page is open.
     These reads stop when `removal_done` is true or 10 minutes after `hide_written_at`. There are at most 20 interval requests.
     Opening the page again uses the same write time.

     During the window, step 2 says "Music Index reads the feed after the podping. Studio checks again by itself for 10 minutes."
     After the window, it says "Music Index reads the feed after the podping."
     Step 2 keeps the last check answer. It shows "Checked at {time}" with **Check Again**, then "Studio cannot check Podcast Index."
     The UI records the local time when it receives the answer. It uses that time in "Checked at {time}".

     It shows no countdown. A failed automatic check keeps the last answer and its time without an error notice.
     A failed **Check Again** shows an error.

### Writes Of Hidden Feeds

188. Review says "This feed is hidden. Music Index and the apps do not list it." for a hidden feed.
     The outside check of a hidden feed sends no request to Music Index.
     The write starts no notice polling and shows no write notice. Item 187 gives the separate retire checks.
     It sends a podping only when the write hides a previously visible feed, so that Music Index reads the block.
     The first write of a new hidden feed sends no podping.

     A stored write gives no notice if the feed is now hidden. An earlier write notice goes away when the feed becomes hidden.
     A write that clears "Hide from apps" sends a podping and shows the usual notice under [ADR 0388](0388-feed-check.md) item 25.
     For the switch, see [ADR 0373](0373-editor-pages-and-fields.md) items 31 to 33.

### The Library After Removal From The Collection

189. When Studio clears or replaces the removal record without an undo, the core deletes the release folder from the library.
     Undo of the removal keeps the folder.
     A removal with no undo deletes the folder at removal. For when the record ends, see [ADR 0375](0375-undo-and-changed-fields.md) items 12 to 20.
     If a feed in the collection still uses a file in that folder, the core keeps the file and deletes only the other files.

190. Studio gives one offer to delete library folders that no feed in the collection uses.
     The **Data** tab of Studio Settings shows "{n} folders in the library belong to no feed." with **Delete Them…**.
     The sheet lists each folder and its size. **Delete the Folders** deletes the listed folders. **Not Now** closes the sheet and keeps the line.

     A delete or **Dismiss** removes the line. Studio does not show it again.
     For a server that holds no assets, see [ADR 0376](0376-shell-navigation-and-page-fit.md) item 72.

191. A delete of library files in items 189 and 190 changes only the library on this computer or server. It changes no file on a file host.
     Studio cannot restore a deleted library folder.

## Rejected Options

- Hosting files in Studio makes Studio a file host.
- A self link ahead of the address where Studio read the feed can select a stale address. The read address alone cannot cover an unread feed.
- Silent address selection can send an announcement to the wrong address without a warning.
- Disabled fields on read-only feeds prevent draft edits. Offering only one write choice can strand a draft or force an unnecessary change of address.
- A check only before the write cannot verify the new feed. A check after the pointer can leave a bad link on the old host.
- Refusing each different self link can block a correct feed behind a `301`. An override can let a bad move proceed.
- Deleting the new file after stage 2 fails removes a file that a retry can use. The diff did not show that deletion.
- Refusing every occupied path blocks a valid move. Replacing any file without confirmation can replace another release.
- A self-naming tag on every new feed has no purpose. A tag only on returns leaves other moves without one.
- Refusing a return turns a temporary index wait into a write block. A local count or a wait table can give the wrong time.
- A Warning border makes color the only status cue and adds a border to the notice layer.
- Two podpings can cause a duplicate entry. Hiding the move notice until the index follows can hide a failed send.
- A move notice without retry can leave the index waiting for its next scheduled read.
- Deleting old copies at the first write or on a timer can break an app that still uses them and skips Review of the delete.
- Using "Retire" as a goal in the first sheet makes the user learn a new term.
- A check box in place of the typed title is too easy to select by mistake.
- Removing the feed from the collection after a hosted delete removes the copy that Studio can put back.
- Treating a failed index read as removal can permit an unsafe delete. Removing all delete actions also blocks a safe delete.
- A delete check only in the UI leaves the API open to an invalid request.
- A destructive **Write to the File Host** label does not say what the write deletes.
- Dimmed controls after a delete are hard to read. **Check Again** in the deleted notice has no step to show the result.
- Separate Retire buttons are far from their steps. A head line that only counts steps gives no action.
- A second delete action during a retire gives two paths to the same operation.
- A countdown gives a time for individual checks where step 2 explains the full check window.
- A Podcast Index key adds a dependency for a check that step 2 limits to Music Index.
- Per-file Undo in the final delete sheet cannot replace the file list that the user needs before confirming.
- Opening a delete sheet directly from the Catalog menu skips the domain warning and the other choices.
- Keeping "Retire and remove" on the feed page leaves a long page.
- Removing empty folders only after a leftover-copy delete leaves the same empty folders after other deletes.
- Changing every source host value without a choice can remove a value the user wants to keep.
- Showing the source-host fee for the first time on Payments makes the user find it after the copy.
- An explanation of `www.` without a read cannot establish that the addresses give the same file.
- Keeping a different tool's generator after a write names the wrong writer.
- Skipping the podping that hides the feed can leave the earlier version in Music Index.
- Keeping the library folders after removal leaves files on disk after the feed is gone.

## Open Points

- Which shells run the optional self-hosted file host? A separate program is also an open option.
- Which file host types can redirect an earlier feed URL?
- The operator can review when Studio sets `files_connector_id`. [ADR 0381](0381-the-start-and-the-add-pages.md) item 78.
- Item 170 leaves two statements open in item 122. The statements are about the snapshot as the last write and the text of step 1. Item 123 hides that step.
- Item 36 condition 5 still needs integration with the index lookup. The lookup is `MusicIndex::feeds_by_url`. The check in `crates/core/src/move_link.rs` does not call it.
- The move-link check still needs a test with a local web server that serves the chain. The scripted core reader covers the cases in the current test file.
- The `www.` address check needs a local web server test with equal and different files at the two addresses.
- The open operator checks are listed below.

## How This Decision Is Checked

### Tests

- `crates/core/tests/move_link.rs` checks chain limits, refusals and their effects on files. The scripted reader checks retries, repairs and the pointer after stage 2. The tests also check returns, replacement at an occupied path, the move tag and undo.
- `crates/api/src/tests.rs` checks a read-only draft, moving it and keeping it after a folder match. `crates/api/ui-tests/shell.test.mjs` checks which read-only types open in the editor.
- `crates/core/tests/pipeline.rs` checks write refusal without a file host and conflict after a connector match. It checks that a read-only move keeps the feed and item GUIDs. It also checks that a granted write skips a bad move link that stops a subsequent user write.
- `crates/core/src/address.rs` checks address priority, differences and folder address inference. `crates/core/src/outside.rs` checks the four folder comparison results. `crates/api/src/tests.rs` checks the file host card after recorded agreement and when the addresses differ by more than `www.`.
- `crates/core/src/outside.rs` checks the media file host after a follow. It covers a host that serves each media address and an address with no connected host. `crates/api/ui-tests/feedfacts.test.mjs` checks when the Files page shows the new address.
- `crates/api/ui-tests/movelink.test.mjs` checks refusal and repair text, the self-link notice and the return warning. `crates/api/src/tests/feed_retire.rs` checks the return-wait route. `crates/api/src/tests.rs` checks the adjusted send time, the send horizon and the unchanged diff ID.
- `crates/core/src/musicindex.rs` checks a future time, `null`, a missing key, a read error and a time equal to the current time.
- `crates/api/src/tests.rs` checks the old address in the last move, its one podping line and a resend to that address. `crates/api/ui-tests/outsidecheck.test.mjs` checks the podping tags, times and actions. `crates/api/ui-tests/narrow-root.test.mjs` checks that only the write notice moves the actions into a menu.
- `crates/api/src/tests.rs` checks that a send with no public address gives HTTP 422 `no_public_address` and sends no request to the hub.
- `crates/api/ui-tests/releasemove.test.mjs` checks the "What moves" options, **Replace the File** and the disabled **Add to the Draft** button. It checks when the Files page reads the moves again and when it stops.
- `crates/core/tests/placeholder_guid.rs` checks manual self links, pointer export, shared-file exclusion and selected deletion addresses. `crates/api/src/tests.rs` checks the verified new address, its announcement, the hide upload and repeated deletion checks.
- `crates/api/src/tests.rs` checks the copy preview, the download and the destination files after the first write. `crates/api/ui-tests/copyvalues.test.mjs` checks the copy labels and the default fee selection. `crates/core/tests/pipeline.rs` checks OP3 replacement and removal of selected source host values.
- `crates/core/src/review.rs` checks that the diff names a replaced generator from a different tool and omits a replaced Studio generator. `crates/api/ui-tests/movepages.test.mjs` checks the changed place lines, row-menu order and the Settings target and focus.
- `crates/api/src/tests.rs` checks the changed parts and the names before and after in `catalog_changes`.
- `crates/core/tests/feed_retire.rs` checks the leftover copy and move-source exception. `crates/api/src/tests/feed_retire.rs` checks the index reads, refusal, hide-write facts and file selection. `crates/core/tests/feed_delete.rs` checks the approved diff, snapshot, file conflict, shared files, pointer protection and restore.
- `crates/api/ui-tests/feeddelete.test.mjs` checks the choice rows, retire steps, check window, file selections, exact title, delete Review, domain warning and restore notice. `crates/api/ui-tests/pages.test.mjs` checks the last section of the feed page and of Settings.
- `crates/core/tests/pipeline.rs` checks the single address for a move, the no-earlier-address plan, announcements of hidden feeds and the diff for a write of only deletions. `crates/api/ui-tests/outsidecheck.test.mjs` checks that a hidden feed gives no write notice and no polling.
- `crates/api/src/tests.rs` checks that the outside check of a hidden feed sends no request to Music Index.
- `crates/core/src/library.rs` checks folder removal with and without undo, shared files and unused folder sizes. Tests in `crates/core/src/connector/local.rs` and `crates/core/src/connector/sftp.rs` check empty-folder removal and root protection.

### Visual Checks

- Check the read-only album cover, tracks and eyebrow. Check Review with the two write choices and the warning about the file at the earlier address.
- Check the move-link refusal with its hops and the unchanged self-link notice at 1280 px and 390 px with touch. Check the move sheet with **Replace the File** and the corresponding Review rows at both widths.
- Examine Review for a return with a wait, a return with no wait, and a return with no answer. Use Light and Dark at 1280 px. Examine the return notice at 390 px with touch. The notice sits directly below the status line.
- Examine the triangle and Warning title for a wait and an unknown answer. Examine the plain notice for a return with no wait. Each notice has no border. Review shows the return notice only for a return.
- Examine the one-line move notice at 1280 px in Light. Examine each podping state and its actions at 1280 px and 390 px in Light and Dark. The waiting and no-reply write notices keep the same height at each width.
- At 1280 px and 390 px, examine the copy form with a source fee and a long website address. Use the same widths for Catalog Review, a Catalog sheet and the replaced generator notice. Examine the file host card for a `www.` difference at each width.
- Examine the first delete sheet for a held feed, a feed with three available rows and a hidden feed. Examine each delete sheet and the retire page at 390 px with touch.
- Check the Retire block before the write, in the 10-minute window, after the window and when ready to delete. Check that each button is on its step. During retirement, **Delete from File Host…** is absent. While Music Index holds the feed, step 3 has no delete button.
- Check the draft that stops retirement. With `written_cleared`, step 1 has no button.
- Check "Feed facts" with the fold open. Check the end of Settings and the Catalog row menu. Check the final delete sheet with mixed file selections.
- Check Review with audio and image deletions at 1280 px in Light and 390 px in Dark. **Delete N Files** is red and first. **Cancel the Delete** is at the right edge.
- Check the notice and restore action on a deleted feed and the domain warning in Settings. After deletion, **Stop Retiring** and **Link to This Page** are absent. Check Review and the feed page of a hidden feed. Check the unused library folders line and sheet in Data.
- Use 1280 px and 390 px in Light and Dark for the copy form, delete and retire screens, Catalog menu, hidden feed and library cleanup. Check sheet fit at 390 px and 761 px.

### Human Checks

- Follow a real move with **Follow the Move** and **Use This File Host**. Check the feed address and **Media files**. Use **Move It Back…** and examine the waiting move the next day.
- After each move and return, use a second podcast app to read the new address and play the feed. See check D4 in the [operator human checks](../runbooks/operator-human-checks.md).
- Retire a release on a real file host. Examine the Retire block before the write, during the 10-minute window and after it.
- Delete a test file on a real SFTP host. Confirm that the empty folder goes.
- Check the write notice menu on an iPhone after deployment. See the [operator human checks](../runbooks/operator-human-checks.md), Server item 8.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0184 | 1: 8 · 2: 8 · 3: 171 · 4: 171 · 5: 172 · 6: 24, 172 · 7: 144, 146 · 8: 171 · 9: 171 · 10: 174 · 11: 146 · Consequences: 171, 174. |
| ADR 0189 | 1: 24 · 2: 24 · 3: 172 · 4: 174 · 5: 24 · 6: 173 · 7: 172 · Consequences: 24. |
| ADR 0190 | 1: 71, 74 · 2: 71 · 3: 71 · 4: 71 · 5: 72 · 6: 175 · 7: 71, 175 · 8: 175 · API details and consequences: 74, 175. |
| ADR 0191 | 1: 138 · 2: 71, 138 · 3: 71, 138 · 4: 144, 145, 146, 147, 174 · 5: 144, 146 · 6: 71 · Consequences: 71, 138, 146. |
| ADR 0291 | 1: 176 · 2: 177 · 3: 177 · 4: 178 · 5: 178 · 6: 178 · 7: 179 · 8: 180 · 9: 181 · 10: 182 · 11: 182 · 12: 183 · 13: 183 · 14: 183 · 15: 183 · 16: 184 · 17: 184 · 18: 184 · 19: 12 · 20: 12 · 21: 12 · 22: 12 · Open question: 183. |
| ADR 0299 | 1 to 170 keep their numbers · 71: 71, 138 · 74: 74, 175 · 98: 98, 113 · 109: 109, 110, 112, 187 · 110: 110, 140, 187 · 112: 112, 114 · 114: 114, 116 · 140: 140, 185 · 146: 146, 147 · 165: 165, 187 · Consequences: 2, 4, 36, 42, 46, 56, 64, 68, 75, 81, 84, 85, 95, 102, 106, 118, 124, 125, 127, 130, 134, 141, 146, 149, 175 · Open points: 167 to 170. |
| ADR 0300 | 1: 96 · 2: 97 · 3: 98 · 4: 98, 112, 113, 118 · 5: 185 · 6: 185 · 7: 185 · 8: 140 · 9: 185 · 10: 109, 110 · 11: 109 · 12: 109 · 13: 110 · 14: 187 · 15: 165, 187 · 16: 187 · 17: 187 · 18: 114 · 19: 114 · 20: 114, 116 · 21: 112, 114 · 22: 114 · 23: 113 · 24: 170 · 25: 101, 102, 106 · Invariants and consequences: 97, 109, 114, 187. |
| ADR 0346 | 1: 179 · 2: 179 · 3: 181 · 4: 188 · 5: 188 · 6: 108, 188 · 7: 188 · 8: 188 · 9: 189 · 10: 189 · 11: 190 · 12: 191 · Consequences: 179, 181, 189, 191. |
| ADR 0349 | 1: 185 · 2: 185 · 3: 185 · 4: 186 · 5: 186 · 6: 186 · 7: 186 · Consequences: 185, 186. |
