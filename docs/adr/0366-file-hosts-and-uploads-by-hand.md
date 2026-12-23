# ADR 0366: File Hosts And Uploads By Hand

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0293](../archive/adr/0293-a-file-host-for-an-upload-by-hand.md), A file host for an upload by hand.
- Supersedes: [ADR 0348](../archive/adr/0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md), File host folder and public address changes.
- Supersedes: [ADR 0354](../archive/adr/0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md), Setup steps, test lists and full backups.
- Supersedes: [ADR 0359](../archive/adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md), The file host picker, upload sheet and File hosts page.
- Supersedes: [ADR 0360](../archive/adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md), Final addresses and feeds below a public address.

## Context

Studio connects feeds to file hosts. Some hosts let Studio write directly. On other hosts, the user uploads files that Studio prepares. The file host determines the paths of new files and how Studio checks a write. A temporary area can hold a private copy of files before an upload.

## Decision

### File Host Picker And Forms

1. Each file host selection uses one shared button menu, without a native select. It uses the menu control and keyboard rules of [ADR 0337](0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) items 7 and 8.
2. A picker row has a gray tile with a line icon, a name and a second line. Its minimum height holds the tile and the two lines. The second line gives the type and address for a connected host. For a type, it gives the description in item 4.

    All file host icons use the same line color. The purple Nostr icon stays on the Nostr sign-in. Entity colors follow [ADR 0374](0374-interface-components.md).
3. Step 2 of the start sheet uses "Your file hosts" and "Add a new one" as applicable. See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) items 6 to 10. **Add a File Host** lists the types only. The forms that make or add a feed, the move sheets, the file picker and Review list connected hosts only.
4. The type rows follow this sequence:

   | Type | Icon | Description or condition |
   | --- | --- | --- |
   | Try it here (temporary) | `circle-dashed` | Server only, for an account without an area. "Kept for 7 days. Pick a real file host to keep your pages." |
   | Upload it yourself | `upload` | Desktop: "A local folder on this computer. For Bandzoogle, Squarespace, a hosting file manager or any site with no API". Server: "For Bandzoogle, Squarespace, a hosting file manager or any site with no API". |
   | Nostr site (nsite) | Line version of the bolt in `icons/custom/nostr.svg` | |
   | S3 or Cloudflare R2 | `cloud` | |
   | SFTP server | `hard-drive` | |

   "Upload it yourself" is the type for a folder and an upload by hand. Blossom has a form but has no type row. The card uses the same type name as the picker.
5. The "Upload it yourself" form says "Studio writes your pages. You upload them to your site." It has Name and the select "Does your site keep your folder and file names?" The values are "Yes, my site keeps them" and "No, it renames them".
6. "Yes" makes a folder file host on the desktop. Folder has **Choose Folder…**. On a server, "Yes" makes a `manual` file host in the mode that keeps names. Each form has "Public address of the folder (recommended)" with "Without it, music apps cannot find your songs, and Studio cannot check your upload." The server also shows this field and hint in **Edit**. Studio uses the host layout for the files. The public folder address and the file path give the file address.
7. "No" makes a `manual` file host for a site that renames files. It has "This site keeps the address when I replace a file", off at the start. The desktop form has Folder with **Choose Folder…**. Studio saves each upload there and replaces a file at the same path. The host has no public folder address because the site gives each file its address. The form omits the "Public address" field.
8. A `manual` host has no secret or list of the site. Studio reads the site's files at their known public addresses. Only the user can write or delete files on the site. The core uses the verified address, length, media type and hosted SHA-256 as its file record. The library keeps its own bytes. See [ADR 0365](0365-file-host-connectors.md) item 18 for how an accepted file stays accepted.
9. For a site that renames files, a new release, page or copy gets a random version 4 UUID as `podcast:guid`. A move to or from the host keeps an existing GUID other than a placeholder. A move to that host replaces a placeholder GUID with a random GUID and updates the draft links. See [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 8. A host that keeps names uses the UUIDv5 of the public address or, without a public address, the placeholder rule. See [ADR 0368](0368-feed-types-and-feed-identity.md) items 5 and 6.
10. A host that keeps names gives the feed its known self link and gives links to it its known `feedUrl`. For a site that renames files, a known address can give a self link. The core sets it on the next upload only with the check box in item 7 on. With the check box off, the feed has no self link or `itunes:new-feed-url` that names its own address. Apply this exception to [ADR 0287](0287-library-and-file-operations.md) item 59 and [ADR 0299](0299-feed-moves-and-retirement.md) items 64 and 162.

### Saves And Uploads

11. The desktop app uses one save notice for all file saves. People uses the same notice module. The notice replaces the system message box with only OK. The notice says "Studio saved {name}." and has **Show in Folder** when the shell can open the file manager. The page shows it at the bottom of the window or in the topmost open dialog. This keeps the control available during a modal dialog.
12. A save that the page starts returns the saved path in the save route answer. The desktop app sends a DOM event with the path for other downloads. **Show in Folder** uses `POST /api/v1/show-in-folder` and accepts only paths that Studio registered after a save or download. See [ADR 0305](0305-shell-and-navigation.md) items 105 and 108. A browser or the server uses the browser download list. A shell that saves to an upload folder but cannot reveal it still offers the save.
13. A feed on a `manual` host opens in the editor like any feed with a file host. Review shows the diff first. See [ADR 0007](0007-draft-diff-write-and-announce.md) items 1 to 5. **Upload It Yourself…** opens "Upload it yourself · {host}". A folder file host opens the upload sheet after the write.

    For a local folder with a public address, Review uses **Write to the Folder**. After the write, the sheet is "Upload {count} files to {host name}". For one file, it is "Upload 1 file to {host name}". Each row shows the path, the public address and the result. The result is "✓ Uploaded" or "Old file at this address".

    In this sheet, **Check the Addresses** checks the public addresses. **Show the Folder** is available when the shell can open the file manager. Studio waits until the public feed file agrees with the written file before it announces the feed. See [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 19 to 21.
14. For a site that keeps names, the desktop offers **Show in Folder** where available. It says "Upload the folder to your site." The server offers **Download as .zip**. It says "Unzip it and upload the folder to your site." The archive has each new file in the layout of the host. An archive with only a feed file needs no release folder.
15. **Check** compares the SHA-256 of each changed file at its public address with the written bytes. This includes files that the write copied. The sheet gives a count such as "7 of 7 match" and "Not at its address yet" for a file that does not match. A server `manual` host that keeps names records the write only after a full match.

    Each `manual` mode uses the live check and snapshot of item 18. Before Studio supplies the approved feed bytes, it repeats the live check of item 23. Each mode keeps the upload session as item 25 gives. The first upload of a new feed with an empty draft base needs no live read.

    On a `manual` host that keeps names, a planned file gets an upload row until Studio has a matching record at that address. The address field starts with the planned address. Studio refuses a different address with HTTP 409 `wrong_file_address` before it compares the bytes. The row says "Upload the file to this planned address: {address}".
16. With no public address, the sheet has **Edit** and "Add the public address of the folder to check your upload." **Check** is absent.
17. The core writes the upload .zip directly to the response stream. It uses STORE for each file and keeps no archive. The archive does not count against the storage limit of [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 59.

### Sites That Rename Files

18. Before an upload session starts, the core reads the feed at its known address and compares its version with the version of the draft base. A different version stops the session with a conflict. The core keeps a snapshot of the live bytes. See [ADR 0007](0007-draft-diff-write-and-announce.md) items 3 and 4.
19. Step 1 lists each needed library file that the site does not have, including enclosures, alternate enclosure sources, images and transcripts. A shared file has one row. An address that has no library file stays as it is and gets no upload row. The feed is last. The sheet gives "{done} of {n}" and shows the file names and sizes.

    See [ADR 0297](0297-find-on-music-index-in-an-add-form.md) item 11 for the names of files that a copy brings. For imported files, see [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 8 to 11 and [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 26, 27 and 30.
20. On the desktop, **Save {n} Files** saves the new files together and **Show in Folder** is available as in item 11. The server gives **Download as .zip**. The user uploads the files and pastes the addresses into one text box labeled "Addresses". **Check Addresses** starts the check.

    Studio reads the full files and matches them by SHA-256 in any sequence. It matches each address to a row that has no address yet. A match gives a check mark and "checked".
21. A readable address with no match gives "This address matches no file of this release" with **Paste Again**. Different bytes for a selected file give "The file at this address is not the same file. {host} can change a file." For **Use It Anyway**, the user selects the library file in a select menu. The menu contains only files that have no address yet. The user can also select **Paste Again**. **Use It Anyway** records the hosted file facts from item 8. A failed read gives "Studio could not read this address." with **Paste Again**.
22. After each needed file passes or the user accepts it, the core puts the uploaded addresses into the draft and gives a new diff. With no needed files, the step is ready at once. The feed row in step 2 gives **Review the Feed**. It permits a save only after the user approves this diff.
23. Before **Save File** of the feed row, the core repeats the live check. The save gives the bytes of the approved diff. The row says "Upload it to {host}, then paste its address:" The user replaces the file and puts its address in "Address". **Save the Feed** starts verification. Studio cannot prevent a change by another writer between **Save File** and the check of the pasted feed address.
24. Studio reads the pasted feed address and compares its SHA-256 with the approved bytes. A match records the write through `pipeline::write_draft` with the approved diff ID. The connector writes no bytes. A mismatch records no write. The row says "The file at this address is not the file that Studio saved. Upload the saved file again."
25. A draft edit cancels the approval and returns the feed row to **Review the Feed**. A checked file row stays checked while the library file stays the same. The collection keeps the session, rows, addresses and checks across a closed sheet or a restart. With `--hold-assets off`, Studio keeps files of an open session until it ends. See [ADR 0287](0287-library-and-file-operations.md) items 69 to 78. When the draft bytes already match the hosted feed, Review offers no upload.
26. A feed with no known address has no outside check. Its verified write supplies the base for the first check. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 3 and 6. If the address is unknown before the upload, Review says "Studio announces the address that you paste." See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 22.
27. When the pasted feed address differs from the known address, the feed row shows a warning. The warning shows "Before: {address}" and "Now: {address}". It says "If {host} can replace the earlier upload, do that and paste its address." The buttons are **Paste Again** and **Use the New Address**. The second button records a move and announces the verified new address. Studio puts no pointer at the old address. See [ADR 0299](0299-feed-moves-and-retirement.md) items 22 and 23.
28. A `manual` feed can be one side of a link. Each feed keeps its own diff and write. Review offers **Upload It Yourself…** for the `manual` feed. Studio writes each release before its pages. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 5 to 8 and 12 and [ADR 0251](0251-review-writes-the-two-sides-of-a-changed-link.md) item 7.

    On a site that renames files, the link keeps its `feedGuid`, medium, title and roles. It has a `feedUrl` only when Studio knows the address and the check box in item 7 is on. This prevents repeated uploads on sites that change the address on each replacement. Music Index and Podcast Index can find the linked feed by `feedGuid`.

    With the check box on, a verified new address updates the `feedUrl` in each link draft. Each draft needs its own Review and write. With the check box off, Studio leaves the link drafts as they are.
29. A move to a `manual` host uses the upload sheet. For a move from it, see [ADR 0299](0299-feed-moves-and-retirement.md) items 68 and 80 for the old files and pointer upload. Review says "The old files stay on {host}."
30. A hide update during retirement uses the upload sheet. After the user selects **I Deleted These Files**, Studio reads each address and keeps each row that still answers. See [ADR 0299](0299-feed-moves-and-retirement.md) items 108 to 116 for the manual deletion list and its text.
31. The OP3 rules also apply to a pasted enclosure address. Each comparison uses the plain address. The OP3 switch changes only the main track enclosures. See [ADR 0372](0372-artwork-and-file-fields.md) items 57 to 62.

### Folder Layout

32. The select "Folder layout" gives these values in order, with their path patterns:

   - "Found on this host" when Studio finds one pattern. Show the base and feed file position, for example `Songs/Albums/{release}/` and "feed file inside the release folder".
   - "A folder for each artist", `artist/release/`. This is the start value with no feed. A release without an artist page has no artist folder.
   - "One folder for each release", `release/`. The release folder contains the feed file. See [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 1.
   - "All files in one folder", at the base folder.

   Studio reads the stored value `label_artist_release` as "A folder for each artist". The start sheet omits the select. See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) item 9.
33. Studio detects the layout at the add of a host and after each read of a feed on it. Detection uses the feed path and the folders of the enclosures and alternate enclosures. Images do not affect it. For each feed whose feed file and audio files are on the host, Studio records the base, the intermediate folders and the release folder. It also records whether the feed file is inside or beside the release folder.

     An intermediate folder with the artist or label page stem becomes `{artist}` or `{label}`. Other names stay literal. For a host that links by address, Studio uses the linked feed and audio addresses. Each path is the part after the public address of the host.
34. One pattern, including a pattern with a label folder, gives "Found on this host". New releases follow it. Different patterns give "Mixed: each release stays where it is", with `artist/release/` for a new release. With no feed, Studio uses "A folder for each artist". An existing host gets its initial layout from detection.

    A subsequent read keeps the layout that the user selected. When the detection result differs, Studio shows "Studio found a different layout on this host" with the new pattern. A `manual` host that renames files has no detected layout. See [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 5 to 7 for audio evidence and the causes of a mixed result.
35. A release keeps the files that it already has on the host. A replacement goes in the folder of the file it replaces. A new file goes in the folder that holds most of the release files. On a release linked by address, it uses the existing audio folder. The host layout applies when the release has no such files or folder. See [ADR 0287](0287-library-and-file-operations.md) item 32 for a name collision.
36. The path parts use the feed file stems of the release, artist page and label page. A publisher page adds no folder level. See [ADR 0342](0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) items 1 to 4 and 6 for the release feed, page and image paths. "Found on this host" uses the detected feed position.

    New folder and feed file names use the case and word separator of the names in the detected fields. When those names use different styles, Studio uses its own style. Below the select, the example shows the paths of the first release of the host in the selected layout. It uses an invented release only when the host has no release.
37. A host has one layout. The select locks when Studio writes or finds a file at its public address, including an address that the user pasted. The note says "Files on this host are public. To use a different layout, add a new file host and use Move All Releases…" A `manual` host that renames files can always change the layout of its local folder or .zip. Studio changes only the layout value for this host, without a move change set.
38. With no public file, a layout change uses the same host as source and target of a move change set. It goes through Review. It moves only files that a feed of the library uses. Studio copies the files, writes the feed XML, checks each new file with `stat`, and then deletes the old copies. There is no public confirmation for a host with no public address.

    A failure stops the move. A retry continues from the first unfinished file. See [ADR 0287](0287-library-and-file-operations.md) items 30 and 31.

    A `manual` host that keeps names uses the library, package and upload records for the move. Studio skips the connector `stat` calls and the deletions for this host. The upload check verifies the feed bytes before the upload ends.

### File Hosts Page And Host Edits

39. The host card has one primary action for its condition. When the open vault lacks the key of the host, the primary button is **Enter the Key**. The menu then has **Check the Connection**. See [ADR 0362](0362-vault-and-keys.md) items 55 to 57.

    An open upload session offers **Upload It Yourself…**. A host of "Upload it yourself" that keeps names offers **Check the Upload** outside an open session. A host with an API offers **Check the Connection**, which opens the test list of item 51. A temporary area offers **Check the Upload** with a final address or **Move All Releases…** without one. See [ADR 0365](0365-file-host-connectors.md) items 32 to 34 for an SFTP host key.
40. The card menu has this sequence:

    - **Edit**
    - **Show All Files…**
    - **Back Up All Files…**
    - **Show in Folder**, on the desktop
    - **Find Other Feeds**
    - **Move All Releases…**
    - A separator
    - **Remove**

    It omits items that do not apply. The menu omits **Find Other Feeds** for a host that renames files or uses the temporary area folder. See [ADR 0365](0365-file-host-connectors.md) item 14 for feed search and [ADR 0350](0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) item 4 for the list on the card. An nsite menu also has **Check the Relays**. For a host that has an upload action and a connection test, the test is in the menu.
41. **Show All Files…** uses `GET /connectors/{id}/files`. The sheet "Files · {host}" groups files by folder. The columns are File, Size, "Used by" and "On the site". The last column shows the last check or "Not checked". "Show" selects all files, "Not in a feed" or "Different on the site". See [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 13 to 24 for the tree and file actions.
42. **Edit** of a folder file host shows Folder with **Choose Folder…** on the desktop and a text field on a server. When the user selects a different folder, the field says "Studio moves {n} files to this folder. The public addresses stay the same." The closed row "Show the {n} files" opens the list of paths. With no files, the line is "The folder has no files. Nothing moves."
43. **Save** copies each file to the same path under the new folder and compares each copy before deletion. If a copy fails, Studio deletes no file and keeps the earlier folder. If a path in the new folder holds a different file, **Save** moves nothing and the sheet names the file.
44. A host can get its first public address under [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 8. When the user changes the existing public address of a folder, SFTP or S3 host, each written feed moves. If Studio wrote one or more feeds, the form says "{n} feeds get a new address." **Save** opens one Review for all the written feeds. One upload covers these feeds. The draft of each written feed gets its new self link and `itunes:new-feed-url`.

    An unwritten feed gets its new address without Review because there is no public file at its earlier address.
45. For a folder file host, Review uses **Write to the Folder**, then **Check the Addresses**. See [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 19 to 21. Studio announces only feeds whose new address passes the check. Review offers **Save the Pointer File** for each feed. It gives the last written feed with `itunes:new-feed-url` set to the new address. The user uploads the pointer to the old address.

    The check sheet lists the pointer at the old address and shows "✓ Points to the new address" when it names the destination.
46. The public address move also applies to SFTP and S3 file hosts, with the same pointer steps when the addresses give separate files. If the two addresses give the same stored file, Studio writes the new self link and `itunes:new-feed-url` at the existing path. It needs no separate pointer file. Review says "Apps that use the old address find the new address only while the old address gives these files." See [ADR 0365](0365-file-host-connectors.md) items 22 to 24 for collisions, rollback and retry.
47. A folder or public address edit does not provide an HTTP redirect. See [ADR 0299](0299-feed-moves-and-retirement.md) item 168.

### Setup And Connection Test

48. Each host form has a setup panel beside the fields. At 390 px it is a disclosure "Steps for {provider}" above the fields. One UI data file holds the steps for each provider, their source page and the check date. A change to the steps checks the provider page. The R2 steps use the task 028 human check.
49. The S3 form puts "Provider" first, with "Cloudflare R2", "Amazon S3" and "Other S3 provider". Reports of HTTP 501 for `If-None-Match` and `If-Match` keep Backblaze B2 out until it passes the conditional write test. See [ADR 0365](0365-file-host-connectors.md) item 26.

    The selection changes the steps, "Endpoint address" placeholder and "Region" start value. Studio does not store the provider selection. A provider change keeps the values that the user entered, including an empty Region. When the user submits the form, an empty Region uses the selected provider's value.
50. The S3 steps give the sequence to make a bucket and its public address. Then they give the steps to make a key and enter the values. The key needs read, write, list and delete on this bucket only. Each step shows the provider's control name in bold. For Amazon S3, a step without a documented control name describes the action without a bold name.

    The SFTP steps help the user find the folder and public address and make a key pair. The nsite steps give the signer and relays. "Upload it yourself" keeps its hint and gives the steps to find the public folder address.
51. After **Add** and from **Check the Connection**, "Test of {name}" shows one row per check. Each row has one result line. The result is Pass, Warning or Fail. A Warning or Fail has one fix line below the result. It also has a control for the fix when Studio has one, such as **Edit** or **Enter the Key**. The sheet has **Test Again**.

    The card shows the result of the last test on one line. It says "Tested {date}: each check passed" or "Tested {date}: {n} checks need a fix", with the secondary button **Show**. Use "1 check needs a fix" for one.
52. The checks run in this sequence:

   - S3: login, write a probe file, refuse incorrect conditional writes, read the public probe, and delete it. See [ADR 0365](0365-file-host-connectors.md) item 26.
   - SFTP: connect, check the host key, log in, find the folder, write a probe file, test `posix-rename`, read the public probe, and delete it.
   - nsite: check the signer, each relay and each Blossom server.
   - Blossom: check each Blossom server. It asks for the signer at a write only.
   - For `local` and `manual` hosts with a folder, check that the folder exists. For `local`, write and delete one probe file. Check the public address with a file of a written feed. With no written feed, the Warning says "Studio checks the public address after the first write."
   - `temporary`: no test list. An area that the user has not kept shows its 7-day notice.

53. Studio reads the public probe address through the server and compares the bytes. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 65. For a probe, the read limit is the probe length plus one byte. A 404 gives "Make the bucket or folder public, or connect the custom domain to it." Another HTTP failure gives its status code. With no public address, the Warning says "Music apps cannot find your songs." and offers **Edit**.
54. The probe name starts with `.studio-probe-` so the host list skips it. The final check deletes it. When an earlier check fails, the test cleans up a probe that it wrote before it shows the results. The key needs permission to delete the probe.
55. At **Add**, the first login, folder or write failure stops the test and the add. A failed S3 conditional write or SFTP rename also stops the add. A missing public address does not stop the add. The sheet shows the remaining results after a successful add.

### Full Backup

56. The menu offers **Back Up All Files…** after **Show All Files…**. A `manual` host needs an open upload session to offer the backup. The backup copies each file of the host, including each file that no feed uses. The exclusions of this item and the limits of item 59 apply. The backup skips hidden folders and `.studio-probe-` files.

    For a `manual` host, the backup copies the files of each open session at their upload paths. The backup also copies the files in the host's folder, when it has one.
57. "Back up {name}" shows the file count and total size before the copy. On the desktop app, Folder has **Change…**. The first backup asks for the folder. The collection keeps the folder for that host.

    The shell without a folder dialog accepts a typed path with **Use This Folder**. A refused folder gives a field error. Each copy keeps its relative path.
58. The next desktop backup copies only new files and files with a different size or stamp. It deletes no file from the backup folder except a leftover temporary copy as described below. A file that the host no longer has stays in the backup folder. The sheet shows "Last backup {date}: {n} files" and **Back Up {n} Files**.

    The manifest `.studio-backup.json` keeps the backup date and each copied file's path, size, stamp and SHA-256. Studio writes to `{name}.studio-tmp` and renames it after the copy. A retry removes a leftover temporary copy. A backup with no new copies still records the date.
59. On a server, **Download as .zip** streams `{host name}-{date}.zip` with STORE and no temporary archive. The backup reads one file at a time so memory use does not exceed the largest file.

    Before the copy, the sheet gives a Warning when the file count or path depth limit makes the list incomplete. The Warning says "Studio found more than {n} files. The backup has only the first {n}." See [ADR 0365](0365-file-host-connectors.md) item 12 for the 5000-file and 6-part path limits. When Studio cannot read folders, the sheet gives their count before the copy.
60. The backup continues after a read failure. On the desktop, the result has one row for each unreadable file and its cause. The desktop result says "Studio copied {n} files." with **Show in Folder** as in item 11.

    On the server, the download starts before Studio reads the files. When a read fails, Studio adds `studio-backup-errors.txt` at the end of the archive. It has one line for each unreadable file and its cause. Before the download, the sheet says "When a file does not read, the zip has a list of it in studio-backup-errors.txt."

### Temporary Area With A Final Public Address

61. **Edit** has "Final public address" with "A feed works only at the address in it. Give the address where your files will be at the end. Studio writes no file to that address. You upload the files." With no address, the card says "Add the final public address to get your files for an upload." with **Edit**. Without a final address, the feeds keep their placeholders and have no announcement. When the user gives the area a final address, the core replaces each placeholder GUID and each placeholder file address. See [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) items 5 to 10 and 12 to 15 for the replacements, the limit and the expiry. Do not use the Studio server address as the final address.
62. The temporary area is a private copy of the final place. Studio writes files at the paths that their final addresses give. Studio records the write and its version when the files are in the area. Studio sends no file to the final address. It makes no public confirmation request after the local write. File adds, moves and renames in the area also check the local copy.

    Before the first write of a feed linked by address, Studio reads the public feed one time to detect an outside change. A move from another host still needs the public check in [ADR 0299](0299-feed-moves-and-retirement.md) items 41 to 45.
63. Review checks the file addresses in the feed below the final public address. The write puts only changed files into the area or folder. Review sends one request to the site for each address with no local file planned or present. This includes an address that has no valid local path. Review gives the missing-file Warning if neither place has the file. See [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 3 and 6 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 65.
64. After the write, "Upload it yourself · {host}" gives **Download as .zip**, the upload step and **Check**. **Check the Upload** on the card opens that sheet and checks the written feeds at once. A package can cover several feeds. It reads media from the area so it still works with `--hold-assets off`. With no saved package, there is no enabled .zip download. A later write keeps an earlier package entry when all of these conditions apply:

    - The path still has a file in the area.
    - The entry has no pointer address.
    - The check did not find the file at its address.
    - The new package has no entry at that path.
65. Studio holds the announcement until **Check** finds the feed file with the same bytes at its final address. An unchecked media file does not hold the announcement after the feed file matches. The announcement choice follows [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 19.
66. The menu of an active area with a final address gives **Keep This File Host** after **Edit**. The sheet starts the name field with the host name of the final address. It has **Keep This File Host** and **Cancel**. Above the field it says "This area becomes a file host of the type "Upload it yourself". Studio does not remove its files after 7 days." and "Your feeds keep their addresses. You upload the files to your site as before."
67. **Keep This File Host** keeps each feed GUID, address, draft and file path, so it needs no Review. The stored kind stays `temporary` with the mark `kept`. The files stay in the same user folder because it can hold the only audio and image copies with `--hold-assets off`.

    The files no longer expire after 7 days and count against the storage limit. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 59. The account cannot add a second area. See [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 9.
68. A kept host works the same for writes, uploads and **Check**. The card and form show "Upload it yourself" and omit the 7-day text. The final public address becomes the public address of the folder. The card label is "Public address" and the form field is "Public address of the folder". **Edit** refuses an empty address.

### Feeds Below A Public Address

69. Studio links an unlinked feed by address when its address is below the public address of exactly one host. That host is a folder file host, "Upload it yourself" that keeps names, or a temporary area with a final address, including a kept area. Studio checks on arrival of a feed and when a host gets its public address. A folder file host also needs a file at that path with the same GUID. See [ADR 0345](0345-catalog-and-overview.md) item 114 for the list of feeds that stay read-only.

    A host with an API uses the GUID of a listed file. Its layout detection still uses its files.
70. Studio skips the address link in these cases:

    - Studio deleted the feed on its host. See [ADR 0299](0299-feed-moves-and-retirement.md) item 117.
    - The address has a query or fragment.
    - The draft has a host move.
    - Another feed of the same host holds the path.

    The host gives the exact feed address for the path. Addresses with and without `www.` are different sites for this link. A temporary area also excludes a feed with no GUID and a feed that Studio already wrote.
71. A temporary area can link a feed whose file is absent. Until the first write, Studio reads the public feed through the host. If the area holds a file there with the same GUID, Studio uses that file. The first write creates the file only if the path is empty. **Use This File Host** follows these rules for a temporary area.
72. Before the first write of a linked feed, the temporary area can contain a different file at the feed path. Studio then opens no draft and writes nothing at that path. The API gives HTTP 409 `host_path_has_other_file` and "{path} is in this file host already, and Studio did not write it for this feed". The page says "Studio could not open the draft." The error step is "In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again." The Files sheet permits the delete and refuses a rename. Before the first write, an upload of another file to the feed path gives HTTP 409 `host_path_of_feed` and "{path} is the path of a feed on this file host". Its step is "Give the file a different name, then try again."
73. Before the first write, a change of public folder address removes the link if the feed is no longer below that address. Expiry also removes the link unless the area has a feed file with the matching GUID. A feed that loses its link keeps its public address and draft. A feed that keeps the link and needs a draft gets it from that file. See [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 10.
74. After an add or a save of a public address, File hosts shows one notice for the feeds Studio linked. It counts each feed once and uses release and page counts, for example "Studio can now write 2 releases and 1 page through “{name}”." The card shows the found layout.

    The add and update answers give `linked_count` and `linked`. The write that completes a reviewed address change also gives these fields.
75. For a new host, "Public address of the folder" starts with the common folder of the feeds with no file host. "Final public address" on an area with no final address uses the same start value. The server "Upload it yourself" form gives the field only for sites that keep names.

    With no common folder below one site, the field starts empty. The user can change it. "Studio found this address from your releases." shows only while the field has the found address. `GET /api/v1/connectors/suggested-address` gives `base_url` or `null`.
76. A public request with a failed HTTP status gives the address and status and the step "Upload the file to that address, or correct the public address of the file host." The API gives HTTP 502 `public_address_status`. The no-answer code is `not_reachable` for a failed confirmation. "Check the internet connection, then try again." applies only when no answer came.

## Rejected Options

- A download alone in Review leaves Studio without the addresses it needs to check, update and announce the feed.
- A GUID from the first uploaded address needs a second upload and depends on the site keeping the address.
- A screen for each file hides the complete upload list.
- A self link or a `feedUrl` on every upload can give an obsolete address and cause repeated uploads on sites that rename files.
- A refusal of every new feed address blocks work on a site that cannot replace an earlier upload.
- A read-only Folder field prevents the user from choosing a different folder.
- A public address edit without a pointer option gives apps at the old address no way to find the new address.
- Pointer files only for a folder host give other host moves no pointer when the two addresses need separate files.
- Setup steps alone delay detection of a wrong public address. A test list alone gives no setup help before the first error.
- A backup action in the Files sheet gives the host action a second location. A single desktop archive prevents incremental copies.
- A final address only in **Move All Releases…** prevents the temporary area from preparing files for the final place.
- A move to keep an area adds Review even though the feeds keep their addresses.
- Address linking for API hosts gives weaker evidence than the GUID of a listed file.
- A public confirmation or Warning after each local write assumes that the person has already uploaded the file.

## Open Points

- Check with a real Bandzoogle account whether a replacement keeps its address. Keep the check box in item 7 off for Bandzoogle until that check.
- Check whether Backblaze B2 supports both required conditional writes. Task 358 checked provider pages on 2026-12-19. The HTTP 501 evidence comes from third-party reports.
- Decide the picker row height in pixels and whether the other two apps need the same picker.
- Confirm the Review button name. **Upload It Yourself…** is the current label and the recommendation from finding 180.
- Decide whether **Show All Files…** needs a column for site addresses.
- Decide the new release folder name for a found pattern with a different style from its feed stem. One example is `The-Heycitizen-Experience` with `the_heycitizen_experience.xml`.
- Decide how to put the existing files of one release into the layout of its host.
- Decide the name of the temporary area and the initial picker type for a person with feeds from a site. The name recommendation is "Try it here (private)".
- Decide where a new artist page goes on a host with a found layout. One option is `matt_finlay/matt_finlay.xml`. Until then, item 36 applies.
- Decide whether an area with a final address should keep its 7-day expiry from the last write. The files can expire before the upload.
- A kept host consumes the one area folder. A new area after **Keep This File Host** would need a separate folder.
- **Remove** requires that no feed uses the host. Its confirmation says that the files stay. A new area then uses the same folder and applies its expiry to the earlier files. One option is to delete the folder files and tell the user in the confirmation.
- Check name styles on more sites. Studio reads the style only from names that are fields of the detected layout. A fixed folder such as `music` does not count.
- A move from an API host still requires the new file to be public before the old host can get a pointer. One option holds the pointer until **Check** passes.
- Decide whether a known hosting service such as Wavlake should supply the suggested address. The user can lack upload access there.
- Decide whether to link addresses that differ only by `www.` while keeping the feed address. See [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 19 to 22 for the copy reads.
- A reviewed address change links feeds when the write finishes. The File hosts page is closed and there is no notice. One option shows the notice on the open page.
- Review of an area uses "Studio writes {count} feeds to a folder" and **Write to the Folder**. Task 364 recommends the words of "Upload it yourself".
- The SFTP key sheet cannot offer **Accept the New Key** when the vault lacks the login key and the host key also changed. Task 356 leaves this case open.
- The real host and desktop app checks below remain open. See the [operator human checks](../runbooks/operator-human-checks.md).

## How This Decision Is Checked

Mechanical checks:

- `crates/api/ui-tests/welcome.test.mjs` checks picker groups, type order, icons, fields and the address suggestion. `crates/api/ui-tests/hoststeps.test.mjs` checks provider defaults, preservation of typed values and source metadata.
- `crates/api/ui-tests/hostcard.test.mjs` checks card actions, menu order, connection results, file filters and linked feed counts. `crates/api/ui-tests/manualupload.test.mjs` checks upload actions, row states, the new-address warning and pointer results.
- `crates/core/src/connector.rs` checks that a `manual` connector refuses a list, a direct write and a deletion. It checks that a verified connector accepts only the approved path and bytes.
- `crates/core/tests/placeholder_guid.rs` checks GUID selection, link addresses, address matching by SHA-256 and **Check** after a copy. It checks that a new manual feed and a moved placeholder feed have no self link. It checks that the deletion list excludes a shared file.
- `crates/core/tests/placeholder_guid.rs` also checks the planned archive paths, STORE and the full match necessary to record a manual upload.
- `crates/api/src/tests.rs` checks the live feed before save, write approval and the saved-path limit of **Show in Folder**. It checks one row for a shared file, a failed read, acceptance of different bytes and the new diff. It checks a verified change of feed address and a link without `feedUrl` when the replacement check box is off. It also checks a deletion row for an address that still answers.
- `crates/core/tests/pipeline.rs` checks that a verified address supplies the `feedUrl` of a matching draft link. The changed draft stays for Review.
- `crates/api/src/tests/host_folder_move.rs` checks preserved paths, bytes and public addresses, and refuses a conflicting target.
- `crates/api/src/tests/host_address_move.rs` checks the written feed count, the connector address before Review, and the new self link and `itunes:new-feed-url`. It checks the pointer rows of a folder move. It checks that a feed without a write gets its new address without a move draft. For SFTP and S3, it checks that the move uses the same stored path without a separate pointer. `crates/core/tests/pipeline.rs` checks that the pointer's `itunes:new-feed-url` names the new address.
- `crates/api/src/tests/host_layout.rs` checks the layout lock, move retry, file list and desktop and server backups.
- `crates/core/src/inventory.rs` checks the replacement folder and the folder that holds most of the release files.
- `crates/core/src/host_layout.rs` checks a host with no feed, one pattern and mixed patterns. It checks that a selection stays and that each layout gives the feed and media paths. It also checks the layout and naming style from linked addresses.
- `crates/core/src/connector/s3.rs` and `crates/core/src/connector/sftp.rs` check probe results and cleanup. `crates/core/src/host_backup.rs` checks incremental copies, the file limit warning and files of open manual sessions.
- `crates/core/tests/pipeline.rs` checks that a new temporary feed writes each file at its planned path without a public request. It checks missing files, stored .zip entries and the announcement after a feed match.
- `crates/core/src/address.rs` checks a link with one applicable host. It checks that two matching hosts or an API host alone give no address link.
- `crates/api/src/tests.rs` checks the common folder suggestion and the .zip after removal of library files. It compares the feeds, drafts and library file paths before and after **Keep This File Host**. `crates/api/ui-tests/errors.test.mjs` checks the HTTP status and host path error steps.
- `bash tools/gate.sh` must pass before a commit. See [ADR 0387](0387-process-packages-and-releases.md) item 61.

Visual checks with `tools/drive-ui.mjs`:

- Examine each picker at 1280 px and 390 px in both themes. Open and close each menu. Examine the form for each answer of "Upload it yourself". Examine the save notice with and without an open dialog.
- At those widths, examine both upload modes in each shell before and after a check. Include a checked row, an open row, an unmatched address and a changed feed address. Check the upload sheet at 390 px and 761 px.
- At those widths, examine the card menu, the locked and unlocked layout select, and **Show All Files…**. Include the folder edit with its count and open path list. Include the address edit with its count, Review and the upload sheet with pointer results.
- At those widths, examine the provider panel, the disclosure open and closed, the test list and its card result. Examine the first and second backup plans, a refused folder and the copy notice. Check the fit at 390 px and 761 px.
- At those widths, examine the temporary area with and without a final address. Examine its Review warning, upload sheet, keep sheet and kept card. Examine the linked-feed notice, found layout, suggested address and the error for a different file. Check the sheets at 390 px and 761 px.

Human checks:

- Use a real Bandzoogle account to upload the files. Paste the addresses. Check if a replacement keeps the earlier address.
- In the desktop app, check the save notice and **Show in Folder**. Use the system dialog to choose a backup folder. Check that **Show in Folder** opens it.
- Upload to a real file host. On the server, unpack the files from **Download as .zip**. Check the layout. Use **Check** on the uploaded files.
- Compare layouts with the files of a real collection. Change the layout of a real host that has no public file. Compare the paths after the move.
- On a real host, change the public address of a written feed. Upload the pointer at the earlier address. Use **Check the Addresses** to check the pointer result.
- Use the provider steps on real Cloudflare R2 and Amazon S3 accounts. Compare the control names with the live consoles. Open the test list of a real file host and check each result.
- On the server, write a page to a temporary area with the final public address of a real site. Download the .zip file. Unzip it. Upload the folder to the site. Select **Check**.
- On the deployed server, write a release with audio to an area with a final address on a real site. Unzip the files. Upload them. Select **Check**. Check playback in a podcast app.
- Use **Keep This File Host** on that area. Edit the release title and check the next upload.
- On the deployed server, add "Upload it yourself" with "Yes, my site keeps them" for a collection with unlinked releases under one folder. Check the suggested address and the notice after the add.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0293 | 1: 4, 5, 7, 8. 2: 7, 8. 3: 8. 4: 13. 5: 3, 4. 6: 9. 7: 9. 8: 9. 9: 10. 10: 10. 11: 10. 12: 13. 13: 13, 18. 14: 13, 19, 20, 23. 15: 11, 12, 19, 20, 23. 16: 20. 17: 8, 21. 18: 22. 19: 23. 20: 24. 21: 23. 22: 24. 23: 25. 24: 25. 25: 25. 26: 26. 27: 26. 28: 27. 29: 27. 30: 28. 31: 28. 32: 28. 33: 29. 34: 30. 35: 30. 36: 31. Consequences: 8, 9, 13. Open Questions: Open Points. Checks: How This Decision Is Checked. |
| ADR 0348 | 1: 6, 42. 2: 42. 3: 43. 4: 43. 5: 44. 6: 44, 46. 7: 13, 45. 8: 45. 9: 45. 10: 44, 45, 46. 11: 46. 12: 44. Consequences: 44, 45, 47. Checks: How This Decision Is Checked. |
| ADR 0354 | 1: 48. 2: 49. 3: 50. 4: 50. 5: 48. 6: 51. 7: 51. 8: 52. 9: 53. 10: 54. 11: 55. 12: 51. 13: 40, 56. 14: 56. 15: 57. 16: 57. 17: 58. 18: 58. 19: 59. 20: 59. 21: 59, 60. 22: 60. Consequences: 48, 54, 58, 59. Open: 4 and Open Points. |
| ADR 0359 | 1: 1. 2: 2. 3: 3. 4: 2. 5: 4. 6: 5, 6, 7. 7: 6. 8: 6, 9, 10. 9: 7. 10: 11. 11: 12. 12: 12. 13: 11, 12. 14: 13. 15: 13, 14, 15, 45. 16: 16. 17: 20. 18: 21. 19: 22, 23, 24. 20: 25. 21: 17. 22: 32. 23: 33, 34. 24: 35. 25: 32, 36. 26: 37, 38. 27: 39, 51. 28: 61. 29: 40, 66. 30: 41. Consequences and Non-goals: 2, 5, 15, 17, 32 to 38, 47. Open Points: Open Points. Checks: How This Decision Is Checked. |
| ADR 0360 | 1: 62. 2: 62. 3: 63. 4: 64. 5: 62, 65. 6: 61. 7: 39, 64. 8: 66, 67, 68. 9: 66, 67, 68. 10: 61. 11: 69, 70, 71, 72, 73. 12: 33, 35, 69. 13: 36. 14: 74. 15: 75. 16: 76. 17: 76. 18: Scope note. See Open Points. Consequences and Invariants: 62 to 65, 67, 69. Open Points: Open Points. Checks: How This Decision Is Checked. |
