# Operator Human Checks

This runbook is the one list of the open human checks of Studio. Only the operator can do a human check. It uses the operator's data, a file host, the server or a device. The main session does each agent check before it adds a check here.

This runbook makes no rule. Each check names its owner: a task file, a review file or the checks file of a candidate.

When a check passes, record the result in its owner and remove the item here in the same change. When a task adds a human check, add the item here in the same change.

## State On 2026-12-05

- The tag `v0.1.0-rc.36` is on `e424a45`, and `origin/main` has it. The operator deployed rc.36 on 2026-12-05. The [checks of rc.36](../reviews/2026-12-05-rc36-checks.md) give the steps after its deploy.
- Local `main` has commits after the tag. These commits are not pushed.
- On 2026-12-05, the operator asked the agent to do the desktop checks of tasks 252, 253, 254, 256, 258, 261 and 289. The agent used the release binary of `91a687f` on Xvfb. Each owner has the result. The checks found findings 104 to 110 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The agent corrected findings 104 to 110 on 2026-12-05, and the second **Undo** of task 252 then passed in the agent check.
- The agent environment has no GitHub login and no SSH access to GitHub. The operator does each push, each release and each deploy.

## Desktop App, Release Binary Of `91a687f` Or Later

1. rc.30 step 8: in the installed app, KeePassXC shows the program path.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md) and [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), row 14.
2. Task 284: retire a release on a real file host. The Retire block shows its steps before the write, within the 10 minutes and after them.
   - Owner: [task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md), "Visual Acceptance Criteria".
3. Task 285: open the test release again in the four apps of the research note.
   - Owner: [task 285](../tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md), "Visual Acceptance Criteria", and open point 1 of ADR 0304.
4. Finding 105: on the tab **Credits** of a track, set **Support links** to "Support links of this track", then select **Add a support link**. The field **Address** has the required mark, as the field **Text** has. Then remove the address of a support link and select **Review**. Studio does not write the feed, and the sheet "Feed Check" says "Stops the write" for that support link.
   - Owner: [ADR 0309](../adr/0309-a-support-link-needs-an-address.md) item 4 and [finding 105](../reviews/2026-11-23-ui-findings.md).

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
7. ADR 0317 (task 297, after the deploy): on the iPhone, open an artist page. **Versions** is a round icon, **Review** has its text, and the page head has no **Read Again**. Open **⋯**: it stays inside the screen and ends with "Refresh".
   - Owner: [ADR 0317](../adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md), "Visual Checks".

8. ADR 0319 (task 299, after the deploy): on the iPhone, open a release. One row shows the tab menu and **⋯**, and the page head has no **⋯**. Touch **⋯**, then "Tracks and Sections": the outline page shows. After a write that Music Index has not read, the notice shows **Dismiss** and **⋯**. Touch **⋯**: **Check Again** and **Send the Podping Again** show.
   - Owner: [ADR 0319](../adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md), and [task 299](../tasks/studio-v1-task-299-podping-menu-and-the-narrow-tab-row.md).
9. ADR 0320 (task 300, after the deploy): on the iPhone, discard a release that was never written. The list page shows **Undo** in the top row of the bar, and the line "{title} is removed from your collection." is the first line of the page.
   - Open a different page and go back: only **Undo** shows. Touch **Undo**: the release comes back, and **Redo** shows adjacent to **Undo**.
   - Owner: [ADR 0320](../adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md), and [task 300](../tasks/studio-v1-task-300-the-undo-of-a-delete-in-the-top-row.md).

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
| The network to outside picture hosts and relays | The sandbox of the agents stops these requests. It can reach the public Music Index. | Check E |
| A sign-in on the server | `GET /api/status` needs a session and its CSRF header, so the agent cannot read the version of the server. | Each check on the server |
| A real file host and a real podping | The test servers of the agents are local. | Tasks 284 and 287, rc.30 steps 9 and 10 |
| The four apps of the research note on a device | The agents have no device with these apps. | Task 285 |
| A macOS or Windows computer | Only a tester with those systems can examine their installers. | None. These tests are blocked. |
