# ADR 0384: Library And File Operations

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0287](../archive/adr/0287-library-and-file-operations.md), Library and file operations.
- Supersedes: [ADR 0342](../archive/adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md), Release feed placement and import names.
- Supersedes: [ADR 0352](../archive/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md), Missing files, address changes and the Files sheet.

## Context

Studio keeps a library record for each file of a feed. The library can hold the file bytes. File hosts hold copies for publication.

Studio uses the library records and the host inventory to plan writes, moves and deletions. The release Files page shows the files of one feed. The Files sheet serves one file host. The feed check reports missing files.

## Decision

### The Library

1. In the desktop shell, the user selects a library folder, for example `~/Music/Studio`. The library has one folder for each release and each publisher feed. Each folder holds the feed XML and the local media files. For the server library path, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 4 and 5.

2. The library is the master. A host has copies of library files. On a server with `--hold-assets off`, the host is the master of each file (item 69).
3. The collection records each library file: its path in the library, its size, its SHA-256, and each host that has it, with the host path and the public address.

### Library Setup

4. At the first start with the library, the sheet proposes `~/musicindex/studio`. Studio makes the selected folder, writes a test file and removes it. Studio keeps the path in `settings`. For the path field and **Choose Folder…**, see [ADR 0377](0377-recipients-wallets-and-splits.md) item 81.

5. Studio saves the hosted feed XML to the release folder after each write and after a safe read. The collection keeps the draft. For a feed with no file host, a read keeps a folder copy with the same bytes. It also keeps a copy that Studio wrote, or a folder copy with an edited draft. If these exceptions do not apply, a read saves the hosted bytes when there is no draft or the draft has no edits.

    Studio shows no message when a safe read updates the folder file. A draft with edits keeps its base.

    When the folder copy equals the last written XML and differs from the hosted version, draft open gives `folder_copy_not_uploaded`. The notice is "Your release folder has a copy of this feed that Studio wrote and you did not upload. The hosted file is different." The step is "Select Keep My Copy or Use the Hosted File."

    - **Keep My Copy** reads the hosted file. It starts the draft with the folder copy and uses the hosted bytes and version as its base.
    - **Use the Hosted File** is primary. It reads the hosted file, keeps a snapshot of the folder copy and starts the draft from the hosted bytes. It puts those bytes into the release folder.

    A folder copy that differs from both versions gives `folder_not_read`. The step is "Read the feed again with Read Again on the page, then do the change again."

    With these errors, Studio starts no draft. The toolbar shows "No edits in Studio".

### The Release Folder

6. A new release folder gets a path from the Catalog levels. See [ADR 0383](0383-catalog-and-overview.md) item 41.

    - For a release of an artist, use `<library>/<artist>/<release title>/`.
    - For a release of an artist on a label, use `<library>/<label>/<artist>/<release title>/`.
    - For a release with no artist, use `<library>/Other/<release title>/`.
7. The core makes each part of the path from the title. It removes path separators and each character that the file system refuses, and it keeps the other characters. An empty part becomes "Untitled". When a folder of that name is in use, it adds ` 2`, ` 3` and so on.
8. A release with more than one artist or label uses the first artist and the first label of the Catalog.
9. The feed XML keeps its file name in the release folder, for example `my-album/my-album.xml`. See item 117 for the names of new feed files on a host.

10. A change of the folder moves the files of the release. The library records keep their files. A move that fails changes nothing.
11. An existing release folder stays where it is. No start of Studio moves it.
12. A rename of an artist or a label moves no folder.
13. A move of the folder changes no feed and no host. It changes only the library on this computer.

### The Records

14. The collection has these records:

    - `settings` has one row for each setting, with a key and a JSON value.
    - `feeds.folder` holds the release folder. `feeds.files_connector_id` holds the default file host. `feeds.connector_id` and `feeds.path` hold the host and path of the feed XML.
    - `library_files` records the path in the release folder, size, SHA-256, media type and source address. `local` is `true` when the library has the bytes.
    - `host_files` records each file that Studio saw on a host, with the path, size, version and SHA-256 when known. The row refers to a library file with the same SHA-256 when one exists.
    - `draft_operations` records each host operation in the draft, including a copy of a library file to a host and a deletion.

15. An import puts the file into its release folder immediately and records it in `library_files`. See item 108 for the earlier pending files.

### The Inventory

16. Studio calls `Connector::list` for each host that supports it at startup and when the user asks. Studio also lists such a host when the user adds it, and after each write that changed files on it. The list gives the size and stamp. A stamp can use size and modification time or an `ETag`. Studio records each file in `host_files`.

    Studio gets the SHA-256 only when the size agrees with a library file. It keeps that hash while the stamp stays the same.

    For the list limits and the refusal to add an unreadable root, see [ADR 0365](0365-file-host-connectors.md) items 12 and 15.

    The refusal code for the unreadable root is `folder_unreadable`. After an add, the sheet says that Studio added the host. It names the skipped folders and says that Studio does not look in them. **Find Other Feeds** gives the same report. The route gives the count and applies the same path limit as for deep folders. See [ADR 0383](0383-catalog-and-overview.md) items 116 and 141 to 143.

17. A feed uses a host file when it names the public address of that file in an enclosure, a `podcast:source`, an image or a `podcast:transcript`. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 67 for the remote library record.

### Hosts And Placement

18. The user can configure as many file hosts as necessary through connectors. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 1 to 7, 9 and 10 for the picker and forms.

19. Each release and publisher feed has a default file host for media and a host for the feed XML. To use a file on a different host, use **Copy to {host}** and **Use This Copy** (item 40).

20. A new release uses the path of the host layout. For placement of new and replacement files of an existing release, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 32 to 38 and 69.

21. A library file uses the default host of its release, or the feed host if the release has no media host. The library file has no host of its own. A migration cleared each earlier library file host. A file that the feed uses on a different host keeps that copy and address.

22. The address of a library file on a host uses the public address of the host and the path from item 20. If the inventory has a different file at that path, Studio uses the hash name of item 32.

23. The draft refers to the address. An address that has no host file with the same SHA-256 is an upload in the diff.

### The Feed XML

24. The library XML has public addresses and has the same bytes as the published feed after a write. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 25 for the XML writer.

25. When a file goes to a different host, Studio changes its address in the library XML through the draft and the diff.

### Feeds That Are Published

26. When the user adds a published feed, Studio makes a release folder and saves the feed XML. For remote file records and the download offer, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 67 to 73.

27. Each download is optional. A file with no local copy keeps its remote address. The Files page shows it. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 67, 72 and 73.

28. Studio downloads a remote file only when an operation needs its bytes. Studio asks the user first. This rule applies to a move, a copy and a change of name. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 79.

29. The editor opens immediately. Downloads continue in the background, two files at a time. The Files page of each feed shows download progress. For the progress of each file, resume and the enclosure length check, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 74 to 78.

### Writes To Hosts

30. Review lists the uploads, replacements and deletions that a feed write needs. Studio applies them only with the approved write. See [ADR 0369](0369-review-and-write.md) items 1 to 4 and item 111 of this ADR.

31. For the order of uploads, copies, XML, confirmation and deletion, see [ADR 0365](0365-file-host-connectors.md) items 19 to 21. For old copies from a move, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 80 to 94 and 152.

32. A changed library file gets a new name on its host, subject to item 112. Studio adds the first 8 hexadecimal characters of the SHA-256 before the extension, for example `01 Song.3f9a2c1d.mp3`. Studio changes the address in the feed. A first upload uses the imported name from items 120 to 123.

    For a replacement at a new address, the draft proposes deletion of each earlier hosted copy that no feed or draft uses. For exceptions, confirmation and **Undo**, see [ADR 0371](0371-tracks-audio-files-and-dates.md) item 42. Item 131 gives the deletion of an old copy after an address move.

33. Studio deletes a file on a host only when no feed of the library refers to its address.
34. Studio refuses to delete a host file while a library feed uses its address. The diff names each feed. The refused row shows "Not deleted" with a triangle and the Warning color. It has a Warning style and has no alert.

    - For a pointer file, the text is "Studio does not delete this file. It tells the apps the new address of the feed."
    - For a file that feeds use, the text is "Studio does not delete this file. These feeds use it: {titles}".
    - **Undo** removes the refused deletion from the draft.

    See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 138 and musicindex ADR 0068 R-STATUS-1.

35. The diff lists the XML change, the host and size of each upload or copy, and the host of each deletion. A value uses the usual text color. A value is an address, a path or a host name. Labels and notes use the muted color. A feed move shows "From" and "To" with their addresses.

    The host name goes on its own line below its address. The UI shows the earlier host name only if the diff supplies it.

36. The connector gives the size and stamp with `stat(path)`. Studio calls `delete(path, stamp)` with the inventory stamp. This prevents deletion of a file that changed after the scan.

### User Operations On Files

37. The release page has a "Files" page. It shows each library file and each copy of it on each host. It also shows each host file of the release folder that is not a copy of a library file.
38. The user can do these operations. Each one changes the draft or adds a draft operation, and the write does it:
    - **Use This Copy** (the operation "Reference"): put the address of a copy in the feed, and remove the current address.
    - Dereference: remove an address from the feed.
    - **Copy to {host}**: put a library file on a different host, with no change of the feed.
    - **Delete**: remove a copy from a host.

    A move of a release keeps the old files until the user reviews their deletion ([ADR 0382](0382-feed-moves-retirement-and-copies.md) items 80 to 89).

### The Copies Of One File

39. The copy that the feed uses shows "Used by the feed". It has no button.
40. Each other copy has **Use This Copy** and **Delete**. **Use This Copy** replaces the current address in the feed with the address of that copy. [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 82 gives the move of one file in two steps: **Copy to {host}**, then **Use This Copy**.
41. A file row has no select menu "File host of this file" (item 21).
42. The Files page has no entry point for the operation "Move" on one file. A user who wants one file on a different host makes the two steps of item 40, and Review shows each step.

### The Files Page

43. The Files page starts with the section "File hosts". The row "Feed file" gives the name of the file host and the feed address. The row "Media files" gives the name of the default file host of the release. These rows show text, and they have no select menu.
44. **Move This Release…** is the only move control on the release Files page. The section also has **Scan the File Hosts**. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 76 for "What moves". The Files sheet of a file host has its own controls (items 136 to 147).

45. A move of the media files also changes the default file host of the release (item 21, [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 79). It also moves a file that had its own host before the migration of item 21.
46. To change only the file host of new files, the user moves the media files. A release with no file on the earlier file host moves no file, and only the default changes.
47. Below "File hosts", the section "On this computer" has one row, "Release folder". It shows the path of the release folder and **Change…**. The same row shows for the standard path and a different path. It omits "Not in the standard folder" and "Move to Standard Folder".
48. The section "On this computer" also has **Scan the Library Folder**.
49. A server with `--hold-assets off` gives the user no library folder control. The release Files page omits "On this computer" and "Release folder". The folder can hold XML and pending files under items 68 and 73.

50. At a narrow width, the buttons of a row go below the text of the row. A button does not cover text.
51. The section "Old files to delete" is below "On this computer". See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 83.

### The Folder Sheet

52. **Change…** opens a sheet with the current path, **Choose Folder…** and **Default**. **Default** puts the standard path of item 6 in the sheet. The user then sees the path before the move.
53. The sheet shows the selected path, and **Move the Folder** moves the release folder to it. **Cancel** closes the sheet with no change.
54. In the desktop app, **Choose Folder…** opens the operating system folder dialog. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 97 to 99 for its start folder.

55. Only the desktop app router has `POST /api/v1/choose-folder`. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 5, 104 and 105 for access, the route and the command restriction. The router of `studio-desktop` and the router of `studio-server` do not have this route. The dialog returns the selected path or no path after **Cancel**. The user opens it with **Choose Folder…** from the library setup and release folder sheets and from the desktop folder fields of "Upload it yourself". See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 5 to 7 for those fields.

56. `studio-desktop` in a browser and a server that holds assets show a folder browser in the sheet. It shows the folders of the library folder, one level at a time, and it has **New Folder**.
57. The core refuses a selection outside the library folder and gives the cause. The system dialog can select such a folder.
58. The sheet has no text field for the path and no select menu "Folders in the library".

### A Move Of The Feed XML

59. A feed XML move keeps its permanent `podcast:guid`. For a placeholder GUID, see [ADR 0381](0381-the-start-and-the-add-pages.md) item 19 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 9.

    Studio writes the new self link when the destination has a stable feed address. For a `manual` host, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 6, 9 and 10. A hosted file keeps its own record. See items 8, 21 and 25 of that ADR.

60. If the source host can set an HTTP 301 redirect, Studio redirects the earlier address to the new address. A read-only source gets no redirect. For the connectors and the write sequence, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 86 and 87 and [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 22, 41 and 50.

61. If the source host cannot redirect and Studio can write to the earlier address, Studio writes the last feed there with `itunes:new-feed-url`. For pointer file protection, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 87 and 88. For a read-only, expired temporary or `manual` source, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 22, 41 and 68.

62. The move uses one diff. For the announcement and the use of podping by Stophammer, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 18 and 22 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 89.

### The Move Into The Library

63. At the first start with a library, Studio asks for its folder. Each connected folder becomes a file host. Each feed gets a release folder as in items 26 to 29. Studio keeps each hosted file at its address and changes no feed. It puts each pending file into its release folder.

### Changes Outside Studio

64. Studio shows differences between the folder and its records and waits for the user’s selection. For the startup scan, the scan on request and the choices, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 81 to 84.

### Download Limits

65. The defaults of `download_max_file_bytes` and `download_min_free_bytes` are 2 GiB each. For refusals, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 77.

### Servers With And Without Local Assets

66. The server flag is `--hold-assets off|on`, with `off` as the default. With `on`, the server keeps a library as in items 1 to 65. An artist who operates a personal server can use `on`.

67. The library on the desktop remains the master on the user’s computer.

68. An audio file or image of a release folder is an asset. The feed XML stays in the release folder with `on` and `off` (item 5).

### Without Local Assets: The Host Is The Master

69. With `off`, the host of a file is its master. A library file with `local` set to `false`, a SHA-256 and a copy on a host is the usual state of a written file.
70. After confirmation, Studio removes the local bytes of each asset that the write sent. The row keeps its SHA-256, size and the copy address as `source_url`. Studio sets `local` to `false`.

    When **Use It Anyway** accepts different hosted bytes, the library keeps its own bytes. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 8 and 21.

71. A copy or a move to a different host reads the file from its source host through the connector. The bytes stay in a temporary file in `incoming/` during the operation. Studio removes the temporary file after the operation, also after a failure.
72. A lossless import ([ADR 0371](0371-tracks-audio-files-and-dates.md)) makes its files in `incoming/`. The new files are then pending files (item 73).

### Without Local Assets: Pending Files

73. A pending file is an asset that an upload, an import or a replacement ([ADR 0371](0371-tracks-audio-files-and-dates.md)) gave, and that no write has sent. It stays on the server until the write that sends it. It stays for a maximum of 7 days from the import.
74. The Files page shows the status "Waits for the write" and the date of the removal for each pending file. The sheet "Add tracks" tells the user that the server keeps the files only until the write, for a maximum of 7 days.
75. After 7 days, Studio removes the bytes. Studio makes no change to the draft. The draft keeps the address. The Files page shows "Removed from this server" and **Add the File Again**. A write gives 409 `file_missing` until the user adds the file again. For files in an open manual upload session, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 25.

76. Studio examines the pending files at the start and each hour, as it does for uploads ([ADR 0371](0371-tracks-audio-files-and-dates.md) item 48).

### Without Local Assets: Files That No Host Has

77. A local asset that no host has, with the same SHA-256, stays on the server. The Files page shows "On this server only" with an error notice. The user can write the draft, or download the file.
78. Studio examines each local asset when the mode changes from `on` to `off`, and at each start with `off`. It removes the local bytes of each asset that a host has with the same SHA-256. The inventory of items 16 and 17 gives the copies. Each other asset stays, as item 77 says.

### Without Local Assets: Downloads And The Interface

79. Each file on the Files page has "Download to This Device". The browser saves the response from a media ticket. Studio streams local bytes or the hosted copy, with no disk copy. See [ADR 0372](0372-artwork-and-file-fields.md) item 51 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 80.

80. To keep a full local library, the user uses Studio desktop with "Download All". The user guide says this.
81. With `off`, the Files page starts with "This server keeps no audio and no images." The Settings section "Files on this server" uses the `limits` tier. It gives the audio and image rule, the XML, draft and version rule, and the space in use. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 61 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 59.

82. At 760 px or less, the status of a file is on a second line of its row, below the name. The status is the most important information of the row.
83. The review sheet tells the user that Studio removes its copies of the sent files after the write.

    The core removes local asset bytes after a write, at expiry and at startup. The API provides the download route of item 79. The UI shows the file states, notices, Settings section and narrow status line.

### One Record For Each File

84. Two library records of one release with the same SHA-256 and the same size are one file. Studio keeps the older record and removes the newer record. It also removes the file of the newer record from the release folder when that file has the same SHA-256.
85. Studio joins a remote row to a local row of the same release when the remote address is on a connected host. The address must be the planned address of the local file on that host, or the address of a copy. Studio puts the address on the local row and removes the remote row.

86. Studio joins the rows at each record time, including startup. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 70. When a draft operation names the newer duplicate or the remote row, Studio keeps both rows. The Files page shows them.

87. If the target host has a copy, the move uses its address and sends no upload of that file. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 80 for the old copies.

88. Review shows this file in the row of the files that are on the new host.

### A Move Plan And A File That Is Gone

89. A remote file with an address on a connected host and no copy there has no download source. `download::source_of` returns none. The plan says "Not on {host}. Studio cannot download it." The move skips the file. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 78.

90. A file that item 85 joins to a local row moves from "The library". The plan says "Not on a file host. Studio sends it from the library."

    When a move copies no file and keeps no earlier file, the plan shows "Old files" with "None. No waiting time." Studio omits this row when `nothing_to_move` is `true`.

91. This number has no rule. The repair of the collection after rc.29 is complete.

### Restore The Hosted Copy

92. Each feed file that changes in the release folder has a row in the list of library changes. The button is **Restore the Hosted Copy…**. The ellipsis shows that confirmation follows. With no hosted copy, Studio disables this button. The row says "No copy on a file host". See musicindex ADR 0080 R-ACT-3 item 3.

93. The button uses the destructive style and is first in its row, before **Use the New File**. See musicindex ADR 0080 R-ACT-3 item 1 and musicindex ADR 0064 R-ACT-8.

94. A click opens a confirmation through `askConfirm`, from the entry of `CONFIRMS` in `crates/api/ui/confirms.js`. The text says that Studio removes the changed local file. The confirmation button is **Restore the Hosted Copy**.
95. A button that overwrites or deletes local data follows items 92 to 94. An exception requires a reason in this ADR. The buttons below remove no local bytes.

    - **Forget the File** keeps a missing file as not local if Studio knows a hosted copy or source address. It asks for confirmation only when it removes the record. With no copy or source address, **Forget the File…** uses `CONFIRMS.forgetFile`. Studio cannot undo that removal.
    - **Download Again** writes to a missing local path.
    - **Use the New File** puts the changed local file into the draft.
    - **Delete** of a hosted copy adds a deletion for Review before the write.
    - **Read Again** reads the feed and keeps a draft with edits.

    See musicindex ADR 0080 R-ACT-3 item 4.

96. The restore action uses the destructive confirmation entry and calls `askConfirm` before it restores the file.

### Retirement And The Deleted Release Notice

97. The notice after feed deletion follows [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 124 and 127.

98. The Retire block is in "Retire and remove", the last section of Settings. After a completed deletion, Studio hides the block. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 109, 110, 112, 123, 140, 185 and 187.

### The Copy Search Sheet

99. **Find a Release to Copy** opens "Find a release to copy" from a new release. The group title is "Releases". Each result shows the type label and artist, for example "Single · Ann Walker". With no stated kind or track count, the row shows only the artist. See musicindex ADR 0080 R-WORD-1.

### Page Order

100. The sort names are "Page Order" and "Page Order, Reversed". The accessible menu name uses the same words. The group Releases has no sort menu. See [ADR 0383](0383-catalog-and-overview.md) item 72.

101. The shared sort names follow musicindex ADR 0054 R-LIST-13 item 2 and R-LIST-14 item 3. The shared rule gives "Track Order" to the Reverse toggle of the release tracks. Studio has no such toggle.

### The Parent Of A New Release

102. **Change…** and **Select…** on the parent card open the list of the artist pages of the collection. The list has no label page.

### A Release Writes Its Linked Pages

103. For the linked feed rows and the locked "Also write {title}" check box, see [ADR 0369](0369-review-and-write.md) items 19 to 21, 27 and 36. For a new release, see items 19, 20 and 22 of that ADR.

104. For **Write to the File Host** and the write sequence, see [ADR 0369](0369-review-and-write.md) item 22. For "Send a podping" on linked writes, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 8.

105. For a failed linked write, see [ADR 0369](0369-review-and-write.md) items 23 and 35.

106. Before Studio adds each link of a new release, it starts a draft of the linked page if necessary. This includes the artist page and each inherited label or publisher page. This prevents `no_draft` after Studio makes the release row.

### Import And Migration Records

107. An imported file stays in its release folder. Its hosted address follows items 20 and 22. File bytes on a server with `--hold-assets off` follow items 70 to 78.

108. An earlier pending file becomes a library file with no host of its own. The `draft_files` table and its store become the library records and folder. Item 6 gives the path of a new release folder.

109. If the inventory shows different bytes at the intended host path, Studio uses the hash name of item 32. This collision causes no 409. If a file appears at the approved path after the scan, different bytes cause 409 `file_exists`. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 27.

110. **Use This Copy** has the action role. See [ADR 0374](0374-interface-components.md) item 10.

### Invariants

111. For a feed write, each upload, copy, replacement, redirect, pointer file write and deletion requires a diff that the user saw. A feed grant of the user can authorize the change without this diff review. See [ADR 0364](0364-connected-apps-and-grants.md) item 48. Item 141 gives standalone file actions.

112. Studio overwrites a hosted media file in two cases only. One is an audio replacement at the same address. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 36 to 40 and 44. The other is a confirmed replacement in the Files sheet (items 150 to 157).

113. Studio does not delete a file on a host while a feed of the library refers to its address.
114. The library XML and the published feed file have the same bytes after each write.
115. A deletion uses the stamp from the inventory.
116. A host inventory scan reads no file bytes. For the hash lookup, see item 16.

### Hosted Release Paths And Detection

117. In "A folder for each artist" and "One folder for each release", the new feed XML goes in the release folder. Its name is the folder name with `.xml`, for example `sara-jade/my-album/my-album.xml`. This uses the same feed file placement as the library (item 9). In "All files in one folder", the feed file is in the base folder.

     A hosted feed keeps its address. Artist and label pages keep their placement rules. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 32 and 36.
118. The host layout detection uses enclosures and alternate enclosure sources to find the release folder. The detection ignores images and transcripts. A release with no hosted audio gives no pattern. A new release image goes into the folder that holds the most hosted files of the release. With no hosted file, it goes into the release folder. A replacement goes into the folder of the image that it replaces. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 32 to 34 and 36.
119. Audio in two or more folders gives "Mixed". A feed file outside the release folder and its parent gives "Mixed". When the feed file is outside the release folder, a folder name that differs from the stem of the feed file also gives "Mixed". A feed file in its release folder can have each name. For linked hosts, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 33, 35, 36 and 69.

### Import Names

120. Studio makes an imported name from the position and title at import. A subsequent title or position change leaves the name as it is. Audio, a track image and a track transcript get `{nn}-{title}.{ext}`. Episode audio, images and transcripts get `{title}.{ext}`. The cover gets `cover.{ext}`. An image with no track gets `image-{n}.{ext}` with the first free number in the release folder.

     The track position has two digits. With no title, Studio uses the source file name without its extension. Studio uses lowercase letters and digits and replaces each run of other characters with one hyphen. A generated file name has no space, `+` or `%`. The extension comes from the source or the media type. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 60 and 61 for the copy names.

     The UI supplies `place` for an import. Its kinds are `track`, `track_image`, `transcript`, `cover` and `image`. The first three also give `position` and `title`. Without `place`, an ordinary upload keeps its file name.

121. Studio uses this name in the release folder and on the file host. When a different file in the release folder uses the generated name, Studio adds `-2`, `-3` and subsequent numbers before the extension. For a collision on the host, see item 109.

     The lossless file uses the same stem and its own extension. A restored pending file keeps its earlier path. A file on a host keeps its name and address. A replacement follows items 32 and 112.
122. In "Add Tracks", an image starts on the track with the same file stem as the audio file. If the import has one audio file and one image, and the release has a cover, the image starts on that track. The track choices apply first. Only the first image can start as the cover, and only if the release has no cover. Each other image without a track match starts as "Not used". See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 23 for the image choices.
123. Each file row in "Add Tracks" has the field "Name" with the extension after it. The field starts with the name that the core gives under item 120. The name follows the track order and image choice until the user types a name. The core applies the same rules for letters and hyphens to the typed name and keeps the extension. An empty field uses the start name.

### Missing Files

124. Studio checks each enclosure, alternative enclosure source, image and transcript address in the feed. Studio also checks an address that no connected file host serves. For library file records, see [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 67. For files below a temporary area's final address, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 63.
125. The feed check reads the status of each file at page open. A 404 or 410 makes the file missing. A different error or no answer gives no missing file finding. Studio reads the file again when the page opens. See [ADR 0388](0388-feed-check.md) items 18 and 87 for the read timing and podcast episode checks.
126. A missing file gives `missing_file` at level Warning. The text is "{track}: {kind} is not on the file host". The kind is "audio file", "image" or "lyrics file".

     If the write plan includes an upload for that address, Feed check gives a Notice with no repair. It says "Studio uploads it with the next write."

127. The field of a missing file shows "Not on the file host (404)" with a Warning mark. The repair depends on the library bytes.

     - **Upload the File** puts an upload in the draft when the library has the bytes. The write puts the file on the file host.
     - **Choose a File…** opens the file picker when the library has no bytes. See [ADR 0372](0372-artwork-and-file-fields.md) items 20 to 29.
     - An alternate enclosure source has no address field or picker. With no library bytes, its finding has no repair button. **Remove** on its row removes that source. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 33. For podcast episodes in phase 1, see [ADR 0388](0388-feed-check.md) item 87.
128. Review shows each missing file. The write can continue.

     - For a file that the write sends, the Notice says "Studio uploads {file} with this write."
     - For a file that the write does not send, the Warning says "{file} is not on the file host." Review offers **Choose a File…** when the field has a picker.

### A Changed File Address

129. When the user leaves a file address field with a changed address, Studio asks about a move under two conditions. The old address belongs to a library file on a file host of the feed. The new address is on the same file host. Studio records the old address when the field gets focus.
130. Each line below the field starts with "Was: {old address}". Equal addresses or unread facts give no line. If the draft has a move to that address, the line shows the notice of item 135. With no planned move, a missing file gives the Warning of item 132.

     When item 129 applies and the line has no Notice or Warning, Studio asks "Move the file to the new address?" The question has **Keep It There** and **Move the File**. **Keep It There** closes the line and keeps the edited address. If the user then changes the address again, item 129 uses the address where the file is.
131. **Move the File** adds a copy and a hold to the draft. Studio changes no file on the host before the write. The write puts the new file at its new path and checks it. Review then lists the deletion of the old copy. See [ADR 0365](0365-file-host-connectors.md) item 20 and [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 80 to 94.
132. When the user leaves the changed field, Studio reads the new address. A 404 or 410 gives "No file at this address. Apps get an error." if no draft move will put the file there. The line gives **Undo** and shows **Move the File** only if item 129 applies.
133. **Undo** under the address puts back the old address, cancels the planned move and closes the line. See [ADR 0375](0375-undo-and-changed-fields.md) item 9 for toolbar undo and redo.
134. A new address outside the file hosts of the feed gets no move question. The warning in item 132 applies.
135. The editor reads the changed address with `POST /api/v1/feeds/{id}/file-address`. A subsequent edit cancels the result for the earlier edit. A stale revision gives no line. The next exit from the field checks again. After a move is planned, the line says "Studio moves the file to this address with the next write." Its only button is **Keep It There**, which cancels the move and keeps the address edit.

### The Files Sheet Of A File Host

136. **Show All Files…** opens "Files · {host}". The filter is "Show". The columns are File, Size, "Used by" and "On the site". See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 40, 41 and 66 for the filters and the list route.
137. The folder tree starts at the folder of the public address of the file host. The tree is on the left. The right side shows the files of the selected folder. At 390 px, a path line and a menu of the subfolders go above the file list. See musicindex ADR 0065.
138. **Add Files…** lets the user select one or more files and uploads each file to the selected folder. An existing file at the path starts the replacement of items 150 to 157. A file host that permits no replacement refuses the file. **New Folder…** asks for a name and adds a child folder to the tree.
139. Each file row and each folder below the root has a **⋯** menu, subject to items 146 and 147. A file menu has "Rename…", "Move to Folder…", "Replace…", "Download", a separator and "Delete…". A folder menu has "Rename…", a separator and "Delete…". The root has no menu.

     A drag from a file row to a folder moves the file. "Move to Folder…" opens a sheet with the folder tree. The user can do the same move from the keyboard. See [ADR 0374](0374-interface-components.md) item 5.
140. "Download" requests a media ticket with `POST /api/v1/connectors/{id}/files/download` and `{"path": ...}`. The ticket holds the host ID and relative path, with no address. `GET /media/download?ticket=` gives the bytes. See [ADR 0372](0372-artwork-and-file-fields.md) item 51 for media tickets.
141. "Rename…" and "Move to Folder…" change an unused file immediately. Studio writes at a vacant path, checks the new copy and then deletes the old one. If the check fails, the old copy stays. A standalone file action with no feed change needs no feed diff. The connector has no rename or move operation. The bytes pass through the desktop or server.
142. A rename or move of a used file changes the address in the draft of each feed that names it. Each draft gets the copy and hold from item 131. Review shows the changes before the write. Use a change set for two or more feeds. See [ADR 0377](0377-recipients-wallets-and-splits.md) items 67 to 77.

     In a folder rename, each file that no feed uses moves immediately as in item 141. Each used file gets a move in the applicable drafts.
143. The Files sheet refuses a rename or move of feed XML with `feed_file_move_refused`. Studio checks for feed files before it changes a folder or its drafts. The refusal names each feed. The text is "This folder holds the feed file of {title}. Use Move This Release… on the release page to move it." A used media file with no library record gives `file_missing`.

     Before the first write of a linked feed in a temporary area, Studio reserves its feed path. The Files sheet permits deletion of a different file at that path and refuses its rename. An upload of a different file to that path gives 409 `host_path_of_feed`. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 72.

144. "Delete…" opens a confirmation sheet with the list of files. Studio refuses a delete of a file that a feed uses, including feed XML, with `file_in_use`. The sheet names each feed and offers **Open** for each. The same protection applies to a folder that contains a used file. See musicindex ADR 0085 R-CONFIRM-1. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 80 to 94 for held old copies.

     The Files sheet refuses a delete, rename or move of an old copy that `old_copies` holds. The error is `file_in_use`. The answer names each affected feed.

145. A new empty folder exists only in the sheet until it closes. The folder stays when a file goes into it. An S3 or R2 bucket has no empty folder. Studio gives the same folder behavior on each host with a folder tree.
146. A Blossom host has no folder tree, "Rename…" or "Move to Folder…". It has **Add Files…** and "Delete…". It has no "Replace…", because the address comes from the bytes. An nsite host has paths and supports the tree and file actions.
147. A `manual` file host has the list and no actions. The user uploads its files. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 3 to 5, 7, 8 and 13.
148. Music Index gives no file addresses. Thus Studio shows a Warning in Review when Music Index has the feed and the last hosted version names the old address of a renamed or moved file. It says "Music Index has this file at the old address. Apps can get an error until Music Index reads the changed feed." The Warning shows the old address under "Old address:". The rename or move can continue. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 10 for the index read.
149. For a folder move, Studio checks each new copy before it deletes the earlier copies. If a folder move fails after Studio deletes some files, the answer gives only the error. Read the file list again to see which files are on the host.

     Before a deletion, Studio holds the workspace lock and checks again which feeds use the file. A draft save can occur during the deletion requests.

     Before Studio changes a draft, it holds the workspace lock and makes the move plan again. If the plan changed, the API gives 409 `stale_revision`. The message is "The file references changed. Read the file list again."

### The Replacement Of A File In The Files Sheet

150. "Replace…" in the menu of a file replaces the file at its address. **Add Files…** with the name of an existing file does the same. A file that a feed uses can be replaced. The new file must have the same extension and the same media type as the old file, when Studio can read the types. Its maximum size is 1 GiB, because Studio reads the file again after the write. The path must have the exact letter case of the file on the host.
151. Studio first receives the new file in its staging folder and changes nothing on the file host. Then the sheet "Replace {file}?" shows these facts:
     - the title of each feed that uses the file
     - the size, type and duration of the old file and of the new file, when Studio can read them
     - "Each feed gets the new file at the same address."
     - "Apps can play the old file for some time."
     - "This has no undo."

     A file that no feed uses gets the sheet without the two sentences about feeds and apps. **Cancel** deletes the staged file. **Replace the File** starts the replacement.
152. The file changes immediately after the confirmation, and not with a feed write. The confirmation is the authority for this file action (item 111). It covers no feed change.
153. Directly before the write, Studio makes the plan again. A changed file stamp or a changed list of feeds gives 409 `stale_revision`, and Studio changes nothing. The write takes `Expected::Version` with the version of the old file, with the guarantee of each connector in [ADR 0365](0365-file-host-connectors.md) items 11, 28, 36 and 52. A local folder and SFTP have a short interval between the check and the rename, as for each other write. Studio then reads the file and compares its SHA-256 with the new file. If an error occurs after the start of the write, the message says that the file host can have the new file, and that the user must replace the file again. The same replacement is safe to do again, and it completes the drafts and the library.
154. After the check, each feed that uses the file gets the new length and media type in its draft, and the new duration for the main audio file of a track. The GUID, the title, the address and each other value stay. The undo history of each changed draft clears ([ADR 0375](0375-undo-and-changed-fields.md) item 8). After the write, Studio finds the feeds again. A feed that started to use the file during the write also gets the new facts. A draft that the user discarded during the write starts again from the hosted feed, and the discarded edits do not come back. The user then writes each feed through Review. Until then, the published feed gives the old size and duration.

     Studio reads or starts each necessary draft before it changes the file host. If that fails, the file host keeps the old file. A feed that Studio cannot write gets no draft, and the sheet says so before the confirmation.
155. When the library holds the old file, the new file takes its name in the release folder. The old file stays in the release folder with its hash name (item 32), and the Files page shows it as a file that no feed uses. A subsequent write thus does not put the old file back. If the library file changed during the replacement, Studio keeps that changed file with the hash name.
156. Studio refuses the replacement of these files:
     - Feed XML, with `feed_file_move_refused`. A feed changes only through Review.
     - An old copy that `old_copies` holds, with `file_in_use`.
     - A file for which a draft has a pending upload, move, copy, deletion or audio replacement, with `conflict`. A pending copy of the library file to a different host also counts. A download of the library file that is not complete also counts. The answer names each feed.
     - A file that a feed uses, when Studio cannot read the facts of the new file.
157. Studio converts no file in the Files sheet. Thus a WAV file cannot replace an MP3 file here. **Replace the Audio File…** on the track converts it.

## Rejected Options

- Put the desktop library in Studio’s data folder. The user must see the library folder and make backups of it.
- Download all files before the editor opens. The user can skip downloads, and a large feed can need minutes to download.
- Store library paths in the feed XML and build another file for publication. This gives different bytes in the library and on the host.
- Replace each changed file at the same address. An app or CDN can keep earlier bytes and use them with a different feed length. The user can select this for one file after a warning (item 151).
- Replace a used file only with the next write of a feed. With two feeds, the first write changes the file for both. Operator choice, 2026-12-28.
- Keep a pending files store beside the library. Each import then has two copies and two records.
- Delete with no inventory stamp. A different program can change the file after the scan.
- Upload to a staging path before Review. This writes to the host before the user sees the diff.
- Remove all local assets when the server changes to `off`. Some assets have only one copy.
- Remove a track from the draft when its file expires. Only the user can select that draft change.
- Use host select menus or a second move button on the release Files page. Each would add a second move control.
- Use a text field for a release folder move. The folder picker shows the available folders.
- Merge file records while a draft operation uses one of them. The user would see a different draft from the one they examined.
- Ask for a subsequent write of a linked artist page. The user must remember the second write.
- Join remote and local rows only on the draft’s media host. A restored release can have files on a different host.
- Put the XML file of a new release adjacent to its folder in a fixed layout. The release folder keeps the feed and its media together.
- Find a release folder from images. A cover in a separate folder can give "Mixed" for one audio folder.
- Show a missing file only in the feed check or File hosts. The user can miss it while they edit the file field.
- Open a sheet on each changed address or ask only in Review. A sheet interrupts each edit, and Review delays the decision.
- Use only row menus or use check boxes with an action bar for host moves. The tree lets the user select a folder directly.

## Open Points

- On `studio.musicindex.org`, add a track from an iPhone and write the draft. Make sure that the server has no local audio copy. Use **Download to This Device**. See iPhone step C2 and check E3 in the [operator human checks](../runbooks/operator-human-checks.md).
- In the AppImage, open the system folder dialog with **Choose Folder…**. Move a release folder to a folder in the library. Check that a selection outside the library gives its cause. See task 116 in the [phase plan](../plans/studio-v1-phase-plan.md).
- With a copy of the collection, check the host folder layouts against the files. Change the layout of an eligible real file host and check the move. See Desktop App items 11 and 14 in the [operator human checks](../runbooks/operator-human-checks.md).
- On a real S3, R2, SFTP or folder host, write a transcript. Rename a file that no feed uses in "Show All Files…". Move an audio file with **Move the File**. See steps 2 to 4 in the [rc.43 checks](../reviews/2026-12-19-rc43-checks.md).
- On the desktop, add "Upload it yourself" with the folder `/tmp`. Make sure that the report names the skipped folders and that one file host shows. In the Files sheet, drag a file with a mouse in the desktop app. See Desktop App items 17 and 19 in the [operator human checks](../runbooks/operator-human-checks.md).
- The operator selected proposals 1 to 5 of finding 203. Generated names keep the hyphens. Existing public addresses stay as they are. The import sheet offers "Keep the name of my file". The "Name" field keeps a safe name that the user types. New release file names follow the style of the site.

  A summary line shows the decoded name. Address fields, Review and copies keep the full address. Correct 203e to 203g with a test for each correction. Prepare the import sheet mockups before the decision record. The implementation is pending. See [UI finding 203](../reviews/2026-11-23-ui-findings.md#finding-203-studio-changes-file-names-and-a-kept-name-shows-escapes-in-its-address).

## How This Decision Is Checked

Mechanical checks:

- Run `tools/gate.sh` before each commit.
- `crates/core/src/library.rs` checks the default folder paths, the numbered suffix and the "Untitled" fallback. It checks a folder move, a refusal outside the library and the preservation of an existing path at library open.
- `crates/core/tests/publisher.rs` checks the first artist and parent label of a release. It checks that a rename of the artist leaves the release folder unchanged.
- `crates/core/src/inventory.rs` checks a list with a connector that refuses reads and checks the default file host. `crates/core/tests/pipeline.rs` checks the refusal to delete a file that changed after the scan.
- `crates/core/src/collection.rs` checks that the migration clears the file host of a library file. The source address and the address in the draft stay the same.
- `crates/core/tests/assets.rs` checks which bytes and records stay after a write. A pending file keeps its bytes at 6 days. At 8 days, Studio removes the bytes, the draft keeps the address and the write gives `file_missing`. The startup test calls the cleanup function directly and checks which assets keep their bytes. The tests check cleanup of `incoming/` after a host copy completes or fails.
- `crates/api/src/tests.rs` checks that the `studio-desktop` router and the workspace router give 404 for `POST /api/v1/choose-folder`. Other tests use a picker that records the start folder in the desktop app router. With no typed folder, the start folder is the library folder. The file also checks **Keep My Copy** and **Use the Hosted File**.
- `crates/api/src/tests.rs` checks the folder browser, the return of host bytes with no server copy, and 403 `not_on_server` in server `off` mode.
- `crates/api/src/tests.rs` checks the current and default release folder paths and the refusal of a destination that is not in the library. `crates/api/ui-tests/libraryfolder.test.mjs` checks the row for a standard path and a different path. It checks that a server without library assets has no row.
- `crates/core/src/remote.rs` and `crates/core/src/folder_scan.rs` check the library record joins and the exception for a draft operation. The remote file test checks that a host read error adds no remote row and that the next call adds it. `crates/core/src/download.rs` checks that a missing copy on a connected host has no download source.
- `crates/api/src/tests.rs` checks a move with a copy on the target and a move plan with a missing host file. It also checks a plan that uses the library copy.
- `crates/api/src/tests.rs` checks the draft for a move of only the feed file and for a move of only the media files. One test examines only the plan for a change of the default file host with no file to move.
- `crates/api/ui-tests/filecopies.test.mjs` checks the editor source for the copy labels and buttons. It checks that the file row has no file host select menu or move operation. Its button check for the copy in use stops before `return html`. `crates/api/src/tests.rs` checks that **Use This Copy** on a pending copy changes the draft address and adds no second copy.
- `crates/api/src/tests.rs` checks the new release and artist page drafts and their two writes. `crates/api/ui-tests/writeresult.test.mjs` checks the locked rows, write sequence and failure behavior.
- `crates/api/ui-tests/releasemove.test.mjs` checks the host rows, the move choices and the plan texts of items 89 and 90. The choices are "Feed and media files", "Feed file only" and "Media files only".
- `crates/api/ui-tests/feeddelete.test.mjs` checks the notice text and the one restore button after deletion. It checks that a feed without a completed deletion has no notice. The source check finds `deletedNotice(feed)` in `app.js`. The position of the notice is a visual check below.
- `crates/api/ui-tests/people.test.mjs` checks the group title "Releases" and looks for `AddFindSheet` in the source. `crates/api/ui-tests/addfeeds.test.mjs` checks the type label and artist of a result row and the text of a row with no type label.
- `crates/api/ui-tests/welcome.test.mjs` checks that the parent choices exclude a page with only the label role and a release.
- `crates/core/src/host_layout.rs` checks fixed and found layout paths. It checks that a cover in a different folder leaves the audio pattern unchanged. A read and a new placement call keep an existing feed path.
- `crates/api/src/tests/import_names.rs` checks track, cover, other image, track image and transcript names. It checks typed names, collisions and the original path for a restored file. `crates/api/ui-tests/upload.test.mjs` checks image selection and the division of the name from the extension.
- `crates/core/src/feed_reads.rs` checks that only 404 and 410 give missing file facts. `crates/api/src/tests/feed_check.rs` checks the finding, the draft copy repair and the Notice and Warning in the diff. It checks that a planned upload for the missing file gives a Notice and no repair in Feed check. The Notice says "Studio uploads it with the next write." `crates/core/tests/pipeline.rs` checks that the write can continue with missing library bytes.
- `crates/core/tests/pipeline.rs` checks the address move, its cancellation and the old copy. It checks the Warning with a simulated Music Index entry for the feed GUID and the earlier address in the draft base. `crates/api/ui-tests/fileaddress.test.mjs` checks the field match, the question, the Warning and the line for a planned move.
- `crates/core/src/host_files.rs` checks a rename with and without feed use, a failed check, and the refusal to delete a used file. It checks the refusal to rename a folder with feed XML. It checks the replacement plan, its refusals, the draft facts and the library names (items 150 to 157). `crates/api/src/tests/host_layout.rs` checks ticket download bytes and file name.
- `crates/api/ui-tests/hostcard.test.mjs` checks the tree, filters, narrow path line, file and folder menus, rename and move paths, and delete confirmation list. `crates/api/ui-tests/assets.test.mjs` checks the asset states, notices, settings rows and availability of "Download to This Device".
- `crates/api/ui-tests/confirms.test.mjs` checks the destructive confirmation entry and the position of a destructive button in its row. The restore source check finds `CONFIRMS.restoreHostedCopy` before the restore operation. The visual check below covers the dialog that `askConfirm` opens. The tests also check the confirmation condition of **Forget the File…**.

Visual checks:

The agent uses `tools/drive-ui.mjs` to capture and examine the screenshots. The operator then examines the screens.

- Check the release Files page in both themes at 1280 px and 390 px. Show the standard and a different folder path, the **Change…** sheet, the folder browser and a file with two copies. At 390 px, buttons must leave the text visible.
- Check the seven server `off` Files states in both themes, at 1100 px and at 390 px with touch. See the [asset mockups record](../archive/adr/0105-a-public-server-holds-no-assets.md).
- Show **Restore the Hosted Copy…** with a changed local file. If the walk data has no changed file, record the confirmation test as the check.
- At 1280 px and 390 px, show the deleted release notice and the locked linked-page check box in Review. At the same widths, show the move plans from items 89 and 90.
- In both themes at 1280 px and 390 px, show each host layout example and an import of a cover and track. Examine the names on the Files tab. Show "Add Tracks" with one audio file, one image and the "Name" fields.
- In both themes at 1280 px and 390 px, show a skipped folder during host add and the notice for a different folder copy. Show the release page after a safe read.
- In both themes at 1280 px and 390 px, show the field of a missing file, its repair and its Review row. Show the question and Warning for a changed address, the planned move, Undo and the Music Index Warning.
- In both themes at 1280 px and 390 px, show the Files sheet, its file and folder menus and its action sheets. Show the path line and the subfolder menu at 390 px. Drag a file to a folder and check the drop mark. Show the confirmation, the used-file move notice and the delete refusal. The fit checks include 390 px and 761 px.

Human checks:

- Open Points lists the operator checks for the hosted server, the AppImage, file hosts, unreadable folders and a mouse drag.
- Move a real release folder in the desktop app. Make sure that the files open after the move. Move a test release with each "What moves" value. See the [local human checks](../reviews/2026-11-11-local-human-test-findings.md).
- Discard the draft of "HeyCitizen's Test Album" and restart the desktop app. Make sure that the **Files** page has no file names with the suffix ` 2`. Select "Feed and media files" and move the release to `bastone`. Review shows no media upload and no spare copy. The feed uses the address of each existing copy on `bastone`. See the [local human checks](../reviews/2026-11-11-local-human-test-findings.md).
- For local restore, change a hosted audio file in the library. Select **Restore the Hosted Copy…**. **Cancel** keeps the changed file. See the [rc.22 notes](../releases/0.1.0-rc.22.md).
- Write a new release with "Also write {title}" selected for its linked artist page. Make sure that Studio removes the pencil mark from that page. After a restore of "new Feed", make sure that each file has one row. Do the repair of item 91. See steps 2c to 5 in the [rc.29 check](../reviews/2026-11-20-rc29-human-check.md).
- For a linked release write on the server, see check A3 in the [operator human checks](../runbooks/operator-human-checks.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0287 | 1: 1. 2: 2. 3: 3. 4: 4. 5: 5. 6: 6. 7: 7. 8: 8. 9: 9. 10: 10. 11: 11. 12: 12. 13: 13. 14: 14. 15: 15. 16: 16. 17: 17. 18: 18. 19: 19. 20: 20. 21: 21. 22: 22. 23: 23. 24: 24. 25: 25. 26: 26. 27: 27. 28: 28. 29: 29. 30: 30. 31: 31. 32: 32, 120, 121, 123. 33: 33. 34: 34. 35: 35. 36: 36. 37: 37. 38: 38. 39: 39. 40: 40. 41: 41. 42: 42. 43: 43. 44: 44. 45: 45. 46: 46. 47: 47. 48: 48. 49: 49. 50: 50. 51: 51. 52: 52. 53: 53. 54: 54. 55: 55. 56: 56. 57: 57. 58: 58. 59: 59. 60: 60. 61: 61. 62: 62. 63: 63. 64: 64. 65: 65. 66: 66. 67: 67. 68: 68. 69: 69. 70: 70. 71: 71. 72: 72. 73: 73. 74: 74. 75: 75. 76: 76. 77: 77. 78: 78. 79: 79. 80: 80. 81: 81. 82: 82. 83: 83. 84: 84. 85: 85. 86: 86. 87: 87. 88: 88. 89: 89. 90: 90. 91: 91. 92: 92. 93: 93. 94: 94. 95: 95. 96: 96. 97: 97. 98: 98. 99: 99. 100: 100. 101: 101. 102: 102. 103: 103. 104: 104. 105: 105. 106: 106. 107: 107. 108: 108. 109: 109. 110: 110. 111: 111. 112: 112. 113: 113. 114: 114. 115: 115. 116: 116. Consequences and invariants: 16, 30 to 32, 37, 46, 59 to 64, 66 to 83, 84 to 90, 97 to 101, 103 to 107, 111 to 116. |
| ADR 0342 | 1: 117. 2: 9, 117. 3: 117. 4: 117. 5: 118. 6: 118. 7: 119. 8: 120, 121, 123. 9: 121. 10: 120. 11: 32, 121. Consequences: 117 to 121. |
| ADR 0352 | 1: 17, 124. 2: 125. 3: 126. 4: 125. 5: 127. 6: 128. 7: 129. 8: 130. 9: 131, 135. 10: 132. 11: 133. 12: 134. 13: 136. 14: 137. 15: 138. 16: 139, 140. 17: 139. 18: 137. 19: 141. 20: 141, 142, 143, 149. 21: 144. 22: 145. 23: 146. 24: 147. 25: 122. 26: 120. 27: 123. 28: 139, 141, 142. 29: 148. 30: 120. Consequences: 44, 125, 131, 141. |
