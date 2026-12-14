# Desktop Check Walk Of 2026-12-14

The operator walks the open desktop checks of the [operator human checks](../runbooks/operator-human-checks.md) and of tasks 324 and 325. The agent gives the steps and records the results. A defect gets a number in the [UI findings](2026-11-23-ui-findings.md), from 186.

Build: the release build of `studio-desktop-app` from local `main` (the agent read `8323f99` as the head commit). The operator confirms the commit at the first check.

Before a check that writes to a real file host, use a test release. A copy of a collection writes to the same real feeds.

| # | Check | Owner | Result |
| --- | --- | --- | --- |
| 1 | After a download in the app, the notice shows in the window with **Show in Folder**, and no message box shows. **Show in Folder** opens the file manager at the file. | [Task 324](../tasks/studio-v1-task-324-one-upload-sheet-and-show-in-folder.md), [task 325](../tasks/studio-v1-task-325-the-file-hosts-page-and-the-folder-layout.md) | Pass. In the collection "clean", which has no vault, the export could not start (finding 186). In HeyCitizen, the export showed the notice with **Show in Folder** and no message box, and **Show in Folder** opened the file manager at the file. The export asked for the passphrase (finding 187). |
| 2 | Make an artist page from a group of "No artist yet". Examine Review before **Write**. | [Task 306](../tasks/studio-v1-task-306-one-artist-for-many-releases-ui.md) | Fail in tj (findings 189 and 190). HeyCitizen has no release with no artist. |
| 3 | Connect no signer. Open the Review of a change set with a feed on a relay host. **Connect a Signer** connects, and **Write** writes each feed. | [Task 310](../tasks/studio-v1-task-310-a-signer-control-on-the-change-set-review.md) | Blocked. The operator has no relay (nsite) file host. |
| 4 | With KeePassXC open, start the installed app. The access request shows the program path with no warning. | [rc.30 checks](2026-11-21-rc30-checks.md) step 8 | Deferred. The installed package is `musicindex-studio-git 0.1.0rc.29.r1028.g2d4fb25`, older than rc.30. The operator reports that KeePassXC gives the session but the vault does not open (finding 191). |
| 5 | Upload to a real host through the sheet "Upload it yourself", then **Check**. | Task 324 | Blocked. The operator has no site for an upload by hand. |
| 6 | Change the folder layout of a real host that has no public file. The files move through Review. | Task 325 | Open. The operator stopped the walk here on 2026-12-14. Next: add a test host with no public address, put the Test Album on it, and change its layout. |
| 7 | Retire a test release on a real host. The Retire block shows its steps before the write, within the 10 minutes and after them. | [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) | Open |
| 8 | Open the test release again in the four iPhone apps of 2026-12-04. | [Task 285](../tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md) | Open |

## Findings

- 186: the export of a collection with no vault shows the passkey warning, and **Make a Recovery Key** fails with "make the vault first". The open collection was "clean".
- 187: the password manager does not stop the passphrase requests. This follows ADR 0235 items 11 and 13, so a change needs a decision.
- 188: the library keeps the folders of feeds removed long ago (9 folders in HeyCitizen), and the collection export takes their XML files.
- 166, seen again: in the collection tj, the add of the file host "test306" of the type "Upload it yourself" with the folder `/tmp` stopped at a system subfolder that Studio cannot read.
- 189: in tj, **Make an Artist Page**, then the Music Index publisher feed Elijah Lied, gives "names no publisher feed and no artist" and only **Type the Name**. The sheet also does not tell that the collection has Elijah Lied.
- 190: in tj, the menu "Use an artist page" is empty and does not tell why. The three publisher feeds of tj have no role and no file host.
- 191: KeePassXC gives the session, but the vault does not open from the keyring. Build and notice not known yet.
- 192: "HeyCitizen's Test Album" has `podcast:block` yes, and it keeps the notice "Music Index has not read your write of 12/5/2026" 9 days later.
- 193: operator choice, remove the folder layout "Label, artist and release folders". A label can change, and its folder is at the root. Needs a decision record that changes ADR 0339 items 22 and 25.
