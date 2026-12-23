> Archived: superseded by [ADR 0384](../../adr/0384-library-and-file-operations.md) on 2026-12-23. ADR 0384 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0287: Library And File Operations

- Status: Superseded by ADR 0384
- Date: 2026-12-01
- Owner: operator
- Accepted: 2026-12-01. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). The [ADR consolidation plan](../../plans/adr-consolidation-plan.md) gives area 3, "Library and file operations", from the orchestrator brief of 2026-11-29 (musicindex-research `d6836ee`). This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes, with each change from a subsequent ADR.
- Technical choice: 2026-12-17, for item 17, from UI finding 197 and task 349. A `podcast:transcript` address is also an address in the feed. ADR 0204 item 1 gives the same choice.
- Correction: 2026-12-23, for item 112. The text names the exception that the operator selected on 2026-12-17 as "Same address" in ADR 0351.
- Supersedes: [ADR 0035](0035-a-release-library-is-the-master-of-each-feed.md), A Release Library Is The Master Of Each Feed.
- Supersedes: [ADR 0036](0036-library-records-host-inventory-and-host-operations.md), Library Records, The Host Inventory And Host Operations.
- Supersedes: [ADR 0105](0105-a-public-server-holds-no-assets.md), A Public Server Holds No Assets.
- Supersedes: [ADR 0167](0167-each-release-has-an-editable-library-folder.md), Each Release Has An Editable Library Folder.
- Supersedes: [ADR 0177](0177-the-files-page-has-one-way-to-move.md), The Files Page Has One Way To Move.
- Supersedes: [ADR 0179](0179-a-release-keeps-one-library-record-for-each-file.md), A Release Keeps One Library Record For Each File.
- Supersedes: [ADR 0180](0180-the-files-page-has-a-folder-picker-and-one-step-for-each-copy.md), The Files Page Has A Folder Picker And One Step For Each Copy.
- Supersedes: [ADR 0195](0195-restore-the-hosted-copy-is-destructive.md), Restore The Hosted Copy Is Destructive.
- Supersedes: [ADR 0231](0231-a-new-release-writes-its-artist-page-and-the-files-of-a-restored-release.md), A New Release Writes Its Artist Page, And The Files Of A Restored Release.
- Changes: [ADR 0026](0026-import-music-files-through-the-draft.md) items 5, 8 and 9. An imported file goes into the release folder and stays there (item 107).
- Restates: the change of [ADR 0032](../../adr/0032-new-releases-formats-paths-and-new-feeds.md) items 4 and 10 to 12 by the archived ADR 0035. The pending files become library files with no host (items 15 and 108). ADR 0032 has three "Changed by" lines, so its Status line names this change.
- Changes: [ADR 0034](0034-an-import-reuses-the-same-file-on-the-host.md) item 3. A different file at the host path gets a new name (item 109).
- Changes: [ADR 0037](0037-button-roles.md), the examples of the action role (item 110).
- Changes: [ADR 0153](0153-the-people-list-has-a-sort-and-names-sort-with-numbers.md) item 7 and [ADR 0155](0155-the-sort-menu-names-both-directions.md) item 1, the name "Page Order" (item 100).
- Uses: [ADR 0365](../../adr/0365-file-host-connectors.md) for the connectors. [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) for the draft, the diff and the write. [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) for the feed identity. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the lossless tree. [ADR 0385](../../adr/0385-collections-and-account-transfer.md) for the collection.
- Uses: [ADR 0365](../../adr/0365-file-host-connectors.md) items 20, 21, 23 for the confirmation of the new files. [ADR 0374](../../adr/0374-interface-components.md) for the place of a destructive button.
- Uses: [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) for the remote files, the downloads, the folder scan, the pointer file and the server library. [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) for the links and the announcements.
- Uses: [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) item 81 for **Choose Folder…** of the first-run library sheet. [ADR 0277](0277-shell-and-navigation.md) items 5 and 61 for the access rule and the tiers. ADR 0277 items 97 to 99, 104 and 105 for the start folder of the folder dialog and the routes of the desktop app.
- Uses: [ADR 0234](../../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) items 3 to 5 and [ADR 0251](../../adr/0251-review-writes-the-two-sides-of-a-changed-link.md) items 1 to 8 for the rows of the linked feeds in Review. [ADR 0345](../../adr/0345-catalog-and-overview.md) for the Catalog and the group Releases. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) for the moves, the old files of a move and the delete, and items 123, 124 and 127 for the Retire block and the notice of a deleted feed.
- Uses: musicindex ADR 0080 R-ACT-3 and musicindex ADR 0064 R-ACT-8 for a destructive button. musicindex ADR 0054 R-LIST-13 and R-LIST-14 for the sort names. musicindex ADR 0068 R-STATUS-1 for the warning style.
- Source: the archived ADRs keep their context, their sources, their alternatives and the operator selection of each rule.
- Changed by: [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) items 8, 10, 21 and 25, on 2026-12-23. It restates the change of the archived [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 3, 9 to 11, 17 and 24, on 2026-12-03. Item 59: no self link on a `manual` file host with no address on a replace. A hosted file keeps its own record.
- Changed by: [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) items 6 and 32 to 38, on 2026-12-23. It restates the change of the archived [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 7 and 22 to 26, on 2026-12-21. It restates the change of the archived [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 7 and 22 to 26 of 2026-12-13. Items 20 and 22: the path of a file on a host follows the folder layout of the host. Item 55: the form of a new folder file host also has **Choose Folder…**.
- Changed by: [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 8 to 11, on 2026-12-15. Item 32: an imported file gets the name of ADR 0342 item 8 at the import. It does not keep the name of the first upload.

## Context

Nine ADRs gave the library of a user and the operations on its files. They gave the library folder, the library records, the host inventory and the host operations. They also gave a server that holds no assets and the release folder. They gave the Files page, one record for each file, and the restore of a hosted copy. ADR 0231 also gave the write of the linked pages of a new release.

ADR 0035, ADR 0036 and ADR 0231 had three "Changed by" lines. The global decision of 2026-11-14 permits no fourth line.

This ADR restates each live rule of the nine ADRs in one document, with each change from a subsequent ADR. The item map gives the new item of each item of the nine ADRs. The nine ADRs move to `docs/archive/adr/`.

Other current ADRs already restate some rules of the nine ADRs. This ADR does not restate those rules again, and the item map names the owner:

- ADR 0204 item 1 restates ADR 0179 items 1 and 2. ADR 0204 item 25 answers ADR 0035 item 4. ADR 0204 items 22 and 43 restate ADR 0105 items 14 and 20.
- ADR 0299 item 76 restates ADR 0177 item 3 and ADR 0180 item 2. ADR 0299 items 82 and 83 restate ADR 0180 items 3, 15 and 16.

ADR 0231 has its second area in "Review, write and announcements". This ADR restates each live rule of ADR 0231 (items 85, 86 and 89 to 106). ADR 0327 item 8 also restates ADR 0231 items 7 to 11. The ADR of area 13 cites this ADR for these rules.

Some text of the nine ADRs applied only before a phase was complete. This ADR leaves it out:

- The Status line of ADR 0035 said that its rules apply when Phase 7 implements them. Phase 7 is complete, and items 107 to 109 give the result.
- ADR 0036 items 18 and 19 gave the milestones 7a and 7b of Phase 7.
- ADR 0231 item 11 said that no run examined its order. A test now examines it.

ADR 0036 item 15 asked for a read of each new address before the deletions. ADR 0043 items 7 to 9 replaced that confirmation on 2026-10-25, and item 31 cites them.

This ADR keeps each "Changes" line of the nine ADRs that names a current ADR. A "Changes" line that names an archived ADR, or an ADR of this area, is not kept. The item map gives its change. ADR 0032 has three "Changed by" lines, so this ADR gives its change on a "Restates:" line, and the Status line of ADR 0032 names it.

## Decision

### The Library

1. In the desktop shell, the user selects a library folder, for example `~/Music/Studio`. The library has one folder for each release and each publisher feed. Each folder has the feed XML, the images and the audio files of that feed. On the server, the library of a user is `library/` in the user folder (ADR 0204 item 25).
2. The library is the master. A host has copies of library files. On a server with `--hold-assets off`, the host is the master of each file (item 69).
3. The collection records each library file: its path in the library, its size, its SHA-256, and each host that has it, with the host path and the public address.

### The Library Folder

4. At the first start with the library, a sheet proposes `~/musicindex/studio`. The user can type a different path. In the desktop app, the sheet also has **Choose Folder…** (ADR 0223 item 10). Studio makes the folder, writes a test file, and removes it. Studio keeps the path in the `settings` table.
5. After each write, and after each read of the hosted file, Studio puts the hosted feed XML into the release folder. The draft stays in the collection (ADR 0014).

    Operator choice (2026-12-12, finding 158): a read updates the folder file only when it is safe. Sometimes the folder file is a copy that Studio wrote and the user did not upload. Then the page asks the user to select **Use the Hosted File** or **Keep My Copy**. Task 320 has the cases.

### The Release Folder

6. A new release folder gets a path from the levels of its release in the Catalog (ADR 0345):
    - A release of an artist: `<library>/<artist>/<release title>/`.
    - A release of an artist on a label: `<library>/<label>/<artist>/<release title>/`.
    - A release with no artist: `<library>/Other/<release title>/`.
7. The core makes each part of the path from the title. It removes path separators and each character that the file system refuses, and it keeps the other characters. An empty part becomes "Untitled". When a folder of that name is in use, it adds ` 2`, ` 3` and so on.
8. A release with more than one artist or label uses the first artist and the first label of the Catalog.
9. The feed XML keeps its file name in the release folder, for example `my-album/my-album.xml`.
10. A change of the folder moves the files of the release. The library records keep their files. A move that fails changes nothing.
11. An existing release folder stays where it is. No start of Studio moves it.
12. A rename of an artist or a label moves no folder.
13. A move of the folder changes no feed and no host. It changes only the library on this computer.

### The Records

14. The collection has these records:
    - `settings`: one row for each setting, as a key and a JSON value.
    - `feeds.folder`: the release folder. `feeds.files_connector_id`: the default host of the files. The `connector_id` and `path` of a feed are the host and the path of the feed XML.
    - `library_files`: each file of a release folder, with its path in the folder, its size, its SHA-256 and its media type. It also has the address that the file came from. `local` is true when the bytes are in the library.
    - `host_files`: the inventory. Each file that Studio saw on each host, with its path, its size, its version, and its SHA-256 when Studio read it. A row refers to the library file with the same SHA-256, when there is one.
    - `draft_operations`: each host operation that the user started in the draft: a copy of a library file to a host, or a deletion of a host file.
15. `library_files` and the release folder replace the pending files: the `draft_files` table and the store of ADR 0032 items 10 to 12. An imported file goes into its release folder immediately.

### The Inventory

16. Studio lists each host with `Connector::list` at the start, when the user adds the host, after each write, and when the user asks. The list gives the size and a stamp of each file with no read of the file. The stamp is a change marker, for example the size and the modification time, or an `ETag`. Studio records each file in `host_files`. It reads the SHA-256 of a host file only when the size agrees with a library file. A row keeps its SHA-256 while its stamp does not change.
17. A feed refers to a host file when the public address of the host file is an address in the feed: an enclosure, a `podcast:source` or an image.

### Hosts And Placement

18. The user configures as many hosts as necessary through connectors (ADR 0006).
19. Each release and each publisher feed has a default host for its files, and a host for its feed XML. The user can put a file on a different host with **Copy to {host}** and **Use This Copy** (items 40 and 42).
20. On a host, the path of a file is the folder of its release, then the path of the file in the release folder.
21. The host of a library file is the default host of its release. A library file has no host of its own. A migration cleared the host of each library file that had its own host. A file that the feed uses on a different host keeps its copy and its address.
22. The address of a library file on its host is the public address of `<release folder>/<path>`. When the inventory has a different file at that path, the address uses the hash name of item 32.
23. The draft refers to the address. An address that has no host file with the same SHA-256 is an upload in the diff.

### The Feed XML

24. The library XML holds the public address of each file. The library XML and the published feed file have the same bytes. ADR 0012 does not change.
25. When a file goes to a different host, Studio changes its address in the library XML through the draft and the diff.

### Feeds That Are Published

26. When the user adds a published feed, Studio makes a new release folder with the feed XML. It offers to download each image and audio file that the feed refers to (ADR 0204 items 1 to 4).
27. Each download is optional, and the user can skip it at each time. A file that is not in the library stays a remote address, and Studio shows it (ADR 0204 item 6).
28. Studio downloads a file only when an operation needs its bytes, for example a move to a different host or a new name. It asks the user first (ADR 0204 item 12).
29. Downloads occur in the background, two files at a time, with progress for each feed. The editor opens immediately. After a stop, Studio continues each file from the point where it stopped. It compares the size of each file with the enclosure length, and shows a difference (ADR 0204 items 7 to 11).

### Writes To Hosts

30. Each upload, replacement and deletion on a host is in the diff. It occurs only with the approved write (ADR 0007).
31. The write puts the uploads and the copies first, then the feed XML, then the deletions. Before the deletions, Studio confirms each new file as ADR 0043 items 7 to 9 give. A deletion occurs only after the new feed is written and its new addresses are reachable (ADR 0299 item 152).
32. Studio does not write over a file on a host. When a library file changes, Studio uploads it with a new name. The new name has the first 8 hexadecimal characters of the SHA-256 of the file before the extension, for example `01 Song.3f9a2c1d.mp3`. The first upload of a file keeps its name. It changes the address in the feed. After the write of the feed, it deletes the file that was there before.
33. Studio deletes a file on a host only when no feed of the library refers to its address.
34. Studio refuses a deletion of a host file while a feed of the library refers to its address. The diff names each feed that refers to it. The row of a refused deletion in the review has these properties:
    - It has the style of a warning: the triangle icon and the Warning color ([ADR 0191](../../adr/0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md) item 1, musicindex ADR 0068 R-STATUS-1). Its kind is "Not deleted". It is not an alert.
    - For a pointer file, the text is "Studio does not delete this file. It tells the apps the new address of the feed."
    - For a file that feeds refer to, the text is "Studio does not delete this file. These feeds use it: {titles}".
    - **Undo** stays. It removes the refused deletion from the draft.
35. The diff lists the feed XML change, each upload and copy with its host and its size, and each deletion with its host. The text of a row in the review has these rules:
    - A value has the normal text color. A value is an address, a path or the name of a file host. A label, such as "From" and "To", and a note have the muted color.
    - The row of a feed move shows "From" and "To", each with its address. The name of the file host is on its own line below the address that it belongs to.
    - The UI shows the file host of the address before the move only when the diff gives it. The UI adds no rule.
36. `Connector` has `stat(path)`, which gives the size and the stamp of one file, and `delete(path, stamp)`. A deletion uses the stamp from the inventory, so Studio does not delete a file that changed after the scan.

### User Operations On Files

37. The release page has a "Files" page. It shows each library file and each copy of it on each host. It also shows each host file of the release folder that is not a copy of a library file.
38. The user can do these operations. Each one changes the draft or adds a draft operation, and the write does it:
    - **Use This Copy** (the operation "Reference"): put the address of a copy in the feed, and remove the current address.
    - Dereference: remove an address from the feed.
    - **Copy to {host}**: put a library file on a different host, with no change of the feed.
    - **Delete**: remove a copy from a host.

    A move of a release keeps the old files until the user reviews their deletion (ADR 0299 items 80 to 89).

### The Copies Of One File

39. The copy that the feed uses shows "Used by the feed". It has no button.
40. Each other copy has **Use This Copy** and **Delete**. **Use This Copy** replaces the current address in the feed with the address of that copy. ADR 0299 item 82 gives the move of one file in two steps: **Copy to {host}**, then **Use This Copy**.
41. A file row has no select menu "File host of this file" (item 21).
42. The Files page has no entry point for the operation "Move" on one file. A user who wants one file on a different host makes the two steps of item 40, and Review shows each step.

### The Files Page

43. The Files page starts with the section "File hosts". The row "Feed file" gives the name of the file host and the feed address. The row "Media files" gives the name of the default file host of the release. These rows show text, and they have no select menu.
44. The section has **Move This Release…** and **Scan the File Hosts**. **Move This Release…** is the only control on the page that moves the feed file or the media files. ADR 0299 item 76 gives its sheet and the select menu "What moves".
45. A move of the media files also changes the default file host of the release (item 21, ADR 0299 item 79). It also moves a file that had its own host before the migration of item 21.
46. To change only the file host of new files, the user moves the media files. A release with no file on the earlier file host moves no file, and only the default changes.
47. Below "File hosts", the section "On this computer" has one row, "Release folder". It shows the path of the release folder and **Change…**. It has no line "Not in the standard folder" and no "Move to Standard Folder", also when the path is not the standard path of item 6.
48. The section "On this computer" also has **Scan the Library Folder**.
49. A server that holds no assets has no library folder for the user. Its Files page has no section "On this computer" and no row "Release folder".
50. At a narrow width, the buttons of a row go below the text of the row. A button does not cover text.
51. The section "Old files to delete" (ADR 0299 item 83) is below "On this computer".

### The Folder Sheet

52. **Change…** opens a sheet with the current path, **Choose Folder…** and **Default**. **Default** puts the standard path of item 6 in the sheet. The user then sees the path before the move.
53. The sheet shows the selected path, and **Move the Folder** moves the release folder to it. **Cancel** closes the sheet with no change.
54. In the desktop app, **Choose Folder…** opens the folder dialog of the operating system. ADR 0277 items 97 to 99 give the folder where the dialog starts.
55. The local router of the desktop app has the route `POST /api/v1/choose-folder`, with the access rule of ADR 0277 item 5. It opens the folder dialog and gives the selected path, or no path when the user cancels. Only **Choose Folder…** of this sheet and of the first-run library sheet (ADR 0223 item 10) opens the dialog. The routers of `studio-desktop` and `studio-server` do not have this route. The window exposes no Tauri command (ADR 0277 item 104), and ADR 0277 item 105 names this route.
56. `studio-desktop` in a browser and a server that holds assets show a folder browser in the sheet. It shows the folders of the library folder, one level at a time, and it has **New Folder**.
57. The core refuses a folder that is not in the library folder, with the cause. The folder dialog of the system can select a folder that is not in the library folder, so the check stays in the core.
58. The sheet has no text field for the path and no select menu "Folders in the library".

### A Move Of The Feed XML

59. When the feed XML goes to a different host, the feed keeps its `podcast:guid` (ADR 0325). Studio writes the feed to the new host with its new self link.
60. When the first host can make an HTTP 301 redirect, Studio sets a redirect from the address before the move to the new address. Each connector tells if it can make a redirect (ADR 0204 item 17). A move from a read-only feed sets no redirect (ADR 0299 item 22).
61. When it cannot, Studio writes a last version of the feed at the address before the move, with `itunes:new-feed-url`. Studio keeps that file, and item 33 does not apply to it (ADR 0204 item 20). A move from a read-only feed writes no pointer file (ADR 0299 item 22).
62. All the steps of the move are in one diff. The write announces the feed as ADR 0204 item 21 and ADR 0327 item 18 give. Stophammer reads the podping, so Studio sends no separate notice to the musicindex API.

### The Move Into The Library

63. At the first start with the library, Studio asks for the library folder. Each connected folder becomes a host. Each feed gets a release folder as in items 26 to 29. Each file stays on its host, so no feed changes. Each pending file goes into its release folder.

### Changes Outside Studio

64. At the start, and when the user asks, Studio compares the library folder with its records. It shows each difference, for example a new audio file or a missing file. Studio changes nothing without a decision of the user. ADR 0204 items 13 to 15 give the folder scan.

### Download Limits

65. The settings `download_max_file_bytes` and `download_min_free_bytes` have the default 2 GiB each. ADR 0204 item 10 gives the refusal of a download.

### A Server That Holds No Assets: The Option

66. The server has the option `--hold-assets off|on`. The default is `off`. With `on`, the server keeps a library as items 1 to 65 give. A personal server, where the operator is the artist, can use `on`.
67. The desktop does not change. Its library is on the computer of the user, and it is the master.
68. An asset is an audio file or an image of a release folder. The feed XML in the release folder is not an asset, and it stays (item 5).

### A Server That Holds No Assets: The Host Is The Master

69. With `off`, the host of a file is its master. A library file with `local` false, a SHA-256 and a copy on a host is the usual state of a written file.
70. After a write, Studio confirms each new file (item 31). Then it removes the local bytes of each asset that the write sent. The row keeps its SHA-256, its size and the address of its copy as `source_url`, and it gets `local` false.
71. A copy or a move to a different host reads the file from its source host through the connector. The bytes stay in a temporary file in `incoming/` during the operation. Studio removes the temporary file after the operation, also after a failure.
72. A lossless import ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md)) makes its files in `incoming/`. The new files are then pending files (item 73).

### A Server That Holds No Assets: Pending Files

73. A pending file is an asset that an upload, an import or a replacement ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md)) gave, and that no write has sent. It stays on the server until the write that sends it. It stays for a maximum of 7 days from the import.
74. The Files page shows the status "Waits for the write" and the date of the removal for each pending file. The sheet "Add tracks" tells the user that the server keeps the files only until the write, for a maximum of 7 days.
75. At the end of the 7 days, Studio removes the bytes. The draft keeps the address of the file. The Files page shows "Removed from this server" with "Add the File Again". The write refuses the draft with 409 `file_missing` until the user adds the file again. Studio does not change the draft by itself.
76. Studio examines the pending files at the start and each hour, as it does for uploads ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) item 48).

### A Server That Holds No Assets: Files That No Host Has

77. A local asset that no host has, with the same SHA-256, stays on the server. The Files page shows "On this server only" with an error notice. The user can write the draft, or download the file.
78. Studio examines each local asset when the option changes from `on` to `off`, and at each start with `off`. It removes the local bytes of each asset that a host has with the same SHA-256. The inventory of items 16 and 17 gives the copies. Each other asset stays, as item 77 says.

### A Server That Holds No Assets: Downloads And The Interface

79. Each file of the Files page has "Download to This Device". The UI gets a media ticket ([ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 51) for the file, and the browser saves the response. The server reads the local bytes or the copy on its host, and it sends them with no copy on the disk. ADR 0204 item 22 gives the downloads and the folder scan that a server with `off` does not have.
80. To keep a full local library, the user uses Studio desktop with "Download All". The user guide says this.
81. With `off`, the Files page starts with the notice "This server keeps no audio and no images." Settings has the section "Files on this server", in the tier `limits` (ADR 0277 item 61). It gives the rule for audio and images, the rule for the feed XML, drafts and versions, and the space in use. ADR 0204 item 43 gives the storage limit.
82. At 760 px or less, the status of a file is on a second line of its row, below the name. The status is the most important information of the row.
83. The review sheet tells the user that Studio removes its copies of the sent files after the write.

### One Record For Each File

84. Two library records of one release with the same SHA-256 and the same size are one file. Studio keeps the older record and removes the newer record. It also removes the file of the newer record from the release folder when that file has the same SHA-256.
85. A remote row and a local row of one release can be one file. This is true when the address of the remote row is on a connected file host. That address must also be the planned address of the local row on that host (item 22). The address of a copy of the local row also joins. Studio puts the address on the local row and removes the remote row.
86. Studio does the work of items 84 and 85 at each record time of ADR 0204 item 3, and at the start. It does not do this while a draft operation names the newer record or the remote row. The Files page then shows the two records, as before.
87. When the new host of a move has a copy of a file (item 17), the move makes no upload of that file. The draft uses the address of that copy (item 38). The deletion choice of ADR 0299 item 80 applies to the old copies of the file.
88. Review shows this file in the row of the files that are on the new host.

### A Move Plan And A File That Is Gone

89. A remote file with an address on a connected file host, and with no copy on that host, has no download source. `download::source_of` gives none for it, and the move plan does not download it. The plan says "Not on {host}. Studio cannot download it.", and the file does not move (ADR 0299 item 78).
90. A file that item 85 joins to a local row moves from the library. The plan says "Not on a file host. Studio sends it from the library." The source of a move is "The library", not "the feed".
91. The repair of "new Feed" is **Move This Release…** with "Media files only" to `bastone`. For the test album it copies no file. For "new Feed" it sends the two media files from the library.

### Restore The Hosted Copy

92. A file of a feed that changed in the local folder shows a row in the list of library changes. Its button **Restore** has the name **Restore the Hosted Copy…**. The label names the result (musicindex ADR 0080 R-ACT-3 item 3), and "…" shows that a confirmation follows.
93. The button has the destructive style (R-ACT-3 item 1). It is the first button of its row, before **Use the New File** (musicindex ADR 0064 R-ACT-8, ADR 0193).
94. A click opens a confirmation through `askConfirm`, from the entry of `CONFIRMS` in `crates/api/ui/confirms.js`. The text says that the changed local file is lost. The action button is **Restore the Hosted Copy**.
95. A button that writes over local data or deletes local data with no confirmation gets the same treatment, or this ADR lists it with the reason. These buttons remove no local bytes:
    - **Forget the File** acts on the record of a missing file. When Studio knows a copy on a file host or a source address, it keeps the record as not local, and no confirmation shows. When Studio knows neither, it removes the record and cannot put it back. The button then has the name **Forget the File…**, and the entry `forgetFile` of `CONFIRMS` asks first (musicindex ADR 0080 R-ACT-3 item 4).
    - **Download Again** writes to a missing local path. It writes over no local bytes.
    - **Use the New File** puts the changed local file into the draft. It removes no local bytes.
    - **Delete** of a hosted copy adds a deletion to the change set, which the user reviews before the write.
    - **Read Again** reads the feed again and keeps a draft with edits.

    Operator choice (2026-12-11): **Forget the File** asks first only when it removes the record.
96. A Node test proves that the confirmation entry exists and has the destructive role, and that the restore action of the row calls `askConfirm`.

### A Deleted Release Has A Notice Under Its Head

97. A feed with a done delete shows a notice under the head of its page, on each tab. The notice has the text "The feed file of this release is deleted from its file host." It has only **Put the File Back** (ADR 0299 items 124 and 127). ADR 0299 item 124 also gives this notice.
98. The Retire block of a retire stays in the section **Feed** with its steps. A feed with a done delete does not show the Retire block (ADR 0299 item 123).

### The Words Of The Search Sheet

99. The sheet **Find a release to copy** of a new release has the group title "Releases". Each result row has the type label of musicindex ADR 0080 R-WORD-1 and the artist, for example "Single · Ann Walker". A result with no stated kind and no track count has no type label, and its row shows only the artist.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.

### Page Order

100. The sort "Feed Order" has the name "Page Order", and its reversed direction has the name "Page Order, Reversed". The accessible name of the menu uses the same words. The group Releases of a page has no sort menu (ADR 0345 item 72), so the name does not show now.
101. musicindex records the same names for the three apps in its ADR 0054 R-LIST-13 item 2 and R-LIST-14 item 3 (musicindex commit `c325b6b`, operator choice of 2026-11-20). The tracks of a release use "Track Order" in the Reverse toggle of R-LIST-14. Studio has no such toggle now, so Studio does not use "Track Order".

### The Parent Of A New Release

102. **Change…** and **Select…** on the parent card open the list of the artist pages of the collection. The list has no label page.

### A Release Writes Its Linked Pages

103. Review of a feed shows a row for each linked feed whose link changed (ADR 0251 items 1 to 3). A new release has a row for each linked page whose draft has the link to the release. Each row has the check box "Also write {title}", and the check box is on and locked (ADR 0251 item 4, ADR 0234 item 3). Review lists each change of the draft of that feed under the row. ADR 0251 items 5 and 6 give the text under the rows. In Review of a page, ADR 0251 item 12 also gives a row for each other page whose link to a release row changed.
104. One press of **Write to the File Host** writes each release first and each page after it (ADR 0251 item 7). Each feed keeps its own diff and its own write (ADR 0007). The check box "Send a podping" applies to each of these writes.
105. When the write of the release fails, Studio does not write the page. When the write of a page fails, the release stays written, and Review shows the error of that page. When a write fails, Studio writes no feed after it (ADR 0251 item 8). ADR 0234 item 5 reports the one-sided link.
106. Before Studio adds the link of a new release, it starts a draft of the artist page when the artist page has none. Thus the create of a release does not stop with the error `no_draft` after it made the feed row.

### Rules Of Other ADRs That The Library Replaces

107. ADR 0026 items 5, 8 and 9: an imported file goes into the release folder and stays there. Its address comes from its host (items 20 and 22).
108. ADR 0032 items 4 and 10 to 12: the pending files become library files with no host (item 15). A new release folder gets its path from item 6.
109. ADR 0034 item 3: a different file at the host path gets a new name (item 32), and the upload does not give 409.
110. ADR 0037: the examples of the action role name **Use This Copy** in the place of "Move to hostB" and "Reference".

### Invariants

111. No host operation occurs without a diff that the user saw, or a change that a feed grant of the user covers (ADR 0364 item 48). An upload, a replacement and a deletion are host operations.
112. Studio does not write over a file on a host. Exception: a replaced audio file that keeps its address, with the conditions of [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) items 36 to 40 and 44.
113. Studio does not delete a file on a host while a feed of the library refers to its address.
114. The library XML and the published feed file have the same bytes after each write.
115. A deletion uses the stamp from the inventory.
116. A scan reads no file. A test enforces it.

## Alternatives Considered

The archived ADRs give the alternatives of each rule. These are the important alternatives:

- The library in the Studio data folder. Not chosen by the operator: the user must see the folder and make backups of it.
- Download each file of a published feed before the editor opens. Not chosen by the operator: the user must be able to skip downloads, and a large feed takes minutes.
- A library XML that refers to library paths, and a build of the published file at each write. Not chosen by the operator: the published file is then not the same as the library file.
- Replace a changed file at the same address. Not chosen by the operator: an app or a CDN can keep the bytes from before, and the length in the feed then does not agree.
- Keep the pending files store, and add the library beside it. Rejected: two copies of each imported file, and two sets of records.
- A deletion with no inventory version. Rejected: Studio could delete a file that a different program changed after the scan.
- A staging path on the host, with the upload before the diff. Not chosen by the operator. It writes to a host with no diff that the user saw.
- A removal of each local asset when the option changes. Not chosen by the operator. Studio would then remove the only copy of a file that no host has.
- The removal of the track from the draft at the expiry of a pending file. Rejected: Studio would change a draft when the user did not tell it to.
- Keep the two select menus of the file hosts. Not chosen by the operator: the page continues to have two ways to move.
- Keep the text field for the path of the release folder. Not chosen by the operator: a folder picker is the usual control.
- Keep **Move to {host}** on the copy that the feed uses. Not chosen by the operator: a file then has a second move control.
- Merge records with a draft operation, and change the operation and the draft addresses. Not chosen: the change of a draft that the user has not examined is a larger risk than a short wait.
- A notice on the page Releases for an artist page with changes that are not written. Not chosen by the operator: the user must remember a second write.
- Join a remote row to a local row only by the media host of the draft. Not chosen: the rows of a restored release were on a different host.

## Consequences

- The library needs disk space for each audio file that the user downloads.
- A move of a file to a different host is a change of its placement. The file moves of ADR 0299 item 4 use this method.
- A feed on a host that Studio cannot write, such as Wavlake, can go to a different host. That is a move of the feed file, with `itunes:new-feed-url` (ADR 0325).
- The import route writes into the release folder, not into the store.
- Each write updates the inventory of the hosts that it touched.
- The list of a large host takes time. [ADR 0365](../../adr/0365-file-host-connectors.md) limits the depth and the number of files of a list.
- The data folder of a server with `off` holds the databases, the feed XML, the vault files and a small number of pending files. The backup of the data is small.
- A server user has no master copy on the server. When a host loses a file, the copies of the user are the only copies.
- A move between hosts on a server with `off` reads the file from the source host each time. This is slower, and an S3 or R2 host can charge for the read.
- The core does the removal after a write, the expiry and the removal at the start. The API has the download route of item 79. The UI shows the states of the Files page, the notice, the Settings section and the narrow status line.
- A collection that has duplicate records gets one record for each file again, with no work of the user. A remote row can come one record time later when a host does not answer.
- A move to a host with a copy sends fewer bytes.
- A new release and the link on its artist page go to the file host in one step.
- The tab **Files** of a restored release shows each file once.
- A move plan offers no download that cannot work.
- The three apps use the sort name "Page Order".

## How This Decision Is Checked

Mechanical. Each test below comes from the check section of an archived ADR. Its name or its message can name an archived ADR, and the item map gives the new item.

- A core test: a scan reads no file (`a_scan_reads_no_file` in `crates/core/src/inventory.rs`, item 116).
- A core test: the host of a file is the default host of the release, then the host of the feed (`host_of_uses_the_release_files_host_then_the_feed_host` in `crates/core/src/inventory.rs`, item 21).
- A core test: a host file that changed after the scan stops the deletion with a conflict (`a_host_file_that_changed_after_the_scan_stops_the_deletion_with_conflict` in `crates/core/tests/pipeline.rs`, item 36).
- A core test: after a write, each sent asset has `local` false, its SHA-256 and its `source_url`, and its bytes are not in the release folder (`after_a_write_each_sent_asset_has_no_bytes_but_keeps_its_hash_and_address` in `crates/core/tests/assets.rs`, item 70). With assets held, a write keeps the bytes (`with_assets_held_a_write_keeps_the_bytes`).
- With `on`, the tests of the archived ADR 0035, ADR 0036 and ADR 0038 pass with no change.
- A core test: a pending file keeps its bytes at 6 days and loses them at 8 days, the draft keeps its address, and the write refuses with `file_missing` (`a_pending_file_keeps_its_bytes_at_6_days_and_loses_them_at_8_days`, items 73 and 75).
- A core test: with `off`, the removal function of the start removes the bytes of an asset with a host copy of the same SHA-256. An asset with no host copy keeps its bytes. The test calls the removal function, and no test starts Studio for this rule (`the_start_removes_an_asset_with_a_host_copy_and_keeps_an_asset_with_none`, items 77 and 78).
- A core test: a copy to a different host leaves no file in `incoming/`, also after a failure (`a_copy_to_another_host_leaves_no_file_in_incoming_also_after_a_failure`, item 71).
- An API test: with `off`, the download routes and the folder scan give 403 `not_on_server` (`with_off_the_download_routes_and_the_folder_scan_give_403_not_on_server` in `crates/api/src/tests.rs`, ADR 0204 item 22).
- An API test: the download route sends the bytes of a file from its host, and writes no file (`the_download_route_sends_a_file_from_its_host_and_writes_no_file`, item 79).
- Node tests: the Files page model gives the status of each state, the texts of the notices, the rows of the section "Files on this server" and the condition of "Download to This Device" (`crates/api/ui-tests/assets.test.mjs`, items 74, 75, 77, 79 and 81).
- A core test: the default path for an artist release, a label release and a release with no artist, and a name in use (`default_release_folder_uses_artist_label_other_and_unique_names` in `crates/core/src/library.rs`, items 6 and 7).
- A core test: a move of a release folder keeps the files, the records and the name of the feed XML. A folder outside the library is refused and changes nothing (`library_folder_move_keeps_files_records_and_feed_xml_name`, items 10 and 57). The start of a library moves no existing release folder (`opening_a_library_does_not_move_an_existing_release_folder`, item 11).
- A core test: the levels of a release give the artist and the parent label, and a rename moves no folder (`release_levels_give_artist_and_parent_label_and_renames_move_no_folder` in `crates/core/tests/publisher.rs`, items 8 and 12).
- API tests: the release files show their library paths, and a folder move gives its refusals (`release_files_show_library_paths_and_library_folder_move_refusals`). The folder browser lists one level and makes a folder (`the_library_folder_browser_lists_one_level_and_makes_a_folder`, item 56).
- Node tests: the Files page gives two text rows for the file hosts and no select menu, and "What moves" has its three values (`crates/api/ui-tests/releasemove.test.mjs`, items 43 and 44, ADR 0299 item 76).
- Node tests: the release folder row gives only its path, also away from the standard path. A server without library assets has no row (`crates/api/ui-tests/libraryfolder.test.mjs`, items 47 and 49).
- Node scan tests: the code of the copy in use has no button before its `return html`, and the test does not examine the row that it returns. Each other copy has **Use This Copy** and **Delete**, and a pending copy can become the copy in use. The editor has no "Move to " button, no select menu "File host of this file" and no operation `move` (`crates/api/ui-tests/filecopies.test.mjs`, items 39 to 42).
- API tests: a move of only the feed file moves no release file. A move of only the media files keeps the feed file and sets the default. The plan of a move of the media files with no file to move changes the default. That test examines the plan, not the default after the move (`a_move_of_only_the_feed_file_moves_no_release_file`, `a_move_of_only_the_release_files_keeps_the_feed_file_and_sets_the_default` and `a_move_of_the_release_files_with_no_file_to_move_changes_the_default`, items 45 and 46).
- An API test: **Copy to {host}** and then **Use This Copy** on the pending copy give one copy (`use_this_copy_on_a_pending_copy_adds_no_second_copy`, item 40).
- An API test: only the router of the desktop app has the route of the folder dialog. The router of `studio-desktop` and the router of one workspace give 404 (`only_the_desktop_app_router_has_the_system_folder_dialog_route`, item 55). With no typed folder, the dialog starts at the library folder (`the_folder_dialog_starts_at_the_library_folder_with_no_typed_folder`, item 54).
- A core test: the migration clears the host of each library file, and keeps the source address (`the_file_host_migration_clears_overrides_and_keeps_the_source_address` in `crates/core/src/collection.rs`, item 21).
- A core test: a failed read of a host adds no remote row, and the next call adds it (`a_failed_read_of_a_host_adds_no_row_and_the_next_call_adds_it` in `crates/core/src/remote.rs`, ADR 0204 item 1).
- A core test: two records of one file become one, unless a draft operation names the newer record (`two_records_of_one_file_become_one_unless_a_draft_operation_names_the_newer` in `crates/core/src/folder_scan.rs`, items 84 and 86).
- An API test: a move to a host with a copy of a file sends no upload. The plan counts the file on the target, and it gives a hold operation for the old copy (`a_move_to_a_host_with_a_copy_of_a_file_sends_no_upload`, items 87 and 88).
- Core tests: a remote row at the planned address on a second host, or at the address of a copy, joins the local row. A remote row that a draft operation names stays (`a_remote_row_at_the_planned_address_on_a_second_host_joins_the_local_row`, `a_remote_row_at_the_address_of_a_copy_joins_the_local_row` and `a_remote_row_that_a_draft_operation_names_stays` in `crates/core/src/remote.rs`, items 85 and 86). The archived ADR 0231 asked for an extension of `a_deleted_feed_makes_no_remote_rows_and_the_restore_gives_its_path_again`. That test does not examine the join, and the tests of `remote.rs` examine it.
- A core test: `download::source_of` gives none for an address on a connected host with no copy (`an_address_on_a_connected_host_with_no_copy_has_no_source` in `crates/core/src/download.rs`, item 89).
- Node and API tests: the plan texts of items 89 and 90 (`releasemove.test.mjs`, and `the_plan_does_not_download_a_file_that_is_gone_from_its_file_host` and `the_plan_sends_a_file_with_no_copy_on_a_file_host_from_the_library` in `crates/api/src/tests.rs`).
- A Node test: the confirmation of **Restore the Hosted Copy** exists and is destructive. In `editor.js`, the text `CONFIRMS.restoreHostedCopy` comes before the restore action. The test does not examine the call of `askConfirm` (`restore the hosted copy is destructive and asks first (ADR 0195)` in `crates/api/ui-tests/confirms.test.mjs`, items 92 to 96). The scan tests of ADR 0193 examine the place of the button.
- A Node test: a feed with a done delete gives the notice with only **Put the File Back**. A feed with no delete gives no notice, and `app.js` calls `deletedNotice(feed)`. The test does not examine the position of the call (`ADR 0284 items 8 and 9: a deleted feed notice offers only restore` in `crates/api/ui-tests/feeddelete.test.mjs`, item 97).
- Node tests: `feedWords('Release')` gives the group title "Releases", and `app.js` has the sheet `AddFindSheet` (`the add forms use their own Music Index search sheet` in `crates/api/ui-tests/people.test.mjs`). `searchFeedWords` gives the type label and the artist of a result row (`the search line uses the kind and artist when available` in `crates/api/ui-tests/addfeeds.test.mjs`). The first test also examines that the sheet of a new release has the group title "Releases" (item 99).
- A Node test: the parent choices of a new release have artist pages only (`ADR 0231 item 6: the parent choices of a new release have artist pages only` in `crates/api/ui-tests/welcome.test.mjs`, item 102).
- An API test: the create of a release with an artist page that has no draft makes the link and gives no `no_draft` (`a_new_release_starts_the_draft_of_a_written_artist_page`, item 106).
- An API test: the diff of a new release names its artist page, and the two writes leave no change (`the_diff_of_a_new_release_names_its_artist_page_and_two_writes_leave_no_change`, item 103).
- Node tests: the rows of the pages are on and locked, the release is written first and each page after it, a failed release write gives no page write, and a failed page write keeps the release written and names the page (`crates/api/ui-tests/writeresult.test.mjs`, items 103 to 105). The archived ADR 0231 asked for an API test of the failed writes. The Node tests examine `writeInOrder`, which does the writes.
- The commit checks pass.

No test examines the text of items 1 to 3, 18 to 20, 24 to 29 or 59 to 64 as one set. The archived ADR 0035 and ADR 0036 had no check section. No test examines the name of item 100, because no menu shows it.

Visual (the agent session with screenshots, then the operator):

- The Files page states of a server with `off`: the seven screens of the mockups of the archived ADR 0105, in the two themes, at 1100 px and at 390 px with touch.
- The row "Release folder" in the light and the dark theme, at the desktop width and at 390 px.
- The Files page at 1280 px and at 390 px, in the light and dark themes. Show the folder at the standard path and away from it. At 390 px, no button covers text.
- The Files page and the sheet of **Change…** at 1280 px and at 390 px, in the light and dark themes. Show the folder browser of item 56, and a file with two copies.
- A screenshot of the confirmation of **Restore the Hosted Copy**, if the walk data has a changed file. If it has none, the test of item 96 is the check, and the task says so.
- Walk screenshots at 1280 px and 390 px of the notice of a deleted release, Review of a new release with the check box, and the move plan of items 89 and 90.

Human, by the operator. The review files and the [operator human checks](../../runbooks/operator-human-checks.md) give the state of each gate:

- On `studio.musicindex.org`, add a track from a phone, write the draft, and make sure that the server has no copy of the audio. Then save the file with "Download to This Device". The [walk of the older human tests](../../reviews/2026-11-14-open-older-human-tests.md) gives this gate as steps C2 and E3. This gate is open (task 070).
- A move of a real release folder, and the files open in the release afterwards. This gate passed on 2026-11-12, in the [human checks of 2026-11-11](../../reviews/2026-11-11-local-human-test-findings.md), row "Move of a real release folder" (task 105).
- Move a test release with each value of "What moves". This gate passed on 2026-11-12, in the same review, the four rows "Move with …" and "The same move again" (task 113).
- In the desktop app, discard the draft of "HeyCitizen's Test Album" and restart. The **Files** page shows no " 2" names. Then move "Feed and media files" to `bastone`. Review shows no upload of a media file and no spare copy, and the feed uses the address of each copy on `bastone`. This gate passed on 2026-11-12, in the same review, row "The same move again, on `75bb66e`" (task 115).
- In the AppImage, **Choose Folder…** opens the folder dialog of the system. A folder in the library moves the release folder. A folder that is not in the library gives the cause. This gate is open. The phase plan and the status of task 116 give it as open.
- In the desktop app, change a local audio file of a hosted feed. Select **Restore the Hosted Copy…**. A confirmation opens. **Cancel** keeps the changed file. This gate passed on 2026-11-13 on the desktop with a local build. The status of task 132 and the [rc.22 notes](../../releases/0.1.0-rc.22.md) record it.
- Make a release on the real collection and write it with the check box on. The pencil mark of the artist page goes. This gate passed on 2026-11-20, in the [rc.29 human check](../../reviews/2026-11-20-rc29-human-check.md), section "Desktop Check Of The Commits Up To 2d4fb25", steps 2c to 2e.
- The tab **Files** of "new Feed" after the first start of the new binary shows each file once. This gate passed on 2026-11-20, in the same section, step 3. The repair of item 91 passed in steps 4 and 5.

## Item Map

The map gives the item of this ADR for each item of the nine ADRs. "Changed" names the subsequent ADR that gave a change to the item. "None" gives the cause and the owner of a rule that is not live, or the current ADR that restates it.

| Archived item | New item |
| --- | --- |
| ADR 0035 items 1 to 3 | 1 to 3 (item 1 changed: ADR 0204 item 25, the library on the server. Item 2 changed: ADR 0105 item 4, the host is the master with `off`) |
| ADR 0035 item 4 | None. ADR 0204 item 25 answers it: the library of a user is `library/` in the user folder |
| ADR 0035 items 5 to 8 | 26 to 29 |
| ADR 0035 items 9 and 10 | 24 and 25 |
| ADR 0035 item 11 | 18 |
| ADR 0035 item 12 | 19 (changed: ADR 0180 items 15 and 17, a file goes to a different host through a copy) |
| ADR 0035 item 13 | 20 |
| ADR 0035 item 14 | 30 |
| ADR 0035 item 15 | 31 (changed: ADR 0043 items 7 to 9, the confirmation of the new files) |
| ADR 0035 items 16 and 17 | 32 and 33 |
| ADR 0035 item 18 | 59 |
| ADR 0035 items 19 and 20 | 60 and 61 (changed: ADR 0283 item 22, a move from a read-only feed) |
| ADR 0035 item 21 | 62 (changed: ADR 0204 item 21 and ADR 0255 item 18, Stophammer reads the podping) |
| ADR 0035 item 22 | 63 |
| ADR 0035 item 23 | 64 |
| ADR 0035 "Rules That This ADR Replaces", ADR 0009 item 1 | None. ADR 0299 item 1 restates it |
| ADR 0035 "Rules That This ADR Replaces", ADR 0026, ADR 0032 and ADR 0034 | 107 to 109 |
| ADR 0035 Status, "until Phase 7" | None. Phase 7 is complete |
| ADR 0035 invariants | 111 to 114 |
| ADR 0035 open question, the download limits | None. ADR 0036 item 17 answered it, in item 65 |
| ADR 0035 Consequences | Consequences, the first three entries |
| ADR 0036 item 1 | 4 (changed: ADR 0223 item 10, **Choose Folder…** in the desktop app) |
| ADR 0036 item 2 | 6, 7 and 9 (changed: ADR 0167 items 1 and 2, the path of a new release folder) |
| ADR 0036 item 3 | 5 |
| ADR 0036 items 4 and 5 | 14 and 15 |
| ADR 0036 items 6 and 7 | 16 and 17 |
| ADR 0036 item 8 | 21 (changed: ADR 0180 item 17, no host of its own) |
| ADR 0036 items 9 and 10 | 22 and 23 |
| ADR 0036 item 11 | 37 |
| ADR 0036 item 12 | 38 and 42 (changed: ADR 0180 items 14 to 16, **Use This Copy** and no "Move" for one file. ADR 0283 items 80 to 89, a move keeps the old files) |
| ADR 0036 item 13 | 34 |
| ADR 0036 item 14 | 35 |
| ADR 0036 item 15 | 31 (changed: ADR 0043 items 7 to 9, the confirmation of the new files) |
| ADR 0036 item 16 | 36 |
| ADR 0036 item 17 | 65 |
| ADR 0036 items 18 and 19 | None. The milestones of Phase 7 are complete |
| ADR 0036 invariants | 111 and 113 to 116 |
| ADR 0036 Consequences | Consequences, the fourth to sixth entries |
| ADR 0105 items 1 to 3 | 66 to 68 |
| ADR 0105 items 4 to 7 | 69 to 72 (item 5 changed: ADR 0043 items 7 to 9, through item 31) |
| ADR 0105 items 8 to 11 | 73 to 76 |
| ADR 0105 items 12 and 13 | 77 and 78 |
| ADR 0105 item 14 | None. ADR 0204 item 22 restates it, and item 79 cites it |
| ADR 0105 items 15 and 16 | 79 and 80 |
| ADR 0105 items 17 to 19 | 81 to 83 |
| ADR 0105 item 20 | None. ADR 0204 item 43 restates it, and item 81 cites it |
| ADR 0105 Consequences | Consequences, the seventh to tenth entries |
| ADR 0167 item 1 | 6 (the levels of the archived ADR 0088 are the levels of the Catalog of ADR 0345) |
| ADR 0167 item 2 | 7 |
| ADR 0167 item 3 | 8 (the left panel is the Catalog of ADR 0345) |
| ADR 0167 item 4 | 9 |
| ADR 0167 item 5 | 47 (changed: ADR 0177 item 5 and ADR 0180 item 4, the row "Release folder" in the section "On this computer") |
| ADR 0167 item 6 | 52 to 58 (changed: ADR 0180 items 5 to 11, the folder sheet) |
| ADR 0167 item 7 | None. ADR 0180 item 4 removed the default path and **Move to Default** from the row, in item 47 |
| ADR 0167 item 8 | 10 |
| ADR 0167 item 9 | 11 |
| ADR 0167 item 10 | 12 (changed: ADR 0180 item 4, the row has no **Move to Default**) |
| ADR 0167 item 11 | 13 |
| ADR 0167 item 12 | 49 (changed: ADR 0177 item 8, no section "On this computer") |
| ADR 0177 item 1 | 43 (changed: ADR 0180 item 1, the name "Media files") |
| ADR 0177 item 2 | 44 |
| ADR 0177 item 3 | None. ADR 0299 item 76 restates it, with the values of ADR 0180 item 2 |
| ADR 0177 item 4 | 45 |
| ADR 0177 item 5 | 47 (changed: ADR 0180 item 4, the row name "Release folder") |
| ADR 0177 item 6 | None. ADR 0180 item 4 removed the line and the button, in item 47 |
| ADR 0177 item 7 | 48 |
| ADR 0177 item 8 | 49 |
| ADR 0177 item 9 | 50 |
| ADR 0177 item 10 | 51 (changed: ADR 0180 item 3, the name "Old files to delete") |
| ADR 0177 Consequences | 46 |
| ADR 0179 items 1 and 2 | None. ADR 0204 item 1 restates them |
| ADR 0179 item 3 | 84 and 85 (changed: ADR 0231 item 12, a remote row joins its local row) |
| ADR 0179 item 4 | 86 (changed: ADR 0231 item 13, a draft operation on a remote row) |
| ADR 0179 items 5 and 6 | 87 and 88 |
| ADR 0179 Consequences | Consequences, the eleventh and twelfth entries |
| ADR 0180 item 1 | 43 |
| ADR 0180 item 2 | None. ADR 0299 item 76 restates it |
| ADR 0180 item 3 | 51. ADR 0299 item 83 restates the name |
| ADR 0180 item 4 | 47 |
| ADR 0180 item 5 | 52 |
| ADR 0180 item 6 | 53 |
| ADR 0180 item 7 | 54 (changed: ADR 0277 items 97 to 99, the start folder of the dialog) |
| ADR 0180 item 8 | 55 (changed: ADR 0223 item 10, the first-run library sheet also opens the dialog) |
| ADR 0180 items 9 to 11 | 56 to 58 |
| ADR 0180 item 12 | 49 |
| ADR 0180 items 13 and 14 | 39 and 40 |
| ADR 0180 items 15 and 16 | None. ADR 0299 item 82 restates them, and item 40 cites it |
| ADR 0180 item 17 | 21 and 41 |
| ADR 0180, the change of ADR 0037 | 110 |
| ADR 0180, the change of the archived ADR 0124 item 3 | None. ADR 0277 item 105 restates it |
| ADR 0180 Consequences | 42, 46, 52 and 45 |
| ADR 0195 items 1 to 5 | 92 to 96 |
| ADR 0231 item 1 | 97 (changed: ADR 0284 items 8 and 9, only **Put the File Back**) |
| ADR 0231 item 2 | 98 (changed: ADR 0284 item 1, no Retire block after a done delete) |
| ADR 0231 item 3 | 99 |
| ADR 0231 item 4 | 100 (changed: ADR 0295 item 72, no sort menu on the group Releases) |
| ADR 0231 item 5 | 101 |
| ADR 0231 item 6 | 102 |
| ADR 0231 item 7 | 103 (changed: ADR 0251 items 1 to 6 and ADR 0234 item 3, a row for each linked feed, on and locked) |
| ADR 0231 item 8 | 104 (changed: ADR 0251 item 7, the release first and the pages after it) |
| ADR 0231 item 9 | 105 (changed: ADR 0251 item 8 and ADR 0234 item 4, each write) |
| ADR 0231 item 10 | None. ADR 0234 item 3 and ADR 0251 item 4 lock the check box on, so no write has the check box off |
| ADR 0231 item 11 | 106 |
| ADR 0231 item 12 | 85 |
| ADR 0231 item 13 | 86 |
| ADR 0231 item 14 | 86. It was the effect of items 85 and 86 on the rows of a restored release |
| ADR 0231 items 15 and 16 | 89 and 90 |
| ADR 0231 item 17 | 91 |
| ADR 0231 Consequences | Consequences, the last four entries, and item 97 for the notice of a deleted release |
