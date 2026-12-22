> Archived: superseded by [ADR 0359](../../adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) on 2026-12-21. ADR 0359 restates each live rule of this ADR, with the changes of ADR 0341, ADR 0342 and ADR 0354. Item N of ADR 0359 is item N of this ADR.

# ADR 0339: One File Host Picker, Upload It Yourself, And The File Hosts Page

- Status: Superseded by ADR 0359
- Date: 2026-12-13
- Owner: operator
- Accepted: 2026-12-13 by the operator, through the questionnaires with drawings of UI findings 179 to 183 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows each row.
- Operator choice: 2026-12-13, after UI finding 184. Studio finds the layout of each file host from its files (items 22 to 24). The select shows "Found on this host" for a pattern that the four fixed values do not give.
- Operator choice: 2026-12-13, after the first text of this ADR. A new file host starts with "Label, artist and release folders" (item 22). The current layout of a host is not the best layout for most persons.
- Technical choices: the main session made each choice that the drawings do not give. Items 8, 13, 15, 18, 25, 26 and 29 name them. Items 23 and 24 come from finding 184 and the operator choice "Found on this host".
- Technical choice: 2026-12-13, for item 24, after the review of task 325 part a. Studio decides the path of a file on a file host one time: at the import, or at the end of a copy or a move to that file host. Studio keeps one path for each file and file host. Each later plan on that file host uses the kept path, so a later change on the host does not move the planned address.
- Bar: crosses modules (the core connectors and the write pipeline, the API routes, the UI pickers and sheets, and the desktop app). It is also difficult to change, because the folder layout of item 22 sets the address of each file on a host.
- Changes: [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) items 2, 3, 4 and 9. Items 5 and 27 of this ADR replace the type rows, and item 28 gives the final public address of the temporary area.
- Changes: [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md) items 1, 4, 5 and 14 to 18. Items 5 to 9 and 14 to 21 of this ADR replace them.
- Changes: [ADR 0287](../../adr/0287-library-and-file-operations.md) items 20, 22 and 55. Items 22 to 26 give the path of a file on a host. Item 7 adds **Choose Folder…** to the form of a new folder file host.
- Changes: [ADR 0305](../../adr/0305-shell-and-navigation.md) items 105 and 108. Items 10 to 13 of this ADR give the notice after each save of the desktop app.
- Changed by: [ADR 0341](../../adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 1 to 5, on 2026-12-15. Items 22 and 25: the select "Folder layout" has no value "Label, artist and release folders". A new file host with no feed starts with "A folder for each artist".
- Changed by: [ADR 0342](../../adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 1 to 7, on 2026-12-15. Item 25: in the fixed values, the feed file of a release is in its release folder, with the folder name and `.xml`. Item 23: the detection reads only the audio files of a release.
- Changed by: [ADR 0354](../../adr/0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 6, 12, 13 and 19, on 2026-12-19. Items 27 to 29: "Check the Connection" opens the test list, and the menu item "Download as .zip" becomes "Back Up All Files…" for each type of host.
- Uses: [ADR 0337](../../adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) items 7 and 8 for the menu control and the arrow keys. [ADR 0338](../../adr/0338-the-welcome-page-and-the-first-steps.md) items 6 to 10 for step 2 of the start sheet. [ADR 0045](../../adr/0045-phase-9-crates-test-servers-and-host-forms.md) for the forms of S3, SFTP and the Nostr site.
- Uses: [ADR 0325](../../adr/0325-feed-types-and-feed-identity.md) for the feed GUID. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) for **Move All Releases…** and each move. [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) for the outside check. [ADR 0204](../../adr/0204-feed-files-moves-and-the-server.md) item 43 for the storage limit.

## Context

- Studio has six places that select a file host:
    - Step 2 of the start sheet.
    - **Add a File Host**.
    - The form that makes a feed, and the form that adds a feed.
    - The move sheet of a release, and **Move All Releases…**.

    Each place has its own control, and each control looks different (finding 179).
- "Folder on this computer" and "Upload by hand" are two types with one meaning for the person: "I upload the files myself". Two pairs of types have the same icon. The folder row calls the public address optional, but a feed with no public address has placeholder addresses that no app can play (finding 180).
- The desktop app tells the person about a save in a message box with only OK (finding 181).
- A folder file host gives no check of the upload. The sheet for an upload by hand takes one file at a time (finding 182).
- The File hosts page has no folder layout, no list of the files of a host and no final address for the temporary area (finding 183).
- Studio puts a changed file into the folder of its own layout, also when the other files of the release are in a different folder. A replaced MP3 thus went into a new subfolder (finding 184).

## Decision

### One Picker

1. Each place that selects a file host uses one shared picker. The picker is a button that opens a menu, built on the menu control of ADR 0337 items 7 and 8. It does not use a native select menu.
2. Each row of the picker has a gray tile with a line icon, the name, and a second line. For a connected file host, the second line is the type and the address. For a type, the second line is the line of item 5. The rows have the minimum height for two lines of text and the tile.
3. The rows of each place are:
    - Step 2 of the start sheet: the groups "Your file hosts" and "Add a new one" (ADR 0338 item 7).
    - **Add a File Host**: only the types.
    - The form that makes a feed, the form that adds a feed, the move sheet of a release and **Move All Releases…**: only the connected file hosts.
4. The icons are one color. No type has a color of its own. Studio uses color for the kinds of item, such as a feed, an artist and a label. The purple Nostr icon stays on the Nostr sign-in.

### The Types

5. The types of file host, in this sequence, are:
    - "Try it here (temporary)", icon `circle-dashed`, on a server only, and first there. Its line is "Kept for 7 days. Pick a real file host to keep your pages."
    - "Upload it yourself", icon `upload`. On the desktop, its line is "A local folder on this computer. For Bandzoogle, Squarespace, a hosting file manager or any site with no API". On a server, its line is "For Bandzoogle, Squarespace, a hosting file manager or any site with no API".
    - "Nostr site (nsite)", with the bolt shape of `icons/custom/nostr.svg` in the line style of item 4.
    - "S3 or Cloudflare R2", icon `cloud`.
    - "SFTP server", icon `hard-drive`.

    The type "Folder on this computer" and the type "Upload by hand" are not in the picker. "Upload it yourself" gives the two kinds of item 6.

### The Form Of "Upload It Yourself"

6. The form has the text "Studio writes your pages. You upload them to your site." It has the field Name and the select menu "Does your site keep your folder and file names?" with the values "Yes, my site keeps them" and "No, it renames them".
7. On the desktop, "Yes" makes a folder file host. The form has the field Folder with **Choose Folder…**, and the field "Public address of the folder (recommended)" with the hint "Without it, music apps cannot find your songs, and Studio cannot check your upload."
8. On a server, "Yes" makes a `manual` file host that keeps the names, with the field "Public address of the folder (recommended)" and the same hint. Studio writes the files into the folder layout of the host (item 22). The public address of a file is the public address of the folder, then the path of the file.

    A new feed gets the UUIDv5 of its public address. With no public address, the feed gets a placeholder GUID (ADR 0122 items 5 to 8). The feed has its self link, and each link to it has its `feedUrl`.

    Technical choice: the kind stays `manual`, with a mode for the kept names, because a server has no folder file host.
9. "No" makes a `manual` file host of ADR 0293, for a site such as Bandzoogle. The form has the check box "This site keeps the address when I replace a file" (ADR 0293 item 1). On the desktop, the form also has the field Folder with **Choose Folder…**. Studio saves the files of each upload into that folder, not into the Downloads folder. The field "Public address" is not in the form, because the site gives a new address to each file.

### The Notice After A Save

10. On the desktop, each save of a file shows the notice of the People export (`peopleExportNotice`): "Studio saved {name}." with **Show in Folder**. The system message box with only OK goes away.
11. The page shows the notice. A save that the page starts, such as **Save {n} Files**, gets the path in the answer of the save route. A download that the page does not start gets the path from the app: the download handler of the app sends a DOM event with the path to the page.
12. **Show in Folder** uses the route `POST /api/v1/show-in-folder` of ADR 0305 item 105. The route accepts each path that the save route or the download handler wrote.
13. A browser and the server mode download each file. The browser shows its own list of downloads. Technical choice: the notice code moves from `people.js` to one shared module, and People uses that module.

### One Upload Sheet

14. One sheet, "Upload it yourself · {host}", does each upload of the type. The write button of Review is **Upload It Yourself…** in the place of **Upload by Hand…**. A folder file host uses the same sheet after the write.
15. For a site that keeps the names, the sheet has:
    - On the desktop: **Show in Folder** and the step "Upload the folder to your site."
    - On a server: **Download as .zip** and the step "Unzip it and upload the folder to your site." The .zip file has each new file of the upload in the folder layout of the host.
    - **Check**. It reads each changed file at its public address and compares the SHA-256 with the written file. The result line is, for example, "7 of 7 match". A file that does not match has the line "Not at its address yet".

    Technical choice: on a server, a full match records the write, as ADR 0293 item 20 does for the feed. Before the match, the write is not recorded.
16. With no public address, the sheet has no **Check**. It has the text "Add the public address of the folder to check your upload." with **Edit**.
17. For a site that renames the files, step 1 has **Save {n} Files**, which saves each new file of the draft at the same time, and **Show in Folder**. On a server, step 1 has **Download as .zip**. The step has one text box for all the addresses. Studio reads each address and finds its file by the SHA-256, so the sequence of the addresses is not important.
18. An address that matches no file of the release gets the line "This address matches no file of this release" with **Paste Again**. A file at an address that has different bytes from the library file gets **Use It Anyway**, as in ADR 0293 item 17. Technical choice: the person selects the library file for **Use It Anyway** in a select menu of the files that have no address yet.
19. Step 2 is the feed, with **Review the Feed**, as in ADR 0293 items 18 to 22. ADR 0293 items 19 to 36 do not change.
20. The core keeps the session as ADR 0293 item 24 says.
21. The .zip file is a stream. Studio writes it to the response and does not keep it, so it does not count against the storage limit of ADR 0204 item 43. Each file in it uses the method STORE, because audio files and pictures do not compress.

### The Folder Layout

22. Each file host has the select menu "Folder layout". The values, in this sequence, are:
    - "Found on this host", when item 23 finds one pattern. The value shows the pattern that Studio found, with its base folder and the place of the feed file. For example: `Songs/Albums/{release}/`, "feed file inside the release folder".
    - "Label, artist and release folders", `label/artist/release/`. This is the value at the start of a file host with no feed. A release with no label has no label folder, and a release with no artist page has no artist folder.
    - "A folder for each artist", `artist/release/`.
    - "One folder for each release", `release/`. This is the rule of ADR 0032 item 4.
    - "All files in one folder".

    Each value shows its path pattern. The start sheet does not show the select (ADR 0338 item 9).
23. Studio finds the layout of a file host from its files. It does this when the person adds the file host, and after each read of a feed on it. For each feed whose feed file and media files are on the file host, Studio records the base folder, the folders between the base folder and the release folder, and the place of the feed file: inside the release folder or next to it.
    - When each feed gives the same pattern, the select shows "Found on this host" with that pattern, and a new release follows it.
    - When the feeds give different patterns, the select shows "Mixed: each release stays where it is". A new release then uses "Label, artist and release folders".
    - When the file host has no feed, the select shows "Label, artist and release folders".
    - A value that the person selected stays. A different result of a later read then shows only the note "Studio found a different layout on this host" with the pattern.

    Technical choice, 2026-12-14: a folder between the base folder and the release folder that has the stem of the artist page or the label page of that release is recorded as `{artist}` or `{label}`. A different folder, for example `Songs/Albums/`, is recorded as it is. Without this, a host that Studio made with `artist/release/` gives the name of its first artist as fixed text, and a release of a different artist goes into that folder.

    A file host that exists before this decision gets its value from this item, not from a fixed value. A `manual` file host that renames the files has no folder that Studio can read, so Studio finds no layout for it.
24. A release that has files on the file host keeps them where they are. A changed file goes into the folder of the file that it replaces. A new file of the release goes into the folder that holds most of the files of the release. The layout of the file host applies only to a release with no file on the file host. A file with the name of a different file gets the hash name of ADR 0287 item 32 (finding 184).
25. Each part of a path is the stem of the feed file of that level: the release feed, the artist page and the label page. A publisher page has no folder level. In the four fixed values, the feed file of a release is next to its release folder, as ADR 0032 item 4 says. In "Found on this host", the feed file goes where item 23 found it. In "All files in one folder", each file is at the base folder. Below the select, an example shows the paths of one release in the selected layout. Technical choice: the example uses the first release of the host, or an invented release when the host has none.
26. One file host has one layout. A file is public when its file host has a public address, or the person pasted its address, and a write or a check of Studio put or found the file at that address. A file host with a public file locks the select. The note below the select is "Files on this host are public. To use a different layout, add a new file host and use Move All Releases…". With no public file, a change of the layout moves each file of the host into the new layout. The move copies each file and then deletes the old file. It stops at the first failure, and a new run continues from that file. Technical choice: a `manual` file host that renames the files can change its layout at all times, because its layout changes only the local folder or the .zip file. Technical choice, 2026-12-14: a layout change with no public file makes a change set, as **Move All Releases…** does, with this file host as the source and the target. The person approves it in Review, as ADR 0287 item 30 gives. The write puts the copies first, then the feed XML, then a `stat` of each new file (ADR 0043 item 7), then the deletions (ADR 0287 item 31). ADR 0043 item 8 does not apply, because the file host has no public address. The move covers each file that a feed of the library uses. A different file on the host, for example `notes.txt`, stays where it is.

### The File Hosts Page

27. Each host card has one primary button for its condition: **Check the Upload** for a file host of "Upload it yourself" that keeps the names, **Check the Connection** for a file host with an API, **Upload It Yourself…** for a file host with an open upload session, and **Move All Releases…** for the temporary area.
28. The temporary area gets **Edit**, with the field "Final public address". The text below the field is "A feed works only at the address in it. Give the address where your files will be at the end." With the address, the feeds of the temporary area get their real GUID and the addresses of their files, through ADR 0122 item 8. With no address, the feeds keep their placeholders. The temporary area does not use the address of the server.
29. The ⋯ menu of each card has, in this sequence: **Edit**, **Show All Files…**, **Show in Folder** on the desktop or **Download as .zip** on a server, **Find Other Feeds**, **Move All Releases…**, a separator, and **Remove**. A menu item that does not apply to the file host is not in the menu. Technical choice: **Find Other Feeds** is not in the menu of a file host that renames the files, because Studio cannot read its folder.
30. **Show All Files…** opens a sheet with each file of the host, in groups by folder. The columns are File, Size, "Used by" and "On the site". "On the site" gives the result of the last check, or "Not checked". A select menu shows all files, "Not in a feed" or "Different on the site". The new route `GET /connectors/{id}/files` gives the list.

## Consequences

- Each place shows a file host in the same way.
- A person who uploads by hand selects one type and answers one question.
- A folder file host gets a check of the upload.
- The operator choice of finding 168, "for new releases only", goes away. Item 26 gives the change of a layout.
- A file host with files keeps the layout that Studio found on it. A file host with no feed starts with the label, artist and release folders. The operator selected this value on 2026-12-13 as the better layout for most persons.
- The core gets a .zip writer. No crate of the workspace writes a .zip file at this time.

## Non-goals

- A change of the layout of a file host with a public file. **Move All Releases…** to a new file host does that.
- An HTTP redirect from an old address.
- A color for each type of file host.

## How This Decision Is Checked

Mechanical:

- `crates/api/ui-tests/` examines the rows of the picker for each place (items 2 and 3), the sequence and the icons of the types for each shell (item 5), and the fields of the form of "Upload it yourself" for each value and each shell (items 6 to 9).
- A UI test examines the model of the upload sheet for the two kinds and the two shells (items 15 to 18), and the model of the host card: the primary button and the menu items of each condition (items 27 and 29).
- Core tests examine the found layout of a host with one pattern, with two patterns and with no feed (item 23). They examine the path of a changed file and of a new file of a release that has files on the host (item 24), the paths of each layout (items 22 and 25), the lock of item 26, the move with a failure and a new run, the match of the addresses by SHA-256 (item 17), and the .zip stream (item 21).
- An API test examines `GET /connectors/{id}/files` (item 30).
- `bash tools/gate.sh` passes.

Visual (main session, with `tools/drive-ui.mjs`): each picker closed and open. The form of "Upload it yourself" for each value. The upload sheet of each kind. The File hosts page with the ⋯ menu open, the layout select locked and not locked, and **Show All Files…**. Both themes, 1280 px and 390 px.

Human (operator): on the desktop app, a save shows **Show in Folder** (item 10). On the server, **Download as .zip** gives a file that unzips into the folder layout, and **Check** finds the uploaded files on a real site (item 15).

## Open Points

- The row height of the picker in pixels (item 2).
- The name of the write button of Review (item 14). **Upload It Yourself…** is the recommendation of finding 180.
- The need of the same picker in the other two apps. The picker uses the icon tile of the Welcome rows, so it adds no new marker.
- A column of site addresses in **Show All Files…**.
- The name of a new release folder in "Found on this host". Item 25 uses the stem of the feed file. The folders that Studio found can use a different form of the name, for example `The-Heycitizen-Experience` for `the_heycitizen_experience.xml`.
- A way to put the files of one release into the layout of its host. Item 24 moves no file.
