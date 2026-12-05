# Operator Human Checks

This runbook is the one list of the open human checks of Studio. Only the operator can do a human check. It uses the operator's data, a file host, the server or a device. The main session does each agent check before it adds a check here.

This runbook makes no rule. Each check names its owner: a task file, a review file or the checks file of a candidate.

When a check passes, record the result in its owner and remove the item here in the same change. When a task adds a human check, add the item here in the same change.

## State On 2026-12-05

- The tag `v0.1.0-rc.35` is on `2293211`, and `origin/main` has it. A release that the operator wrote with the server on 2026-12-04 has the writer line "Music Index Studio 0.1.0-rc.35" ([finding 104](../reviews/2026-11-23-ui-findings.md)). Thus the server possibly runs rc.35.
- Local `main` has the commits of the next candidate `0.1.0-rc.36` after the tag. These commits are not pushed. The [checks of rc.36](../reviews/2026-12-05-rc36-checks.md) give the steps after its deploy.
- On 2026-12-05, the operator asked the agent to do the desktop checks of tasks 252, 253, 254, 256, 258, 261 and 289. The agent used the release binary of `91a687f` on Xvfb. Each owner has the result. The checks found findings 104 to 110 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The agent corrected findings 104 to 110 on 2026-12-05, and the second **Undo** of task 252 then passed in the agent check.
- The agent environment has no GitHub login and no SSH access to GitHub. The operator does each push, each release and each deploy.

## Desktop App, Release Binary Of `91a687f` Or Later

1. rc.30 step 8: in the installed app, KeePassXC shows the program path.
   - Owner: [the checks of rc.30](../reviews/2026-11-21-rc30-checks.md) and [the desktop walk of 2026-11-23](../reviews/2026-11-23-desktop-check-walk.md), row 14.
2. Task 284: retire a release on a real file host. The Retire block shows its steps before the write, within the 10 minutes and after them.
   - Owner: [task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md), "Visual Acceptance Criteria".
3. Task 285: open the test release again in the four apps of the research note.
   - Owner: [task 285](../tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md), "Visual Acceptance Criteria", and open point 1 of ADR 0304.
4. Task 287: change a release outside Studio after Studio has an earlier copy of it. Then start Studio. The notice and the sheet "What changed outside Studio" give the count and the lines of the change. On 2026-12-05 the first start after the migration showed the notice with no earlier copy ([finding 104](../reviews/2026-11-23-ui-findings.md)), so this part stays open.
   - Owner: [task 287](../tasks/studio-v1-task-287-the-start-notice-and-what-changed-outside-studio.md), "Status".
5. Finding 105: on the tab **Credits** of a track, set **Support links** to "Support links of this track", then select **Add a support link**. The field **Address** has the required mark, as the field **Text** has. Then remove the address of a support link and select **Review**. Studio does not write the feed, and the sheet "Feed Check" says "Stops the write" for that support link.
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
