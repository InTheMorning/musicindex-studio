> Archived: superseded by [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) on 2026-12-23. ADR 0366 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0293: A File Host For An Upload By Hand

- Status: Superseded by ADR 0366
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, in the conversation. The operator asked for a wizard for a manual upload to a site such as Bandzoogle. The operator selected the recommended drawing of four questions: the place of the upload, the feed GUID, the form of the wizard and a new feed address.
- Amended: 2026-12-03 by the operator, items 31 and 32. The tutorial walk found a loop: on a site that gives a new address at each upload, each upload put a new `feedUrl` into the other feed of a link. The operator selected the recommended drawing: a link has only the `feedGuid` while the check box of item 1 is off.
- Technical choices: each item that the four drawings do not give is a choice of the main session. An independent review of the first draft found 13 gaps, and this text closes them.
- Changes: [ADR 0006](0006-connectors-and-the-v1-set.md). The set of connectors gets the kind `manual` (items 1 to 5).
- Changes: [ADR 0008](0008-feed-types-and-feed-identity.md) item 2, [ADR 0255](0255-publisher-feeds-announcements-and-show-grants.md) item 2 and [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) item 8. A new feed on a `manual` file host gets a random GUID (items 6 to 8).
- Changes: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) items 3 and 4 and [ADR 0015](0015-connector-interface-and-write-pipeline.md) items 8 and 9. For a `manual` file host, the check of the live file and the snapshot occur before the save of the feed file (items 15 and 16).
- Changes: [ADR 0287](../../adr/0287-library-and-file-operations.md) item 59 and [ADR 0283](0283-feed-moves-and-retirement.md) items 64 and 162. A feed on a `manual` file host has no self link and no tag that names its own address, except when its file host keeps an address on a replace (items 9 to 11).
- Changes: [ADR 0255](0255-publisher-feeds-announcements-and-show-grants.md) items 5, 12 and 22. A link can join a feed on a `manual` file host. A link has no `feedUrl` while the site does not keep an address on a replace, and no `feedUrl` until the address is known. A first upload announces the address that Studio verified (items 29 to 32 and 27).
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 19 and 25, [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) items 6 and 12, [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 22, 23 and 108 to 116, [ADR 0287](../../adr/0287-library-and-file-operations.md) items 69 to 78, [ADR 0291](../../adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md), [ADR 0297](../../adr/0297-find-on-music-index-in-an-add-form.md) item 11, ADR 0105 and ADR 0124 (the save of a file to the computer).
- Source: the Sara Jade tutorial of 2026-12-02 and the operator request of 2026-12-03.
- Bar: crosses modules (connectors, the write pipeline, feed identity, links, the outside check and the UI). It is difficult to change later, because a GUID of a written feed does not change.
- Changed by: [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 5 to 9 and 14 to 21, on 2026-12-21. It restates the change of the archived [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 5 to 9 and 14 to 21 of 2026-12-13. Items 1 and 5: the type is "Upload it yourself", with the answer "No, it renames them". Item 4: the write button is **Upload It Yourself…**. Items 14 to 18: one sheet takes all the files of step 1 at the same time.

## Context

An artist can keep the website and the music on a site builder such as Bandzoogle. Bandzoogle has no API and no FTP access. Its help pages point to the File Manager of the account, and they say that Bandzoogle does not replace a podcast host. Each upload gets an address that the site makes, for example `https://sarajademusic.com/files/1449863/under-the-ice-single-1.xml` and `https://sarajademusic.com/tracks/direct/1549661489/5101427.flac` for "Under the Ice". Studio cannot know such an address before the upload.

MSP 2.0 made "Under the Ice" with a random GUID (`c75ecbc8-b61c-42f9-a178-5cb4f3419171`, version 4). The UUIDv5 of the feed address is a different value.

Bandzoogle does not document whether a replaced file keeps its address. The "-1" in the feed address of "Under the Ice" can come from a second upload of the same name. That is an inference.

The write pipeline of Studio writes with a conditional write, keeps a snapshot first, uploads each file and records each copy. A `manual` file host can do none of these steps. The person does each upload, and Studio verifies the result.

## Decision

### The File Host Kind

1. **Add a File Host** has the type "Upload by hand", with the text "For a site with no API, such as Bandzoogle. You upload each file, and Studio tells you which." Its form has a name, for example "Bandzoogle", and the check box "This site keeps the address when I replace a file", off at the start. The connector kind is `manual`.
2. A `manual` file host has no secret, no folder address and no file list. Studio cannot list, write or delete a file on it. Studio reads each file of it only through its public address.
3. The core records each file of a `manual` file host with the address that the person pasted, its length, its media type and the SHA-256 of the bytes that Studio read at that address. These records take the place of the inventory of a host with a file list (ADR 0287).
4. A feed on a `manual` file host opens in the editor as each feed with a file host. Its write uses the upload sheet of items 12 to 26. The write button of Review reads **Upload by Hand…**.
5. The Welcome sheet (ADR 0122 item 4) shows "Upload by hand" as the last row of step 2. The server shell offers the kind as the desktop shell does.

### The Feed GUID

6. Studio gives a new feed on a `manual` file host a random UUID (version 4) as `podcast:guid` when it makes the feed. This applies to a new release, a new page and a copy (ADR 0297 item 11). ADR 0325 item 2, ADR 0327 item 2 and ADR 0122 items 5 to 8 do not apply to it.
7. A feed that already has a GUID keeps it when it moves to or from a `manual` file host (ADR 0325).
8. A feed with a placeholder GUID (ADR 0122 item 5) that moves to a `manual` file host gets a random GUID with the move. The core changes each `feedGuid` that named the placeholder in the drafts of the collection, as ADR 0122 item 8 does.

### The Self Link

9. When the check box of item 1 is off, a feed on a `manual` file host has no self link and no `itunes:new-feed-url` that names its own address. A new upload can get a different address, and a self link would then name the old address.
10. When the check box is on and Studio knows the address of the feed, the next upload has the self link with that address. The core sets it.
11. ADR 0287 item 59 and ADR 0299 items 64 and 162 apply to a feed on a `manual` file host only as item 10 says.

### The Upload Sheet

12. Review shows the diff first, as for each write (ADR 0007).
13. **Upload by Hand…** starts an upload session for the draft. Before the session starts, the core reads the feed at its known address and compares the version with the base of the draft. A different version stops the session with the conflict of ADR 0007 item 3. The core keeps a snapshot of the bytes that it read (ADR 0007 item 4).
14. The sheet "Upload by hand · {host}" has one row for each library file that the draft needs on the file host and that the host does not have yet: each enclosure, each source of an alternate enclosure and each image. A file that two places use has one row. An address that is not a library file, for example a file that did not download (ADR 0291 item 4), stays as it is and has no row. The feed file is the last row. The head gives "{done} of {n}". The files use the names of ADR 0297 item 11.
15. Each file row has the name, the size, the button **Save File**, the text "Upload it to {host}, then paste its address:" and an address field. **Save File** saves the file to the computer in the same way as each other save of Studio (ADR 0105, ADR 0124).
16. After a paste, the core reads the full file at the address. The same SHA-256 as the library file gives a check mark and the word "checked".
17. A different file gives "The file at this address is not the same file. {host} can change a file." with **Use It Anyway** and **Paste Again**. **Use It Anyway** records the hosted file with its own length, type and SHA-256 (item 3). The library keeps the local bytes of such a file (ADR 0287 items 69 to 78). A failed read gives "Studio could not read this address." with **Paste Again**.
18. When each file row is checked, or when the draft needs no file, the core puts each pasted address into the draft as the address of its file and gives a new diff. The feed row shows **Review the Feed**. The feed file is ready only after the person saw that diff (ADR 0007).
19. Before **Save File** of the feed row, the core repeats the check of item 13. **Save File** gives the bytes of the approved diff.
20. After the paste of the feed address, the core reads the address and compares the SHA-256 with the approved bytes. The same bytes record the write through `pipeline::write_draft` with the ID of the approved diff (ADR 0015). The connector `manual` writes nothing: its write step is this comparison.
21. The person replaces the feed file by hand between items 19 and 20. Studio cannot prevent a change by a different writer in that time. This is the only change of ADR 0007 item 3 and ADR 0015 item 8.
22. Different bytes record no write. The row says "The file at this address is not the file that Studio saved. Upload the saved file again."
23. An edit of the draft during the session ends the approval of item 18. The feed row goes back to **Review the Feed**. A checked file row stays checked while its library file does not change.
24. The collection keeps the session: the rows, the pasted addresses and the checks. The person can close the sheet, or close Studio, and continue later. On a server with `--hold-assets off`, the files of an open session stay until the session ends (ADR 0287 item 75).
25. A draft whose feed bytes are the bytes of the hosted file needs no upload, and Review offers no **Upload by Hand…** for it.

### The First Upload, The Announcement And The Outside Check

26. A feed with no known address has no outside check (ADR 0259 item 6). The verified write of item 20 records its bytes, so the first check takes them as its start (ADR 0259 item 12).
27. When Review cannot know the address of the feed before the upload, Review says "Studio announces the address that you paste." The write announces the address that item 20 verified (ADR 0136). This changes ADR 0255 item 22 for a `manual` file host.

### A New Feed Address

28. When the pasted address of the feed is different from the address that Studio knows, the feed row shows a warning with "Before: {address}" and "Now: {address}", the text "If {host} can replace the earlier upload, do that and paste its address.", and the buttons **Paste Again** and **Use the New Address**.
29. **Use the New Address** records a move to the new address, and the write announces the new address. Studio cannot change the file at the address before the move. Thus that file gets no `itunes:new-feed-url`, as for a move from a read-only feed (ADR 0299 items 22 and 23).

### Links Between Pages And Releases

30. A link can join a feed on a `manual` file host (ADR 0327 item 5). Each side keeps its own diff and its own write (ADR 0327 item 8). A change set with a feed on a `manual` file host shows **Upload by Hand…** for that feed, and the release comes before its pages, as ADR 0327 item 8 says.
31. While the check box of item 1 is off, a link to a feed on a `manual` file host has the `feedGuid` and no `feedUrl`. ADR 0327 item 12 allows this. Each upload on such a site gives a new address. A `feedUrl` would then put a new change into the other feed of the link after each upload, and that loop does not end. Music Index and Podcast Index find a linked feed by its `feedGuid`. When the check box is on, the link has the `feedUrl` of the known address. A link to a feed with no known address has no `feedUrl`.
32. Item 20 or item 29 can record an address while the check box of item 1 is on. The core then puts the `feedUrl` into each draft that links to the feed by its GUID. Each of these drafts gets its own Review and its own write. With the check box off, the core changes no draft.

### Moves, Retirement And Deletion

33. A move of a release to a `manual` file host uses the upload sheet. A move from a `manual` file host keeps the old files. Review says that Studio cannot change or delete them, and offers **Save the Pointer File**: the old feed with an `itunes:new-feed-url` that names the new address, to upload in place of the old file when the site can replace it.
34. A retire of a feed on a `manual` file host follows ADR 0299 items 108 to 112. The hide update is an upload by hand with the upload sheet.
35. After the retire, the step "Delete the file" gives the list of the files to delete by hand, with the text "Delete these files by hand on {host}." A file that a different feed uses, and a pointer file, are not in the list (ADR 0299 items 114 to 116). Studio reads each address after the person confirms. A file that still answers keeps its row. Studio does not say that it deleted a file.
36. The OP3 prefix of ADR 0076 applies to the pasted addresses as to each address.

## Alternatives Considered

- Only a save in Review, with no file host. Not selected by the operator. Studio then does not know the addresses, and it cannot check, announce or update the feed.
- The GUID from the address, with a second upload of the feed. Not selected by the operator. It works only when the site keeps the address on a replace.
- One file for each screen, with **Next** and **Back**. Not selected by the operator. The person does not see the full list.
- Items 31 and 32: a `feedUrl` in each link after each upload. Not selected by the operator. On a site that gives a new address at each upload, the uploads do not end.
- Refuse a new feed address. Not selected by the operator. The person is blocked when the site cannot replace a file.
- A self link on each upload. Not selected by the main session. A new address makes the self link wrong (item 9).

## Consequences

- Sara Jade can keep her music on Bandzoogle. Step 2 of her tutorial adds the file host "Bandzoogle" of the kind `manual`.
- A feed on a `manual` file host has a GUID that does not come from its address. Music Index accepts such a GUID, as for "Under the Ice".
- Each edit of such a feed needs an upload by hand of the feed file.
- ADR 0006, ADR 0007, ADR 0008, ADR 0015, ADR 0122, ADR 0255, ADR 0283 and ADR 0287 have a "Changed by" line that names this ADR.

## Open Questions

- Does Bandzoogle keep the address of a file on a replace? A human check with a Bandzoogle account can answer it. Until then, the check box of item 1 stays off for Bandzoogle.
- The area of the Add forms and the copy (ADR 0233) has three "Changed by" lines. Item 6 restates the GUID of a copy on a `manual` file host and does not change ADR 0233. On 2026-12-03 ADR 0297 consolidated ADR 0233, and a change of the area changes ADR 0297.

## How This Decision Is Checked

- Items 2, 20 and 22: a core test. The connector `manual` refuses a write of bytes, and `write_draft` records a write only when the bytes at the pasted address are the approved bytes.
- Items 6 to 8: a core test. A new feed on a `manual` file host gets a version 4 GUID, a move keeps a GUID, and a placeholder GUID gets a random GUID with its links changed.
- Items 9 and 10: a core test of the self link with the check box off and on.
- Items 13 and 19: an API test. A changed live file stops the session with a conflict.
- Items 14, 16, 17 and 18: API tests with a local web server: a shared file has one row, the same bytes, different bytes with **Use It Anyway**, a failed read, and the pasted addresses in a new diff.
- Item 23: an API test. An edit during the session needs a new Review of the feed.
- Items 28, 29, 31 and 32: API tests of a new feed address, a link with no `feedUrl` while the check box is off, and a link that gets the address while the check box is on.
- Item 35: an API test. A shared file and a pointer file are not in the delete list.
- Visual check (main session): screenshots of the add form, the upload sheet with one checked row and one open row, and the warning of item 28 at 1280 px and 390 px, and the sheet check at 390 px and 761 px.
