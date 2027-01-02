# Operator Human Checks

This runbook is the one list of the open human checks of Studio. A human check uses the operator's data, a real file host, the server or a device. The main session does each agent check before it adds a check here. If the agent can later do a check with test data, the agent does it and records the limits.

This runbook makes no rule. Each check names its owner: a task file, a review file or the checks file of a candidate. A check with the words "closed task" has no other owner than this list. Git keeps the task file.

When a check passes, record the result in its owner and remove the item here in the same change. When a task adds a human check, add the item here in the same change.

## State On 2026-12-21

- On 2026-12-23, the main session deleted the files of the closed tasks. It put each open human check of these tasks in this list.
- On 2026-12-29, the UI files of the server were equal to the files of the tag `v0.1.0-rc.47`. Thus the server runs rc.47, and Server items 1 to 30 can run now.
- On 2026-12-21, a review of the documents added the open checks of tasks 318, 323 to 325, 333, 335, 336, 357 and 358 and of the candidates rc.41 and rc.43. Their owners gave these checks as open, and this list did not have them.
- On 2026-12-11, the agent compared the older human tests with the current UI and the later records. The section "Older Checks" gives the result. Eight of the older steps needed no person. The agent did them on the same day, and each one passed ([agent checks of the older steps](../reviews/2026-12-11-agent-checks-of-older-steps.md)).
- On the same day, the agent closed the check of task 308 and the Blossom part of task 310 ([agent checks of tasks 308 and 310](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)). The agent also tried Server items 6 to 9 in an iOS simulator. The simulator could not connect to the test server, so these items stay open for the iPhone.
- On 2026-12-05, the operator asked the agent to do the desktop checks of tasks 252, 253, 254, 256, 258, 261 and 289. The agent used the release binary of `91a687f` on Xvfb. Each owner has the result. The checks found findings 104 to 110 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The agent corrected findings 104 to 110 on 2026-12-05, and the second **Undo** of task 252 then passed in the agent check.
- On 2026-12-06, the agent did Server items 6 to 9 in WebKitGTK at 390 px with touch, and closed the check of finding 105 ([agent checks of 2026-12-06](../reviews/2026-12-06-agent-webkit-checks.md)). Items 6 to 9 stay open for the iPhone, because WebKitGTK is not Safari.
- The agent environment has no GitHub login and no SSH access to GitHub. The operator does each push, each release and each deploy.

## Desktop App, Release Binary Of `91a687f` Or Later

1. rc.30 step 8: in the installed app, KeePassXC shows the program path.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md) and [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), row 14.
2. Task 284: retire a release on a real file host. The Retire block shows its steps before the write, within the 10 minutes and after them.
   - Owner: [task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md), "Visual Acceptance Criteria".
3. Task 285: open the test release again in the four apps of the research note.
   - Owner: [task 285](../tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md), "Visual Acceptance Criteria", and open point 1 of [ADR 0371](../adr/0371-tracks-audio-files-and-dates.md).
4. Task 306: with the real collection, make an artist page from a group of "No artist yet". Examine Review before **Write**.
   - Owner: [task 306](../tasks/studio-v1-task-306-one-artist-for-many-releases-ui.md), "Acceptance Criteria".
5. Task 310: connect no signer. Open the Review of a change set that has a feed on a relay host. **Connect a Signer** connects the signer, and **Write** then writes each feed. The same check with a Blossom host passed with a test signer ([agent checks](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)).
   - Owner: [task 310](../tasks/studio-v1-task-310-a-signer-control-on-the-change-set-review.md), "Acceptance Criteria".
6. Task 348: on a release with an S3, R2, SFTP or folder file host, open **More** of one track and select "Replace the Audio File…". Select an MP3 from this computer. Review shows the Warning "Replaces the audio file at the same address". Select **Write**.
   - Then open the audio file address of that track in a browser: the new audio plays, and the address did not change.
   - The agent checks used a local folder host with no write.
   - Owner: [task 348](../tasks/studio-v1-task-348-a-replaced-audio-file-keeps-its-address.md) and [ADR 0371](../adr/0371-tracks-audio-files-and-dates.md).
7. Task 333: lock the vault. Open it with the recovery key, and select **Keep the Old Passphrase**.
   - Owner: [task 333](../tasks/studio-v1-task-333-the-desktop-unlock-takes-the-recovery-key-and-makes-a-new-vault.md), "Acceptance Criteria".
8. Task 335: make a new recovery key. Then change the passphrase with it.
   - Owner: [task 335](../tasks/studio-v1-task-335-settings-lock-changes-the-passphrase-and-makes-a-recovery-key.md), "Acceptance Criteria".
9. Task 336, with the keyring of your computer: start the app, export a collection, lock it and use it again. No passphrase question shows. Open a second collection: no question shows.
   - Then select **Lock Studio**. The Unlock page stays until you type the passphrase.
   - Owner: [task 336](../tasks/studio-v1-task-336-one-keyring-key-for-the-computer-and-fewer-questions.md), "Acceptance Criteria" and "Main Session Review, 2026-12-15".
10. Task 324: in the app, examine **Show in Folder** and the download notice. Then do an upload to a real file host.
    - Owner: [task 324](../tasks/studio-v1-task-324-one-upload-sheet-and-show-in-folder.md), "Status".
11. Task 325: change the folder layout of a real file host, with the move of its files.
    - Owner: [task 325](../tasks/studio-v1-task-325-the-file-hosts-page-and-the-folder-layout.md), "Status".
12. Task 357: save a backup of a file host to a folder from the system dialog. **Show in Folder** opens the folder.
    - Owner: [task 357](../tasks/studio-v1-task-357-the-full-backup-of-a-file-host.md), "Result, 2026-12-19".
13. Task 358: do the setup steps of the form on a real Cloudflare R2 account and a real Amazon S3 account. Compare each control name with the console of the provider.
    - Owner: [task 358](../tasks/studio-v1-task-358-the-setup-steps-of-a-file-host.md), "Result, 2026-12-19".
14. rc.41 step 3: with a copy of your collection, open **File hosts**. Each file host shows a folder layout that agrees with its files.
    - Owner: [the checks of rc.41](../reviews/2026-12-15-rc41-checks.md).
15. rc.43 steps 2 to 4, on a release with an S3, R2, SFTP or folder file host: write a transcript file, rename a file in "Show All Files…", and move an audio file with **Move the File**.
    - Owner: [the checks of rc.43](../reviews/2026-12-19-rc43-checks.md). That file gives the result that each step must show.
16. Closed tasks 247 and 328 to 330: do these steps with the real collections.
    - In `tj`, select **Make an Artist Page** on a group of "No artist yet", and search "elija". Select "Elijah Lied". The form of a new artist page opens with the name Elijah Lied (closed task 328).
    - Open the read-only Elijah Lied release, then **Issues**. It shows a Notice with no button (closed task 247).
    - Export the collection "clean" while it is open. The sheet asks for a passphrase, makes the vault and exports. Then import the archive (closed task 329).
    - Export a collection that is closed and has no vault. The sheet says to open the collection first (closed task 329).
    - Export HeyCitizen and open the archive. It has no folder of a removed feed, for example `Hookah` or `pixelpalace` (closed task 329).
    - Open a feed page with a long status text. **Versions** and **Review** stay at the right edge (closed task 330).
17. Closed task 327: add a file host of the type "Upload it yourself" with the folder `/tmp`. The sheet tells which folders Studio could not read, and the file host shows one time on the page File hosts.
18. Closed task 326: make an artist page with a picture, and write it through Review. The hosted feed has the picture address on the file host, and the picture opens. Do the same on the server.
19. Closed task 354b: in the Files sheet, drag a file to a different folder with a real mouse. The agent walk sent synthetic drag events.
20. Task 356: open the test list of a real file host, and examine each row.
    - Owner: [task 356](../tasks/studio-v1-task-356-the-test-list-of-a-file-host.md), "Status".
21. Closed task 169: Review scrolls slowly on the computer of the operator, and the cause is not known. Make a WebKitGTK profile of the scroll there.
22. Closed task 268: open a release of a person who has a new website. Select **Use All** in the credits. Each changed field has its mark before Review.
23. Task 382, on a real S3, R2 or SFTP file host: open **File hosts**, open the menu of the file host and select "Show All Files…". Open the menu of an audio file that a feed uses, and select "Replace…". Select a different file with the same extension. Select **Replace the File**.
    - The notice names each feed. Select **Open** for each feed, and write it through **Review**.
    - Then open the audio file address in a browser: the new audio plays, and the address did not change. An app or a CDN can give the old audio for some time.
    - Owner: [task 382](../tasks/studio-v1-task-382-replace-a-file-on-a-file-host.md), "Operator Gate".
24. Task 384, on a real file host: open a podcast and select **Add an Episode**. Select an audio file, give a title, then write the podcast. Open the podcast in a podcast app.
    - It proves that an app gets a new episode that Studio made.
    - You must see the new episode at the top of the list, and it must play. The older episodes must stay as they were.
    - Owner: [task 384](../tasks/studio-v1-task-384-add-and-remove-an-episode.md), "Operator Gate".
25. Task 385, on a real file host: in Overview, open **+ Add** and select "Podcast". Give a name and an author, then select **Make the Podcast**. Add artwork, a description and a category. Add one episode, then write the podcast. Give the feed address to the validator of a podcast directory.
    - It proves that a directory accepts a podcast that Studio made.
    - The validator must show no error. A warning about an email address or the artwork size is a result to record.
    - Owner: [task 385](../tasks/studio-v1-task-385-make-a-new-podcast.md), "Operator Gate".

## Server

1. rc.34 step 3: open one release. When the notice of a changed feed shows, it has the line "Written by Music Index Studio …".
   - Owner: [the checks of rc.34](../reviews/2026-11-28-rc34-checks.md).
2. rc.33 step 5: open the server on a computer and on the iPhone. Overview and the Catalog tree show. **Review** of one release shows no Stop.
   - Owner: [the checks of rc.33](../reviews/2026-11-26-rc33-checks.md).
3. rc.32 step 5: **Review** of one release shows no GUID panel.
   - Owner: [the checks of rc.32](../reviews/2026-11-22-rc32-checks.md).
4. rc.30 steps 9 and 10: **Follow the Move**, then **Use This File Host**. Examine the feed address and **Media files**. Then **Move It Back…** between two real file hosts. Look at the waiting move again on the next day (closed task 096).
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md).
5. [ADR 0370](../adr/0370-changes-from-outside-and-merges.md) (task 295): change a release outside Studio, with no edit in Studio. Then open Studio. Overview shows no notice and no mark for that release, and the tile shows the new title.
   - Owner: [ADR 0370](../adr/0370-changes-from-outside-and-merges.md), "Open Points".
6. Task 298 (after the deploy): on the iPhone, open a release and a part of it. Back shows at the top left, then the mark, then the title. Touch the mark: the root page "Studio" shows in one action. Open a part again and touch Back: the release shows.
   - Owner: musicindex ADR 0080 R-SHELL-2 item 6, and [task 298](../tasks/studio-v1-task-298-back-before-the-mark.md).
7. [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) items 33, 37 and 54 (task 297, after the deploy): on the iPhone, open a release that has no notice of a change from outside. **Versions** is a round icon, **Review** has its text, and the page head has no **Read Again**. Open **⋯** at the end of the name (task 368): it stays inside the screen and has the item "Refresh".
   - Owner: [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) items 33, 37 and 54.
8. [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) items 44, 50, 54 and 135 to 137 (task 299, after the deploy): on the iPhone, open a release. The page head has **⋯** at the end of the name (task 368). Touch **⋯**, then "Tracks and Sections": the outline page shows. After a write that Music Index has not read, the notice shows **Dismiss** and **⋯**. Touch **⋯**: **Check Again** and **Send the Podping Again** show.
   - Owner: [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) and [task 299](../tasks/studio-v1-task-299-podping-menu-and-the-narrow-tab-row.md).
9. [ADR 0375](../adr/0375-undo-and-changed-fields.md) (task 300, after the deploy): on the iPhone, discard a release that was never written. The list page shows **Undo** in the top row of the bar, and the line "{title} is removed from your collection." is the first line of the page.
   - Open a different page and go back: only **Undo** shows. Touch **Undo**: the release comes back, and **Redo** shows adjacent to **Undo**.
   - Owner: [ADR 0375](../adr/0375-undo-and-changed-fields.md), and [task 300](../tasks/studio-v1-task-300-the-undo-of-a-delete-in-the-top-row.md).

10. Task 313: pair HitIt with Studio on the server, and allow HitIt on a feed. Lock the user vault. HitIt makes a show, starts it, ends it and deletes it.
    - Owner: [task 313](../tasks/studio-v1-task-313-a-feed-grant-for-the-live-items-of-a-feed.md), "Acceptance Criteria".
11. Finding 157 (after the deploy of `11d1f36` or later): on the iPhone, open "HeyCitizen's Test Album" and its tab **Live Shows**. The page does not move to the side, and the bar title ends with "…".
    - Owner: finding 157 of [the UI findings](../reviews/2026-11-23-ui-findings.md).
12. Task 318: open the sign-in page, select the QR code, and wait. The code stays open for the scan.
    - Owner: [task 318](../tasks/studio-v1-task-318-a-relay-that-does-not-answer-does-not-hold-a-nip46-wait.md), "Acceptance Criteria".
13. [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) (task 323): sign up as a new user, and select "I run a label". Connect a file host, and give an artist name in step 3. Then write the two pages through Review.
    - Owner: [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) and [task 323](../tasks/studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md).
14. rc.41 step 2: sign in with an incorrect passphrase one time. The server log has one line that starts with `studio-server: sign-in failed:`, and the line has no email address.
    - Owner: [the checks of rc.41](../reviews/2026-12-15-rc41-checks.md).
15. rc.41 step 4 (task 343): sign in to account 10 with the signer extension. The vault opens with the sign-in, and no second unlock step shows.
    - Owner: [the checks of rc.41](../reviews/2026-12-15-rc41-checks.md).
16. rc.41 step 5 (task 344 part b): change the public address of a file host that has a written feed. Upload the pointer file to the earlier address. Then select **Check the Addresses**. The row shows "✓ Points to the new address".
    - Owner: [the checks of rc.41](../reviews/2026-12-15-rc41-checks.md).
17. rc.43 step 1: sign in to the server and open Overview. The collection opens with no error, and each release is there.
    - Owner: [the checks of rc.43](../reviews/2026-12-19-rc43-checks.md).
18. [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) (tasks 363 and 364, after the deploy): on the server, give the temporary area the final public address of a folder of your site. Write a release with one audio file. In the sheet "Upload it yourself", select **Download as .zip**, unzip the file and upload the folder to the site. Then select **Check**. Each row shows "✓ Uploaded", and a podcast app plays the feed at its address.
    - Owner: [task 364](../tasks/studio-v1-task-364-review-the-upload-sheet-and-the-card-of-a-temporary-area.md).
19. [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 66 to 68 (task 365, after item 18): select **Keep This File Host** in the menu **⋯** of the card of the area and give a name. The card shows "Upload it yourself" with no text about 7 days. Change the title of the release and write it. The sheet "Upload it yourself" gives the changed feed file, and **Check** passes after the upload.
    - Owner: [task 365](../tasks/studio-v1-task-365-keep-this-file-host.md).
20. [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 74 and 75 (task 366, after the deploy): sign in to an account that has releases below one folder of a site and no file host for them. Open File hosts and select **Add a File Host**, then "Upload it yourself" with "Yes, my site keeps them". The field "Public address of the folder (recommended)" holds the folder of the releases, with the line "Studio found this address from your releases." Add the file host. The page shows the notice "Studio can now write N releases through “{name}”." No agent walk opened this form of the server.
    - Owner: [task 366](../tasks/studio-v1-task-366-studio-links-the-feeds-below-a-public-address.md).
21. Task 368 (after the deploy): on the iPhone, open an artist page and a release page.
    - Move the row of tabs sideways with a finger. Each tab shows, and a touch selects it.
    - On a release that Music Index holds, open **⋯** at the end of the name and select "Open on musicindex.org". The page opens in a new tab.
    - Select "Copy the Feed Address" in the same menu, and paste the address in a different app.
    - In the desktop app with a narrow window, select "Open on musicindex.org". The page opens in the browser of the computer.
    - Owner: [task 368](../tasks/studio-v1-task-368-the-page-head-at-phone-width.md), "Acceptance Criteria".
22. Finding 204 (after the deploy of `551e877` or later): on the iPhone, open the sheet "Add from Music Index".
    - Touch the search field. The keyboard opens, and no list shows.
    - Type "art". One row "artist:" shows, and it does not cover the title of the sheet.
    - Owner: finding 204 in the [UI findings](../reviews/2026-11-23-ui-findings.md).
23. Findings 224 and 226 (after the deploy of their commits): on the computer, in the dark theme and in the light theme, look at tinted buttons and tags.
    - On a release, open "Add a recipient". Move the pointer across a row with a tag. The row gets its fill, and the tag stays easy to read.
    - Select "Choose…" for the artwork, then "This Computer". Drag a picture file above the drop area. **Select a File** stays easy to read. The button has the same color as the drop area, so only its text shows. Decide if that is good.
    - In "Add a Recipient", type an LNURL address that the release already has and that is in a list below the form. Its row gets the selected color. The tag "Already in this list" stays easy to read, and it has the color of its row.
    - On the page of a person with no website, add a website and do not save. Move the pointer away from the row. The row has a teal tint. **Remove**, **Edit** and the tag "Default" have no teal, and they are easy to read. Then select **Discard**.
    - At rest, no button and no tag shows a box of a different color around it.
    - Owner: visual check 4 of musicindex ADR 0131, and findings 224 and 226 in the [UI findings](../reviews/2026-11-23-ui-findings.md).
24. On the iPhone, checks of closed tasks:
    - Lock the vault, then add an MP3 file in "Add tracks". Studio asks for the unlock, and then the row shows the facts of the file (closed task 163).
    - Open a sheet with a search field and touch the field. The sheet stays still while the keyboard is open (closed task 103).
    - Open a credit page of a real feed. The bar at the top is not cut off (closed task 106).
    - Open and close the folds of a page (closed task 107).
    - Sign out. The sign-in page shows the email form, "or", and then one row for each other method (closed task 332).
25. The trial of the quieter editor bar, for one week of real releases (after the deploy of its commit). Do these steps on the computer and on the iPhone, because each device keeps its own setting.
    - Select **Settings**, then "Quieter editor bar", then **Save**. Open a release with no change. The bar shows no **Undo**, no **Redo**, no draft status and no **Versions**.
    - Change a field. **Undo**, **Redo** and the draft status show. Open **⋯** and select **Versions**. The sheet "Earlier versions" opens.
    - After the week, decide if this bar stays for all users or if the trial goes.
    - Owner: [ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) item 37.
26. rc.46 step 1 (after the deploy): sign in to the server and open Overview. The collection opens with no error, and each release is there.
    - Owner: [the checks of rc.46](../reviews/2026-12-26-rc46-checks.md).
27. rc.46 step 2 (task 319, after the deploy): make a person feed on a real file host, and examine it on Music Index.
    - Owner: [the checks of rc.46](../reviews/2026-12-26-rc46-checks.md) and [task 319](../tasks/studio-v1-task-319-a-person-feed-from-the-page-of-a-person.md).
28. rc.46 step 3 (task 369, after the deploy): add a release of a different owner to an artist page, and examine the link in the Inbox.
    - Owner: [the checks of rc.46](../reviews/2026-12-26-rc46-checks.md) and [task 369](../tasks/studio-v1-task-369-a-one-way-link-to-a-release-on-music-index.md).
29. rc.47 step 1 (after the deploy): sign in to the server and open Overview. The collection opens with no error, and each release is there.
    - Owner: [the checks of rc.47](../reviews/2026-12-29-rc47-checks.md).
30. rc.47 step 3 (finding 264, after the deploy): on a site for which you use "Upload it yourself", upload a changed feed file with a new name. Select **Use the New Address**, and then select "Refresh" on the release. The release keeps the new address and your change.
    - Owner: [the checks of rc.47](../reviews/2026-12-29-rc47-checks.md).

## Outside Services

1. Check E items 1 and 3: a new picture on a Music Index page with a read-only link shows with **Add**. The sandbox of the agents cannot load pictures from outside hosts.
   - Owner: [the walk of 2026-11-14](../reviews/2026-11-14-human-check-walk.md) and [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md), step 11.
2. The README, checks of closed task 124. The [checks of rc.30](../reviews/2026-11-21-rc30-checks.md) keep them open.
   - A new artist reads the README, and can tell in less than one minute what Studio does.
   - The screenshot is easy to read on a phone.
   - The quick start works on a clean computer.

## Older Checks

These checks come from [the walk of the older human tests](../reviews/2026-11-14-open-older-human-tests.md) of Phase 12 and of tasks 049 to 093. That record gives the owner of each step. The step number is in parentheses. The text below has the current control names, so use it and not the text of that record.

On the server, with a computer:

1. Sign up with the NIP-07 extension. Sign out and sign in again. (A1)
2. On the Welcome page, select **I make music** and give a name. Keep "Try it here (temporary)". Make the artist page. Then connect a file host and move the page to it. The hosted feed has a real GUID. (A2)
3. Add a release from the page of the artist, and write it. Review writes the release and its artist page, and the release has the link to the page. (A3)
4. On a test release, set "OP3 statistics" to on in the tab **Settings**. Set the role of one credit to "Vocalist". Change a title that has an apostrophe. Write the feed. Review marks only the changed words. A track plays in an app, and the OP3 link opens the OP3 page. (B1)
5. In People, examine a Fountain address, an Alby address and a Strike address. Use **Use the LNURL Address** to write one feed. The hosted feed has `type="lnaddress"` and `method="lnaddress"`. (B3)
6. In a credit, find a Nostr key by name. On the artist page, find a key by NIP-05 address. Write the feed. On a track, change "Use the release credits" to "Credits for this track". Each credit of the track keeps its key. (B4)
7. Select **Export Account**. Import the file in Studio on the desktop, open a draft and write it. (B11)

On the iPhone:

1. Use "Add to Home Screen". Studio opens with no browser bar. (C1)
2. Add a track with **The Audio Is Already Online**. Add a second track from a file, write the draft, and select **Download to This Device**. The file comes to the phone. (C2)
3. Upload a WAV file of more than 200 MiB on a mobile network, with one change of the network. The upload completes. (C3)
4. Do not use the phone for the lock time of Settings. The vault locks, the session stays, and the next write asks for an unlock. (C4)
5. On the tab **Profile** of a person, select **Add a Nostr Key**. Find the key by name and add it. (C5)
6. Optional: sign in with a NIP-46 signer, if one works on the iPhone. Record the signer and the result. (C6)

In other places:

1. After a move of a feed, read the new address with a podcast app. The app plays the feed. Do this with Server item 4. (D4)
2. In the container of the server, run `stat -c %a /data /data/users /data/users/*/vault.json` and `grep core /proc/1/limits`. The modes are `700`, `700` and `600`, and the core limit is `0`. (E1)
3. After iPhone step 2, look for an audio copy in the data folder of the user on the server. The folder has no copy. (E3)
4. Write a release to a real web host with SFTP, one time with a password and one time with ssh-agent. A podcast app plays a track (closed task 029).
5. Write a release to an nsite site with "My signer" in a browser extension. A podcast app plays a track from the gateway address (closed task 030).
6. On an R2 bucket, play a track of a new release from its public address (closed task 028).
7. Drop a file on each target in Firefox and in Safari on a computer (closed task 089).

## Older Steps That Are Closed

- B2, B5 to B10 and the two other drop targets of D2 passed in [the agent checks of 2026-12-11](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- D1 passed in [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), and D2 passed there on **Add tracks**.
- D3 used the "Start from" flow, which is removed ([ADR 0381](../adr/0381-the-start-and-the-add-pages.md)).
- E2 needs no person. `tools/deploy-server.sh` writes the digest into `.env`, and it compares the digest of the container at each deploy.

## Blocked Checks

These checks need a device that the operator does not have:

- Android.
- A second Apple device.
- macOS and Windows installers.
- Finding 240 on macOS and Windows: press Escape at the question "Keep Studio running in the tray?". Studio must stay open. Owner: [the UI findings](../reviews/2026-11-23-ui-findings.md).

This check needs an account that the operator does not have:

- Task 278: a Bandzoogle account. Upload one file, copy its address, and replace the file. Record if the address stays the same. Owner: [task 278](../tasks/studio-v1-task-278-a-file-host-for-an-upload-by-hand.md), "Status".

This check needs a write path that the owners of two feeds must give:

- [ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md), phase 1: change a live show of Homegrown Hits and of Mutton, Mead & Music through Studio. The two Apache servers need a connector, for example SFTP. Owner: [ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md), "Open Points".

## What Only The Operator Can Supply

| Necessary item | Why | Supply |
| --- | --- | --- |
| A GitHub login, or the operator, for each push and release | The agent environment has no GitHub login and no SSH access. | Each release candidate |
| The network to outside picture hosts and relays | The sandbox of the agents stops these requests. It can reach the public Music Index. | Check E, and the older check B4 |
| A sign-in on the server | `GET /api/status` needs a session and its CSRF header, so the agent cannot read the version of the server. | Each check on the server |
| A real file host and a real podping | The test servers of the agents are local. | Tasks 284, 287, 324, 325, 348, 382 and 384, rc.30 steps 9 and 10, rc.43 steps 2 to 4 |
| The four apps of the research note on a device | The agents have no device with these apps. | Task 285 |
| A macOS or Windows computer | Only a tester with those systems can examine their installers. | None. These tests are blocked. |
