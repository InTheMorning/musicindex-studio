> Archived: superseded by [ADR 0384](../../adr/0384-library-and-file-operations.md) on 2026-12-23. ADR 0384 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0352: Studio Shows A Missing File, Asks Before An Address Change, And The Files Sheet Changes Files

- Status: Superseded by ADR 0384
- Date: 2026-12-17
- Owner: operator
- Accepted: 2026-12-17 by the operator, through the questionnaire with drawings. The operator selected "Field, check and Review" (finding 198), "Question under the field" (finding 199) and "Folder tree, drag and drop" (finding 200). In a second questionnaire on the same day, the operator selected "Warn, write allowed" for item 6 and "Name of the track" for item 26. The operator also asked for a rename of a file and a warning when Music Index has the file (items 27 to 29).
- Technical choices: items 4, 5, 9, 10, 13, 17 to 25 and 30 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 8. The image and the transcript of a track get the name of the track (items 26 and 30).
- Uses: [ADR 0388](../../adr/0388-feed-check.md) for the feed check, its levels and its reads at page open. [ADR 0287](0287-library-and-file-operations.md) for the library files. [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) for the diff before each write. [ADR 0365](../../adr/0365-file-host-connectors.md) for the check of a new file before a deletion. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 76 to 94 for the deletion of an old copy. [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) for the File hosts page and its folder layout. [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) items 67 to 77 for a change to many feeds. [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) for a `manual` file host.
- Bar: crosses modules (the feed check and the write pipeline in `studio-core`, the connectors, the API routes and the UI). An agent can also make the opposite choice by mistake: the Files sheet of ADR 0339 only lists files, and ADR 0287 item 44 gives the release Files page one control that moves files.

## Context

UI finding 197: a transcript file showed as uploaded, but the write put only its address into the feed. The file host gave 404 for that address, and no screen of Studio showed it. Task 349 corrects the write. The operator then asked for three more functions (findings 198 to 200):

- Studio knows when a file that a feed names is not on its file host, and it shows this.
- A change of a file address in a field asks if the file moves to the new address. When the new address has no file, Studio gives a warning.
- The File hosts page adds, deletes, moves and renames files and folders.

The feed check reads an audio address only for an `http` address and for a missing size (ADR 0326 items 16 and 17). The Files sheet of a file host has the columns File, Size, Used by and On the site, and no action.

The connector interface has `read`, `write`, `write_from`, `list`, `stat` and `delete`. It has no rename and no move. A Blossom host gives each file an address from its SHA-256, so a file has no path to change. Studio does not write to a `manual` file host: the person uploads each file.

## Decision

### A Missing File

1. A file of a feed is each address that ADR 0204 item 1 names: each enclosure, each alternative enclosure source, each image and each transcript.
2. When a page opens, the reads of the feed check (ADR 0316) also read each file of the feed. An answer 404 or 410 makes the file missing.
3. A missing file gives the feed check finding `missing_file` with the level Warning. Its text is "{track}: {kind} is not on the file host". The kind is "audio file", "image" or "lyrics file".
    - Main session choice, 2026-12-17: the first drawing showed a Stop mark. ADR 0326 items 7 and 8 make a Stop refuse the write, and give one level to one condition. Item 6 lets the write continue. Thus the level is Warning in the feed check and in Review.
4. Technical choice: a read with a different error, or with no answer, does not make a missing file. That file gives no finding. The next page open reads it again.
5. The field of a missing file shows the line "Not on the file host (404)" with the mark of a Warning, with one repair button:
    - **Upload the File** when the library has the bytes. The upload goes into the draft, and the write puts the file on the file host.
    - **Choose a File…** when the library has no bytes. It opens the file sheet of the field (ADR 0062).
    - Main session choice, 2026-12-17: an alternative enclosure source has no address field and no file sheet ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) item 33). When the library has no bytes of that source, its finding has no repair button. The person can remove the source with **Remove** on its row.
6. Review shows each missing file. When the write puts the file on the file host, the row is a Notice: "Studio uploads {file} with this write."
    - When the write does not put the file on the file host, the row has the level Warning: "{file} is not on the file host." with **Choose a File…**. The write can continue. Thus one missing file of an older feed does not stop the other changes of that feed.

### A Changed File Address

7. A file address field gets a question when the person leaves the field with a changed address. Two conditions apply. The old address is a library file on a file host of the feed. The new address is on the same file host.
8. The line under the field gives "Was: {old address}" and the question "Move the file to the new address?" with **Keep It There** and **Move the File**.
9. Technical choice: **Move the File** puts a move into the draft. Nothing changes on the file host before the write. The write puts the file at the new path, and checks it (ADR 0043). Review then lists the deletion of the old copy, as ADR 0299 items 80 to 94 give.
10. Technical choice: Studio reads the new address when the person leaves the field. The read can give 404 or 410 when the draft has no move to that address. Then the line gives the warning "No file at this address. Apps get an error." with **Move the File** and **Undo**. **Move the File** shows only when item 7 applies.
11. **Undo** puts back the old address, as the Undo button of ADR 0301.
12. When the new address is not on a file host of the feed, the field gives no question. Item 10 gives its warning.

### The Files Sheet Of A File Host

13. Technical choice: the sheet "Files · {host}" of ADR 0339 keeps its name, its filter "Show" and its columns.
14. The sheet has a folder tree at the left and the files of the selected folder at the right. The tree starts with the folder of the public address of the file host.
15. The sheet has **Add Files…** and **New Folder…**. **Add Files…** puts each selected file into the selected folder. **New Folder…** makes a folder in the selected folder.
16. Each file row and each folder of the tree has a menu **⋯**. A file has "Rename…", "Move to Folder…", "Download", a separator, and then "Delete…". A folder has "Rename…", a separator, and then "Delete…".
17. A drag of a file to a folder of the tree moves the file. "Move to Folder…" gives the same move from the keyboard, with the folder tree in a sheet (ADR 0010).
18. Technical choice: at 390 px, the tree is a path line with a menu of the subfolders above the file list (musicindex ADR 0065).
19. Technical choice: a rename or a move of a file that no feed uses occurs at once. It writes the file at the new path, checks it (ADR 0043) and then deletes the old copy.
20. Technical choice: a rename or a move of a file that a feed uses changes the address in each feed that names it. Each feed gets a draft with that change and a move of item 9, and Review shows them. A change to many feeds is a change set of ADR 0207 items 24 to 33. A rename of a folder applies this item to each file in the folder.
21. Technical choice: "Delete…" opens a confirmation sheet with the list of the files (musicindex ADR 0085 R-CONFIRM-1). The delete of a file that a feed uses is refused. The sheet names each feed that uses the file, with **Open** for each feed. A folder with a file that a feed uses cannot be deleted.
22. Technical choice: an S3 or R2 bucket has no empty folder. A new folder on such a file host shows in the tree until the sheet closes. It stays when it gets a file.
23. Technical choice: a Blossom file host has no folder tree, no "Rename…" and no "Move to Folder…". It has **Add Files…** and "Delete…".
24. Technical choice: a `manual` file host has the list of ADR 0339 and no action. Studio cannot write to it.

### The Track Of An Imported Image And The Name Of A File

25. Technical choice: an image of the sheet "Add Tracks" starts with the track of the audio file that has the same file name before the extension. When the import has one audio file and one image, and the release has a cover, the image starts with that track. Each other image starts as ADR 0339 gives.
26. An image of a track gets the name of the track: `{nn}-{title}.{ext}`, as the audio file of ADR 0342 item 8. The cover keeps `cover.{ext}`. An image of no track keeps `image-{n}.{ext}`.
27. Each file row of the sheet "Add Tracks" has the field Name, with the extension after it. The field starts with the name of item 26 or of ADR 0342 item 8. The person can change the name before the add.
28. "Rename…" of the Files sheet (item 16) changes the name of a file on a file host, with item 19 or item 20.
29. A rename of a file or a move of item 9 gives a Warning when Music Index has a feed that names the old address. The text is "Music Index has this file at the old address. Apps can get an error until Music Index reads the changed feed." The outside check of [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) gives this fact. The rename can continue.
30. Technical choice: a transcript file that the person adds to a track gets the name of the track: `{nn}-{title}.{ext}`.

## Alternatives

- Show a missing file only in the feed check, or only on the File hosts page. The operator did not select them. The person sees the fault only when the person opens that sheet.
- Open a sheet for each changed address, or ask only in Review. The operator did not select them. A sheet stops each edit, and Review is too late to find the file.
- A menu on each row, or check boxes with an action bar, for the Files sheet. The operator selected the folder tree with drag and drop.

## Consequences

- The reads at page open read more addresses. A release with many tracks sends more requests to its file host.
- The connector interface gets no rename. A move is a write, a check and a delete. A large file thus moves through the computer of the person or through the server.
- ADR 0287 item 44 stays: **Move This Release…** is the only control of the release Files page that moves files. The Files sheet of a file host is a different page.

## Checks

Mechanical, in tasks:

- A core test: a feed with an enclosure that gives 404 gives the finding `missing_file` with the level Warning, and the write can continue. A read with a 500 answer gives no finding.
- A core test: **Move the File** puts a move into the draft. The write puts the file at the new path before the feed, and Review lists the deletion of the old copy.
- A core test: a rename of a used file on a local folder file host gives a draft for each feed that names it. Nothing changes on the file host before the write.
- A core test: the delete of a used file is refused, and the answer names each feed.
- A core test: an image import with the place of track 5 gets the name `05-{title}.{ext}`, and a name that the person gives replaces it.
- A core test: a rename of a file whose old address Music Index has gives the Warning of item 29.
- A Node test: the sheet "Add Tracks" starts an image with the track of the audio file with the same name, and with the only track when the release has a cover.
- A Node test: the menu model of a file row gives the items of item 16, and a Blossom file host gives no "Rename…" and no "Move to Folder…".

Visual, for the main session, with `tools/drive-ui.mjs`, at 1280 px and 390 px in both themes:

- The field of a missing file with its repair button.
- The question and the warning under a changed address field.
- The Files sheet with the folder tree, an open menu **⋯** and a drag of a file to a folder.
