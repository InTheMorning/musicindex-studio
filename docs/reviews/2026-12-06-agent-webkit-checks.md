# Agent Checks In WebKitGTK On 2026-12-06

This review records the agent checks of the open items of the [runbook](../runbooks/operator-human-checks.md). It makes no rule.

## Method

- Code: `HEAD` `4774fbc`, release build of `studio-desktop`.
- Engine: WebKitGTK 4.1 on a private Xvfb display. Safari on the iPhone uses WebKit, but WebKitGTK is not Safari.
- Data: a copy of the collection `heycitizen` from `.studio-dev/real-copy`. The harness removes `vault.json`, so the vault is locked.
- Touch: the driver `.studio-dev/hc-1206/wk-steps.py` with `COARSE=1` makes `(pointer: coarse)` true before the page loads. The bar then shows only **Back**, as on a phone.
- Size: 390 × 844 for the narrow checks, and 1280 × 860 for the desktop check.
- Steps and shots: `.studio-dev/hc-1206/*.json` and `.studio-dev/hc-1206/runs/*/shots`.
- Fit check: for each step, the scroll width of the page is 390 px, and the script lists each element outside the window.

## Results

| Runbook item | Result in WebKitGTK | What stays for the operator |
| --- | --- | --- |
| Desktop 4, finding 105 | Passed. The sheet "Add a Support Link" shows **Text \*** and **Address \***, and both fields are `required`. The sheet "Feed Check" of the release says "Stops the write" for "Track 2 · dancin-in-the-moonlight · Support link has no address". **Review** needs the vault, so the agent cannot start a write. The API test at `crates/api/src/tests.rs:4347` proves that the write refuses the link. | Nothing. The item is closed. |
| Server 6, task 298 | Passed. With touch, the top row has **Back** (16 to 44 px), the mark (56 to 84 px) and the title. **Back** from a track goes to the release. The mark opens the root page "Studio". | The iPhone check after the deploy. |
| Server 7, ADR 0317 | Passed. The release and the artist page have no **Read Again**. **Versions** is a round icon of 28 px, and **Review** has its text. On the release "Lo-Fi", **⋯** of the tab row opens inside the window with "Tracks and Sections" and then "Refresh". On the Test Album and the artist page, the menu has no "Refresh", because a change from outside waits for a choice (ADR 0317 item 3). | The iPhone check after the deploy. Open a release that has no notice of a change from outside. |
| Server 8, ADR 0319 | Passed. The tab select and **⋯** are in one row (407 to 435 px), and the page head has no **⋯**. "Tracks and Sections" opens the outline page. The podping notice has **Dismiss** and **⋯**, and **⋯** opens "Check Again" and "Send the Podping Again" inside the window. | The iPhone check after the deploy. |
| Server 9, ADR 0320 | Passed. After Remove from Collection, **Undo** is in the top row (346 to 374 px), with no **Redo**. The first line of the content is "HeyCitizen's Lo-Fi Hip-Hop Beats to Study and Relax to is removed from your collection." After the walk opened a release and went back, the line was absent and **Undo** stayed. After **Undo**, **Redo** shows in the top row. | The iPhone check after the deploy. |

No step found an element outside the window, except one text box. On a track page, the title text box ends at 407 px, but the title button clips it and shows "…". The page does not scroll to the side.

## Observations

1. Finding 127 of the [UI findings](2026-11-23-ui-findings.md): on the artist page at 390 px, **Versions** and **Review** are at the left of the second bar row. On a release page they are at the right.
2. After a scroll, the page head shows through the bar. The bar uses a blur (`backdrop-filter`) on a background of 62 % opacity. The harness turns off WebKit compositing, so WebKitGTK draws no blur. Safari draws the blur, so this is not a finding. If the desktop app on Linux shows the same, it is a new finding.
3. The sheet "Unlock Studio" shows after some steps, because the harness removes the vault. It is not a finding.

## Limits

- WebKitGTK is not Safari on iOS. The safe areas, the scroll of iOS, the size of the text and a real touch are not in this check.
- The agent cannot unlock the vault, so no step wrote a feed.
- The data copy is from 2026-11-26. The server data can be different.
