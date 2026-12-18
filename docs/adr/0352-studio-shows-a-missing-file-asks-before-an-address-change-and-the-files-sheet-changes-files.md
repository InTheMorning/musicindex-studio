# ADR 0352: Studio Shows A Missing File, Asks Before An Address Change, And The Files Sheet Changes Files

- Status: Accepted
- Date: 2026-12-17
- Owner: operator
- Accepted: 2026-12-17 by the operator, through the questionnaire with drawings. The operator selected "Field, check and Review" (finding 198), "Question under the field" (finding 199) and "Folder tree, drag and drop" (finding 200).
- Technical choices: items 4, 5, 9, 10, 13 and 17 to 24 are choices of the main session. The operator did not receive them as a question. The operator can change each of them. Item 5 is open for the operator.
- Uses: [ADR 0326](0326-feed-check.md) for the feed check, its levels and its reads at page open ([ADR 0316](0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md)). [ADR 0287](0287-library-and-file-operations.md) for the library files. [ADR 0007](0007-draft-diff-write-and-announce.md) for the diff before each write. [ADR 0043](0043-phase-9-connectors-and-the-interface-change.md) for the check of a new file before a deletion. [ADR 0299](0299-feed-moves-and-retirement.md) items 76 to 94 for the deletion of an old copy. [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) for the File hosts page and its folder layout. [ADR 0207](0207-recipients-change-sets-and-wallets.md) items 24 to 33 for a change to many feeds. [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) for a `manual` file host.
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
3. A missing file gives the feed check finding `missing_file` with the level Stop. Its text is "{track}: {kind} is not on the file host". The kind is "audio file", "image" or "lyrics file".
4. Technical choice: a read with a different error, or with no answer, does not make a missing file. That file gives no finding. The next page open reads it again.
5. The field of a missing file shows the line "Not on the file host (404)" in the `--error` color, with one repair button:
    - **Upload the File** when the library has the bytes. The upload goes into the draft, and the write puts the file on the file host.
    - **Choose a File…** when the library has no bytes. It opens the file sheet of the field (ADR 0062).
6. Review shows each missing file. When the write puts the file on the file host, the row is a Notice: "Studio uploads {file} with this write."
    - Technical choice, open for the operator: when the write does not put the file on the file host, the row has the level Warning, and the write can continue. The questionnaire drawing showed a Stop mark. A Stop that refuses the write can stop each change of an older feed with one missing file.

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

- A core test: a feed with an enclosure that gives 404 gives the finding `missing_file` with the level Stop. A read with a 500 answer gives no finding.
- A core test: **Move the File** puts a move into the draft. The write puts the file at the new path before the feed, and Review lists the deletion of the old copy.
- A core test: a rename of a used file on a local folder file host gives a draft for each feed that names it. Nothing changes on the file host before the write.
- A core test: the delete of a used file is refused, and the answer names each feed.
- A Node test: the menu model of a file row gives the items of item 16, and a Blossom file host gives no "Rename…" and no "Move to Folder…".

Visual, for the main session, with `tools/drive-ui.mjs`, at 1280 px and 390 px in both themes:

- The field of a missing file with its repair button.
- The question and the warning under a changed address field.
- The Files sheet with the folder tree, an open menu **⋯** and a drag of a file to a folder.
