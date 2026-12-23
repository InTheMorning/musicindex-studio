# Findings Of Local Use On 2026-11-06

Date: 2026-11-06.

Status: advisory, and open. This review records the problems found during local use of the desktop app. It states no rule. A rule needs an ADR.

The operator runs `target/release/studio-desktop-app` on a Linux computer, from the current `main` (`143e0b9`, version `0.1.0-rc.19`). This binary is not an AppImage, so it uses the system WebKit and GStreamer. It uses the default data folder.

## Findings

### 1. The App Loads Very Slowly

Corrected for the next candidate (ADR 0124 item 28). On Linux with an NVIDIA card, the app starts itself again one time with this variable. The first load of the app took a very long time before this correction.

The terminal showed many lines of "Failed to import DMABuf with file descriptor". The computer has an NVIDIA GeForce GTX 750 Ti and an X11 session. The app sets no WebKit renderer option.

With `WEBKIT_DISABLE_DMABUF_RENDERER=1`, the app loads fast and the lines stop. One computer gave this result. No test examined the AppImage or a different graphics card.

### 2. The Warning Of The Account Export

Corrected for the next candidate. The warning of the export sheet did not tell the user the risk.

The texts are in `crates/api/ui/move.js`, lines 50, 51 and 118. The user guide has the same statement in `docs/user-guide/start-on-desktop.md` and `docs/user-guide/account.md`. ADR 0107 item 5 gives the facts for the sheet. The archive holds the feeds, the drafts, the versions and the people with no encryption. The vault and the grant vaults stay encrypted.

The sheet now says: "A person who has this file can read your feeds, drafts, versions and People list. Your passwords and keys stay locked in your vault. Keep this file private."

### 3. The Nostr Sheet Does Not Offer The People Of The User

Corrected ([ADR 0137](../archive/adr/0137-the-people-list-fills-nostr-keys-and-open-entries.md)). The sheet "Find a Nostr profile" searched only by npub, NIP-05 address or name. It did not show the Nostr keys of the People list, so the user had to search for a key that Studio already had. The requirement is wider than this sheet: each field that a person can fill must offer the People list.

"Pick From Your People" is now in three locations: the recipients, the credits and the support links (task 066). The sheet is one component, `NostrSheet` of `crates/api/ui/editor.js`, and ADR 0123 gives each Nostr key field that sheet. The sheet now lists the people with a key, and an open credit and an open recipient have "Fill from a Person". The inventory of the other fields is in the ADR.

### 4. The Outline Of An Album Has No Clear Structure

Corrected for the next candidate (ADR 0135). Only "Live shows" had a heading, and no heading ends its group, so the rows below it look like parts of that group. The tracks have no heading. The outline has four forms of row and two left edges. An empty "Live shows" takes two rows, and one of them is a blue link.

In an album with 19 tracks, the feed rows are below the track list. The user must scroll through each track to find them. The left panel uses levels: an artist holds its releases, and the page of the artist holds its settings. The album mixes its content and its settings in one list.

The direction is open. Published documents of other products show three patterns:

- The head of the object leads to its settings, and the list holds only content. Discord opens Server Settings from the server name. The Team Home of Linear has a shortcut to team settings. The album editor of Bandcamp has the track listing in its left column.
- One settings destination has its own tabs. Transistor has Settings at the bottom left of its menu, with an RSS Feed tab in it. Apple tells macOS apps not to put critical items at the bottom of a sidebar.
- The list collapses. Apple recommends disclosure controls for a sidebar with a lot of content, and a maximum of two levels.
- The edit page has tabs for each level of settings. Search summaries of the SoundCloud help center give Basic Info, Metadata and Permissions. Third-party guides give the tabs of the Apple Music info window and of the MusicBrainz release editor.
- The list is one row, and it opens in the main area. Apple Podcasts Connect and Spotify for Creators work in this way for a podcast.

The page behind the outline head has the settings that a user changes often, and "Feed settings" has the settings that a user seldom changes. Proposal, with no decision: the panel holds only the tracks, and the head opens the album page. The first tab of that page is the current page, and the other rows become later tabs. The operator selected this proposal from mockups, with a select menu at a narrow width.

### 5. Studio Uses The Sizes Of macOS And iOS

Corrected for the next candidate (musicindex ADR 0041 R-SCALE-4). The operator selected this table after a compare of screenshots. With touch, Studio already has the iOS sizes. With a mouse, Studio uses the web scale of musicindex ADR 0029. It must change to the macOS table of musicindex ADR 0024 R-TYPE-1 and R-TARGET-1.

| Value, with a mouse | Now (`type.web`) | New (`type.desktop`) |
|---|---|---|
| Body | 15 / 22 | 13 / 16 |
| Headline | 15 / 20 | 13 / 16 |
| Title 1 | 28 / 34 | 22 / 26 |
| Large Title | 34 / 40 | 26 / 32 |
| Smallest text | 11 | 10 |
| Target, default | 32 | 28 |
| Target, minimum | 24 | 20 |

The change applies to each mouse profile, also to a browser on a server, because the UI has no code for one shell (ADR 0124). musicindex.org keeps the web scale, so Studio and that site have different sizes with a mouse. v4vmm uses the macOS table, as musicindex ADR 0029 records.

The operator confirmed this scope: the desktop app and the web app are a little too large, and the website stays as it is. "A little" can be less than the change in the table. The operator also gave a screenshot of the Apple Music web app. Its sidebar rows are 40 px apart in that image, and its text does not look like 13 px. The zoom of that image is not known, so these are not measured values. 
The change also gave a group row the height of the target plus 16 px, and the body text the line height of the table. It corrected the place of a field label and the inner space of a field with several lines.

### 6. The Tray Icon And The Close Of The Window

Corrected for the next candidate (ADR 0124 item 29). A left click on the tray icon did nothing on Linux. No message told the user that a close of the window keeps the app in the tray.

The first fault was a limit of the `libappindicator` backend, not of Linux. With i3 and `snixembed` on a virtual screen, that backend gave no left click, and the `ksni` backend opened the window. The app now uses `ksni` on Linux. With no tray host it shows no icon, so a close quits. The first close asks what to do, and Settings changes the choice.

### 7. One Announcement Check Box At The Write

Corrected for the next candidate (ADR 0136). A user who saves frequently also sent many podpings. Requested change: one check box replaces the two settings of ADR 0052 items 5 and 6. It is at the Write button, and the user sets it for each write.

The hub sends the podping, so one check box loses only the choice of a pubnotify with no podping. These items need a decision in the record that changes ADR 0052:

- The planned announcements are a part of the diff ID (ADR 0052 item 12). A change of the check box must not make the user approve a new diff.
- The start state of the check box.
- A granted write has no Write button, so it needs a fixed rule.
- A change set writes many feeds, so it needs one check box or one for each feed.

### 8. A Preview In The Nostr And Artwork Rows

Corrected ([ADR 0147](../archive/adr/0147-the-nostr-and-artwork-rows-show-a-preview.md)). The rows now show a small preview. The artwork row uses the image of the page. The operator selected a request to the relays when a page opens, so that the Nostr row shows most profiles.

### 9. The Text Of Lock Against Import

Corrected in the working tree, with no commit. The text did not tell the user three facts. The lock is a request. It can stop a move to a platform that imports the feed. The email address is public.

The new text is in `crates/api/ui/feedfacts.js`, `crates/api/ui/editor.js` and `docs/user-guide/edit-album.md`. The facts come from the `podcast:locked` page of the Podcasting 2.0 documentation. The statement about a move is a conclusion from that page.

### 10. "Other" Hides Parts Of The Share Bar

Corrected for the next candidate (ADR 0133). With six recipients at 16.7 %, the bar shows three parts and "Other" at 50 %. `shareParts` in `crates/api/ui/values.js` names at most three parts. Requested change: "Other" stays at a maximum of about 10 %.

### 11. The Time Of The Automatic Lock

Corrected ([ADR 0142](../archive/adr/0142-a-user-selects-the-time-before-the-vault-locks.md)). Requested change: a setting on the Settings page gives the time before Studio locks. ADR 0055 item 16 fixes the time of the server at 10 minutes with no use of a vault secret. The user guide states that the desktop app does not lock the vault by itself, so the setting adds a new function on the desktop.

The setting is one select menu. The desktop starts at "Never". The server keeps 10 minutes at first and has a maximum. A longer time keeps a vault key in the memory of a public server for longer.

### 12. The Export Does Not Tell The User How To Import

Corrected (ADR 0149 item 11). "Import an Account File…" makes a new collection in the app. The text below gives the fault. "Move Studio" named an import, but Settings had no import and no text about where it is. In ADR 0107 item 9, the import on the desktop is only on the first page of a collection with no feed. An import thus cannot replace data. The user with data must use a new data folder with `--data-dir`.

`crates/desktop-app/src/main.rs` reads no `--data-dir`, so the Tauri app always uses its default folder. A user of the installed app with feeds therefore cannot import without the command-line shell. The text of the first page also says "Moving from a different server?", and the file can come from a desktop.

### 13. Many Collections In The Desktop App

Corrected ([ADR 0149](../archive/adr/0149-the-desktop-app-has-many-collections.md), task 097). Requested function: the desktop app can change between collections. One default folder holds each collection as a subfolder. The app can make, overwrite and delete a collection. Tests of a new start, an import and an export now need scattered data folders.

This function also gives finding 12 a solution, and it changes the rule of ADR 0107 item 9 that an import cannot replace data. Mockups come before an ADR ([ADR 0124](../archive/adr/0124-the-desktop-app-is-a-tauri-window-on-the-local-api.md) owns the current data folder). The record must decide these items:

- The move of the current data folder into a subfolder.
- The stop of the current collection, with a write that runs (ADR 0124 items 16 to 21).
- Connected apps and queued announcements of a collection that is not open. Only the open collection runs, so a granted write to another collection fails.
- A separate vault for each collection, with its own passphrase.
- Two collections with the same feed can overwrite each other on the file host. One feed is in this condition on 2026-11-06.
- A delete and an overwrite remove local data only. They need a confirmation sheet, and they change nothing on a file host.
- The route for the change. The UI has no code for Tauri, and a server must not have this function.

### 14. The Journey To Move A Release To A Different File Host

Corrected ([ADR 0148](../archive/adr/0148-a-move-keeps-the-old-files-until-the-user-reviews-the-deletion.md), task 096), except the redirect gap below. The steps below describe the state before that correction. This trace comes from the code and the user guide. No person ran it on a real file host.

1. The user connects the new file host in **File hosts**.
2. The user opens the release and selects **Files**.
3. **File host of the feed XML** puts a feed move into the draft.
4. **Default file host of the release files** changes only the host of new files. This change is not in the draft.
5. For each file, the user opens its line and selects **Move to**. This adds a copy, a change of the address and a deletion to the draft. A file that is not in the library asks first, and the write waits for its download.
6. Review shows the move and the operations. The user writes.
7. The write sends the files and the feed, reads the destination, writes the pointer file and records the new host. Then it does the deletions.
8. The hub gets the two addresses after 30 seconds.

The first three small items below had corrections for the next candidate: the user guide states the deletion of **Move to** and the pointer file, the removal message names a move, and the select of the feed XML host leaves out a Blossom host. The core already refuses that move, with no public address.

The trace found these gaps:

- ADR 0009 item 4 gives a move of some or all files. No action moved all the files of a release or all the releases of a file host. ADR 0148 adds both actions.
- A user could move the feed and leave the files on the old file host, with no warning. ADR 0148 item 15 adds a notice.
- **Move to** also deleted the file from before. ADR 0148 keeps that file until the user reviews its deletion.
- No connector gives `can_redirect` true, so each move gives a pointer file. The redirect path has only a test connector, and the UI and the guide offer two results.
- A removal of a file host with feeds tells the user to remove the feeds from the collection. A move is the correct advice for a user who leaves that file host.
- The select of the feed XML host lists each connector, also a Blossom host, which cannot keep a feed XML. The result of that selection is not examined.

This research used published documents. No person examined the signed-in screens of these products. The ADR must also examine the outline of a publisher feed and of a playlist.

### 15. The Desktop App Has No Size Control, And The Tiles Are Small

Corrected for the next candidate (ADR 0134). A browser can zoom a page, and the desktop app cannot. Settings now has the five UI scale levels of v4vmm, and a release tile has a minimum width of 200 px.

The terminal also shows a warning that `libayatana-appindicator` is deprecated. The tray library of Tauri causes it, it does not show outside a terminal, and it stays.

### 16. The Focus Ring Of A Select Menu

Corrected for the next candidate (musicindex ADR 0041 R-SCALE-4 item 6). The ring was too heavy, and it did not match a text field. The ring is now 2 px with no gap.

### 17. Test Data From Production

Corrected (ADR 0149 items 8 to 10). "Copy This Collection…" keeps the file hosts and the vault. A check of the tile dimension needs four real releases. The operator wants an easy way to bring the file host settings from production to a test collection. Finding 13 can cover this.

### 18. The Player Gives No Feedback At The Start, And Its Cursor Is Offset

The feedback and the position bar are corrected for the next candidate. The long wait did not reproduce. In the desktop app, a song took a long time to start, and the user saw no change during the wait. The fill of the position bar and its cursor were at different positions.

The bar now draws both from one value, and a check in WebKitGTK showed that they agree. The play button now keeps its mark for the first 400 ms of a start, then shows a waiting animation, and it becomes Pause only when the audio starts. So a quick start goes from Play directly to Pause. The page paints before playback starts. On 2026-11-07 the operator confirmed the change of the button in the app.

This run used the plain binary, not an AppImage. It uses the system GStreamer with all its plugins, so the shorter plugin list of ADR 0124 item 26 does not apply.

A measurement on 2026-11-06 used `gst-launch-1.0` with this system GStreamer, a public MP3 address and a fake audio sink. With a new plugin registry, the first buffer took 12.89 s. With the registry from that run, three runs took 0.74 s to 0.77 s. This measurement did not use WebKit or a sound device.

One timed Play on 2026-11-07 used the plain binary and `GST_DEBUG=2`, on the computer of the operator. The operator gave a wait of about 1 to 2 s. The log has no event for the click or for the first sound, so it does not measure the wait. The log has no error. The decoder had its stream 1.305 s after GStreamer started in the app process, and a plugin scan ran in that run. This log does not prove the cause of this wait.

One timed Play on 2026-11-07 used the AppImage of `0.1.0-rc.19`, with its own data folder. The operator gave a wait of less than 1 s. In that log, the decoder had its stream 0.779 s after GStreamer started, and no plugin scan shows. The AppImage holds its own libraries, so this comparison does not prove that the scan caused the difference. No timed Play used the AppImage of `0.1.0-rc.20`.

The earlier long wait did not reproduce, and its cause is not known. No change corrected it. Each result is one run of one song. Examine this finding again if a later Play takes 5 s or more.

### 19. A Node Key Shows As A Lightning Address

Corrected for the next candidate. The page of a person named a node key "Lightning address". Two paths stored a node key with the type "Lightning address": the form "Add a Wallet", which starts on that type, and a wallet from the Lightning address of a Nostr profile. A picker could then write that type with a node key into a feed. The core now gives a wallet its type from its address (ADR 0098 item 26). This also corrects each stored row at a read.

The labels are now "Node address" and "LNURL address" ([ADR 0138](../archive/adr/0138-the-names-of-a-wallet-address-and-the-correction-of-a-wrong-key.md)).

### 20. A Wrong Nostr Key Has Only The Button Add

Corrected ([ADR 0138](../archive/adr/0138-the-names-of-a-wallet-address-and-the-correction-of-a-wrong-key.md)). "More from your feeds" showed a Nostr key of a different account with a warning. Its only button was "Add", which is not a correction. The row now has "Correct the Feeds", which opens "Check your feeds", and "Add Anyway".

### 21. The Selector Of The Default Address

Corrected ([ADR 0139](../archive/adr/0139-the-default-address-is-on-its-row.md)). The select menu "Default address" on the page of a person repeated the rows below it. The operator asked for inspiration from other products, and selected a button on each row from the [examples](../research/2026-11-06-default-address-examples.md).

### 22. A Change Set Can Write With No Diff On The Page

Corrected for the next candidate. "Correct 1 Feed" opened the review page with each feed row closed, and "Write 1 Feed" was in the toolbar. The user could thus write without a diff on the page. A check with test data showed that the write did not occur before the select of "Write". The review now opens the diff of the first changed feed. With many feeds, the other rows stay closed.

The same test showed one line for each role in a row of "Check your feeds". The rows now give one line for all the roles. The page title now agrees with the row that opens it.

### 23. A Credit Name Row Does Not Tell What It Does

Corrected ([ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md)). A row "Credit name" showed the values of a match, with no words for what the match does, and the same Nostr key showed in a second row. The rows are now in a fold, and each row gives its feeds and roles.

### 24. The Sheet Add a Wallet And The Remove Buttons

Corrected ([ADR 0141](../archive/adr/0141-the-form-of-add-a-wallet-comes-first.md)). The form was below a long list of payees, and a select of a payee added it at once and closed the sheet. The form is now first, and a payee fills it. The buttons that remove a link of a person did not have the destructive role of ADR 0037, and they have it now. The default address is now always first (ADR 0139 item 7).

### 25. The Addresses Of A Wallet Cannot Be Edited

Corrected ([ADR 0141](../archive/adr/0141-the-form-of-add-a-wallet-comes-first.md) items 6 to 8). The page of a person showed the addresses of a wallet with no way to change them. "Edit" now reuses the sheet "Add a Wallet", as the operator asked (ADR 0123).

### 26. A Row Of "Check Your Feeds" Does Not Name The Track

Corrected ([ADR 0143](../archive/adr/0143-a-feed-row-names-the-tracks-of-a-person.md)). A row in the group "Correct" gave the feed, the address and the role. It did not name the track that has them, so the row was not very useful for a feed with many tracks.

### 27. An Open Recipient Has Too Many Controls

Corrected ([ADR 0144](../archive/adr/0144-recipients-use-one-picker-and-sort-by-split.md)). An open recipient had three rows of buttons, three ways to add or fill a recipient, and move buttons. The operator selected one sheet and a short row from a mockup, and asked that the rows sort by split.

### 28. The Bar, The Focus Ring And The Copy Row

Corrected ([ADR 0144](../archive/adr/0144-recipients-use-one-picker-and-sort-by-split.md)). The share bar kept the sequence of the file when the rows had the sequence of the splits. A group clipped the sides of the focus ring of a row. The row "Copy from a Feed" was at the end of the sheet, far from the top. The ring now is inside the row, the bar has the sequence of the rows, and the row is after the form ([ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md)).

### 29. The Sheets That Add A Value Are Different

Corrected ([ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md)). "Add a Recipient" had a search of musicindex, and "Add a Wallet" did not. The operator asked that the sheets are the same, and selected one layout for four sheets from a mockup. Long lists now fold.

### 30. The Sheet "Copy From A Feed" Is Hard To Read

Corrected ([ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md) items 9 to 13). A row showed a full key on many lines and no account, so wallets on one shared node looked like duplicates. A row that the list had showed a checked box when the footer showed 0 selections. The tracks were below the recipients, and the search needed a button.

### 31. Two Searches Of musicindex Gave Different Results

Corrected ([ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md) item 3). "Find on musicindex" searched only artist and label feeds, and "Copy from a Feed" searched only the other feeds. So one text found a feed in one sheet and nothing in the other. All these sheets now use one search.

### 32. The Credit Name And Nostr Sheets Have No Search Of musicindex

Corrected ([ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md) items 14 and 15). The operator asked for the reused search in the credit picker and the Nostr picker. "Add a Credit" had it already. "Add a Credit Name", "Add a Support Link" of a person and "Find a Nostr profile" now have it. The search of musicindex is limited now, and Studio adopts the engine of Stophammer and v4vmm later.

### 33. The Words Of An Artist Or Label Link

Corrected ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md)). The section "Artists and labels" did not tell that it makes a link to a page. The controls now say "Link to an artist or label page".

### 34. A Value That Is Already There Lost Its Content

Corrected ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md)). A row that a list had already showed only a text in the place of its line. A Nostr result in the feeds could have no picture. Each row now keeps its content, in gray, with a tag.

### 35. A Credit Name Has No Edit

Corrected ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md) item 6). Only a wallet of a person had "Edit" (ADR 0141). A credit name and a support link had only "Remove".

The drive of this correction also found that "Add a Credit Name" with no Nostr key gave an error, because the form sends a null key and the route refused it. The route now takes it.

### 36. The Credit Picker Takes Only The Author Of A Feed

Corrected ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md) item 8). A selected feed filled the whole release artist text as one name. It now lists the credits of the feed and its tracks. The change needs no new search. A search by the name of a contributor waits for the new search of Stophammer.

### 37. The Lists Of The People Page Do Not Fold

Corrected ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md) item 10). A long list of suggestions moved the payees far down the page. Each list now folds. The tag of a value that is already there also has the accent tint now.

### 38. Studio Does Not Tell The User About A Change From Outside

Corrected ([ADR 0150](../archive/adr/0150-studio-shows-a-change-from-outside-when-a-page-opens.md), task 098). Studio found a change from outside only at "Read Again" or as a refused write. The Releases page and each feed page now show it when they open, and a feed page also compares the address of musicindex.
