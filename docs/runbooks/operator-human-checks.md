# Operator Human Checks

This runbook is the one list of the open human checks of Studio. Only the operator can do a human check. It uses the operator's data, a file host, the server or a device. The main session does each agent check before it adds a check here.

This runbook makes no rule. Each check names its owner: a task file, a review file or the checks file of a candidate.

When a check passes, record the result in its owner and remove the item here in the same change. When a task adds a human check, add the item here in the same change.

## State On 2026-12-03

- The tag `v0.1.0-rc.34` is on `7f3811e`. The server runs `0.1.0-rc.34`.
- Local `main` has tasks 263 to 278 after the tag. These commits are not pushed. For the checks of those tasks, the main session builds a release binary of local `main`.
- The agent environment has no GitHub login and no SSH access to GitHub. The operator does each push, each release and each deploy.

## Desktop App, Release Binary Of Local Main

These checks are for the tasks after the tag `v0.1.0-rc.34`.

1. Task 263: open the page of a person with a key. Select **Write the Key in N Credits…**. The sheet opens with only "Nostr key" selected, and Review writes the key.
   - Owner: [task 263](../tasks/studio-v1-task-263-add-to-a-person-write-the-key-and-start-with-what-studio-found.md), "Human".
2. Task 268: add a website to a person, and open a release of that person. The credits show the proposal. Select **Use All**. The changed fields show the mark of a change before Review.
   - Owner: [task 268](../tasks/studio-v1-task-268-people-proposals-and-the-changed-field-mark.md), "Human Acceptance Criteria".
3. Task 269: do a real write with a podping. Then open the page of the feed again. The space shows, then the notice takes its place, and the content below does not move.
   - Owner: [task 269](../tasks/studio-v1-task-269-the-write-notice-keeps-its-space.md), "Human acceptance criteria".
4. Task 270: make a person from a suggestion that has a website in its credits. The website shows in the tab **Profile** of the person.
   - Owner: [task 270](../tasks/studio-v1-task-270-track-tabs-suggestion-websites-and-the-person-profile.md), "Human Acceptance Criteria".
5. Task 271: retire a test feed on a real file host. At each step, the head line gives the state, and each button is on the row of its step. During the retire, **Delete from File Host…** does not show. After the delete, only the notice below the page head shows, with **Put the File Back**.
   - Owner: [task 271](../tasks/studio-v1-task-271-the-buttons-of-the-retire-block-are-on-their-steps.md), "Human acceptance criteria".
6. Task 274: write a publisher feed from the hosted Studio. Then start the desktop Studio and add a playlist below that publisher. Overview says "Studio took 1 newer file from outside Studio." Review writes the playlist and the publisher feed with no refusal.
   - Owner: [task 274](../tasks/studio-v1-task-274-take-each-change-from-outside-at-the-start.md), "Human acceptance criteria".

## Desktop App, Release Binary Of rc.34 Or Later

1. rc.34 steps 4 and 5: Studio opens on Overview with no error. A release shows "Recommended music", and the track Credits section has the support links.
   - Owner: [the checks of rc.34](../reviews/2026-11-28-rc34-checks.md).
2. Task 261: the track Credits section and "Recommended music" in Light and in Dark, at 1280 px and at 390 px. **Find the GUID** with the public Music Index. Task 264 removed the tab **Issues**, so open the row "Feed check" and its sheet for the Warning.
   - Owner: [task 261](../tasks/studio-v1-task-261-track-support-links-and-recommended-music.md), "Visual checks".
3. rc.33 steps 1 to 4: Studio opens on Overview. Overview shows each release one time, below the correct headings. Five releases show the correct Artist, Label and Publisher. A change of label shows the count and **Review**, and **Undo** removes the count.
   - Owner: [the checks of rc.33](../reviews/2026-11-26-rc33-checks.md).
4. Task 252: the first tab of a release with the alias open, in Light and in Dark, at 1280 px and at 390 px. A change of **Label**, then of **Publisher**, the notice, then **Undo**.
   - Owner: [task 252](../tasks/studio-v1-task-252-the-artist-label-and-publisher-fields-of-a-release.md), "Visual".
5. Task 253: the Catalog tree in Light and in Dark, at 1280 px and at 390 px. It shows an open publisher, a label and an artist below two labels. The page of a label with its path, its head and its groups.
   - Owner: [task 253](../tasks/studio-v1-task-253-the-catalog-tree-and-the-word-publisher.md), "Visual".
6. Task 254: step 4 items 2 to 5 of [the walk of 2026-11-26](../reviews/2026-11-26-human-check-walk.md). The sheet "Change label…" in Light and in Dark, at 1280 px and at 390 px. The Add sheet with three groups.
   - Owner: [task 254](../tasks/studio-v1-task-254-the-sheets-of-a-catalog-change-review-and-drag-and-drop.md) and [the check of task 254](../reviews/2026-11-25-task-254-check.md), "State Of The Check".
7. Tasks 256 and 258: Overview with label, artist and curator headings, in Light and in Dark, at 1280 px and at 390 px. A drag of a release row with the insertion line. A curator row with its playlists, and "No curator yet". The menu **⋯** of a release row at 390 px.
   - Owner: [task 256](../tasks/studio-v1-task-256-overview-and-the-sequence-of-a-page.md), "Visual", and [task 258](../tasks/studio-v1-task-258-a-curator-link-holds-a-playlist.md).
8. rc.30 step 8: in the installed app, KeePassXC shows the program path.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md) and [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), row 14.

## Server

1. rc.34 step 3: open one release. When the notice of a changed feed shows, it has the line "Written by Music Index Studio …".
   - Owner: [the checks of rc.34](../reviews/2026-11-28-rc34-checks.md).
2. rc.33 step 5: open the server on a computer and on the iPhone. Overview and the Catalog tree show. **Review** of one release shows no Stop.
   - Owner: [the checks of rc.33](../reviews/2026-11-26-rc33-checks.md).
3. rc.32 step 5: **Review** of one release shows no GUID panel.
   - Owner: [the checks of rc.32](../reviews/2026-11-22-rc32-checks.md).
4. rc.30 steps 9 and 10: **Follow the Move**, then **Use This File Host**. Examine the feed address and **Media files**. Then **Move It Back…** between two real file hosts.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md).

## Outside Services

1. Check E items 1 and 3: a new picture on a Music Index page with a read-only link shows with **Add**. The sandbox of the agents cannot load pictures from outside hosts.
   - Owner: [the walk of 2026-11-14](../reviews/2026-11-14-human-check-walk.md) and [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md), step 11.

## Older Open Human Tests

[The walk of the older human tests](../reviews/2026-11-14-open-older-human-tests.md) keeps the other open checks of Phase 12 and of tasks 049 to 093. [The desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md) changes that list:

- Step D1 passed.
- Step D2 passed only on **Add tracks**.
- Step D3 used the removed "Start from" flow. It is not a check now.
- Step D4 needs a second app, and it stays open.

## Blocked Checks

These checks need a device that the operator does not have:

- Android.
- A second Apple device.
- macOS and Windows installers.

This check needs an account that the operator does not have:

- Task 278: a Bandzoogle account. Upload one file, copy its address, and replace the file. Record if the address stays the same. Owner: [task 278](../tasks/studio-v1-task-278-a-file-host-for-an-upload-by-hand.md), "Status".

## What Only The Operator Can Supply

| Necessary item | Why | Supply |
| --- | --- | --- |
| A GitHub login, or the operator, for each push and release | The agent environment has no GitHub login and no SSH access. | Each release candidate |
| The network to outside picture hosts, relays and the public Music Index | The sandbox of the agents stops these requests. | Check E, task 261 |
| A sign-in on the server | `GET /api/status` needs a session and its CSRF header, so the agent cannot read the version of the server. | Each check on the server |
| A real file host and a real podping | The test servers of the agents are local. | Task 269, rc.30 steps 9 and 10 |
| A macOS or Windows computer | Only a tester with those systems can examine their installers. | None. These tests are blocked. |
