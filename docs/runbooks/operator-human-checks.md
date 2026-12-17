# Operator Human Checks

This runbook is the one list of the open human checks of Studio. A human check uses the operator's data, a real file host, the server or a device. The main session does each agent check before it adds a check here. If the agent can later do a check with test data, the agent does it and records the limits.

This runbook makes no rule. Each check names its owner: a task file, a review file or the checks file of a candidate.

When a check passes, record the result in its owner and remove the item here in the same change. When a task adds a human check, add the item here in the same change.

## State On 2026-12-11

- The tag `v0.1.0-rc.39` is on `f422c44`, and the operator deployed it on the server ([ADR 0329](../adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md), "Context"). Thus each server check below can run now.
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
   - Owner: [task 285](../tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md), "Visual Acceptance Criteria", and open point 1 of ADR 0304.
4. Task 306: with the real collection, make an artist page from a group of "No artist yet". Examine Review before **Write**.
   - Owner: [task 306](../tasks/studio-v1-task-306-one-artist-for-many-releases-ui.md), "Acceptance Criteria".
5. Task 310: connect no signer. Open the Review of a change set that has a feed on a relay host. **Connect a Signer** connects the signer, and **Write** then writes each feed. The same check with a Blossom host passed with a test signer ([agent checks](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)).
   - Owner: [task 310](../tasks/studio-v1-task-310-a-signer-control-on-the-change-set-review.md), "Acceptance Criteria".
6. Task 348: on a release with an S3, R2, SFTP or folder file host, open **More** of one track and select "Replace the Audio File…". Select an MP3 from this computer. Review shows the Warning "Replaces the audio file at the same address". Select **Write**.
   - Then open the audio file address of that track in a browser: the new audio plays, and the address did not change.
   - The agent checks used a local folder host with no write.
   - Owner: [task 348](../tasks/studio-v1-task-348-a-replaced-audio-file-keeps-its-address.md) and [ADR 0351](../adr/0351-a-replaced-audio-file-keeps-its-address-and-the-track-menu-offers-the-replacement.md).

## Server

1. rc.34 step 3: open one release. When the notice of a changed feed shows, it has the line "Written by Music Index Studio …".
   - Owner: [the checks of rc.34](../reviews/2026-11-28-rc34-checks.md).
2. rc.33 step 5: open the server on a computer and on the iPhone. Overview and the Catalog tree show. **Review** of one release shows no Stop.
   - Owner: [the checks of rc.33](../reviews/2026-11-26-rc33-checks.md).
3. rc.32 step 5: **Review** of one release shows no GUID panel.
   - Owner: [the checks of rc.32](../reviews/2026-11-22-rc32-checks.md).
4. rc.30 steps 9 and 10: **Follow the Move**, then **Use This File Host**. Examine the feed address and **Media files**. Then **Move It Back…** between two real file hosts.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md).
5. ADR 0315 (task 295): change a release outside Studio, with no edit in Studio. Then open Studio. Overview shows no notice and no mark for that release, and the tile shows the new title.
   - Owner: [ADR 0315](../adr/0315-only-a-conflict-from-outside-gives-a-notice.md), "Visual Checks".
6. Task 298 (after the deploy): on the iPhone, open a release and a part of it. Back shows at the top left, then the mark, then the title. Touch the mark: the root page "Studio" shows in one action. Open a part again and touch Back: the release shows.
   - Owner: musicindex ADR 0080 R-SHELL-2 item 6, and [task 298](../tasks/studio-v1-task-298-back-before-the-mark.md).
7. ADR 0317 (task 297, after the deploy): on the iPhone, open a release that has no notice of a change from outside. **Versions** is a round icon, **Review** has its text, and the page head has no **Read Again**. Open **⋯** in the tab row: it stays inside the screen and ends with "Refresh".
   - Owner: [ADR 0317](../adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md), "Visual Checks".
8. ADR 0319 (task 299, after the deploy): on the iPhone, open a release. One row shows the tab menu and **⋯**, and the page head has no **⋯**. Touch **⋯**, then "Tracks and Sections": the outline page shows. After a write that Music Index has not read, the notice shows **Dismiss** and **⋯**. Touch **⋯**: **Check Again** and **Send the Podping Again** show.
   - Owner: [ADR 0319](../adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md), and [task 299](../tasks/studio-v1-task-299-podping-menu-and-the-narrow-tab-row.md).
9. ADR 0320 (task 300, after the deploy): on the iPhone, discard a release that was never written. The list page shows **Undo** in the top row of the bar, and the line "{title} is removed from your collection." is the first line of the page.
   - Open a different page and go back: only **Undo** shows. Touch **Undo**: the release comes back, and **Redo** shows adjacent to **Undo**.
   - Owner: [ADR 0320](../adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md), and [task 300](../tasks/studio-v1-task-300-the-undo-of-a-delete-in-the-top-row.md).

10. Task 313: pair HitIt with Studio on the server, and allow HitIt on a feed. Lock the user vault. HitIt makes a show, starts it, ends it and deletes it.
    - Owner: [task 313](../tasks/studio-v1-task-313-a-feed-grant-for-the-live-items-of-a-feed.md), "Acceptance Criteria".
11. Finding 157 (after the deploy of `11d1f36` or later): on the iPhone, open "HeyCitizen's Test Album" and its tab **Live Shows**. The page does not move to the side, and the bar title ends with "…".
    - Owner: finding 157 of [the UI findings](../reviews/2026-11-23-ui-findings.md).

## Outside Services

1. Check E items 1 and 3: a new picture on a Music Index page with a read-only link shows with **Add**. The sandbox of the agents cannot load pictures from outside hosts.
   - Owner: [the walk of 2026-11-14](../reviews/2026-11-14-human-check-walk.md) and [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md), step 11.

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

## Older Steps That Are Closed

- B2, B5 to B10 and the two other drop targets of D2 passed in [the agent checks of 2026-12-11](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- D1 passed in [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), and D2 passed there on **Add tracks**.
- D3 used the "Start from" flow, which is removed ([ADR 0256](../adr/0256-a-release-starts-on-the-page-of-its-artist.md)).
- E2 needs no person. `tools/deploy-server.sh` writes the digest into `.env`, and it compares the digest of the container at each deploy.

## Blocked Checks

These checks need a device that the operator does not have:

- Android.
- A second Apple device.
- macOS and Windows installers.

This check needs an account that the operator does not have:

- Task 278: a Bandzoogle account. Upload one file, copy its address, and replace the file. Record if the address stays the same. Owner: [task 278](../tasks/studio-v1-task-278-a-file-host-for-an-upload-by-hand.md), "Status".

This check needs a write path that the owners of two feeds must give:

- ADR 0324, phase 1: change a live show of Homegrown Hits and of Mutton, Mead & Music through Studio. The two Apache servers need a connector, for example SFTP. Owner: [ADR 0324](../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md), "Open Item Of The Acceptance Check".

## What Only The Operator Can Supply

| Necessary item | Why | Supply |
| --- | --- | --- |
| A GitHub login, or the operator, for each push and release | The agent environment has no GitHub login and no SSH access. | Each release candidate |
| The network to outside picture hosts and relays | The sandbox of the agents stops these requests. It can reach the public Music Index. | Check E, and the older check B4 |
| A sign-in on the server | `GET /api/status` needs a session and its CSRF header, so the agent cannot read the version of the server. | Each check on the server |
| A real file host and a real podping | The test servers of the agents are local. | Tasks 284 and 287, rc.30 steps 9 and 10 |
| The four apps of the research note on a device | The agents have no device with these apps. | Task 285 |
| A macOS or Windows computer | Only a tester with those systems can examine their installers. | None. These tests are blocked. |
