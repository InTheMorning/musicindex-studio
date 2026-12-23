> Archived: superseded by [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) on 2026-12-23. ADR 0382 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0300: The Retire Rows, The Section "Retire And Remove" And The File List Of A Delete

- Status: Superseded by ADR 0382
- Date: 2026-12-03
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-03 by the operator, through the questionnaire and its drawings for findings 79, 80 and 83 to 85.
- Source: findings 79, 80 and 83 to 85 of the [UI findings](../../reviews/2026-11-23-ui-findings.md), with their operator choices.
- Technical choices: items 4, 11, 13, 15, 17, 18, 22 and 24 are choices of the main session. The operator can change each of them.
- Bar: crosses modules (the retire state of the core, the delete draft route, the Retire block, the first sheet, the final sheet and `pages.js`). It also prevents an opposite choice by mistake: without this record, an agent keeps the done mark of step 1 for a draft that no app has seen.
- Changes: [ADR 0299](0299-feed-moves-and-retirement.md) items 96 to 98, 109, 110, 112 to 114 and 140. The rows of the first sheet, the steps and the head line of the Retire block, the file list of the final sheet and the place of the domain line change (items 1 to 25).
- Changed by: [ADR 0349](0349-retire-and-remove-is-the-last-section-of-settings-and-the-row-menu-opens-it.md) items 1 to 3, on 2026-12-15. "Retire and remove" is the last section of the Settings page of the feed, not of the feed page.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0277](0277-shell-and-navigation.md) items 61 to 70 for the tiers of the sections, [ADR 0369](../../adr/0369-review-and-write.md), musicindex ADR 0085 R-CONFIRM-1 item 2, R-MSG-1 and R-CASE-1, and musicindex ADR 0064 R-ACT-8 to R-ACT-12.

## Context

The operator check of rc.35 and of task 271 on 2026-12-03 found these problems:

- The first sheet of a delete has the rows "Take the feed out of the apps" and "Delete the file" with "Music Index does not hold this feed." The two rows seem to disagree. The line of the third row gives the reason why Studio permits the delete, not what the delete does (finding 79).
- The fold "Feed facts" is followed by the domain warning, the Retire block and **Remove from Collection**. A person who opens it to copy the GUID sees a destructive button (finding 80).
- Before the write of a retire, the head line says "Write the draft to start", and step 1 has the done mark. No app knows about the retire then (finding 83).
- Step 2 checks Music Index one second after the write and asks the person to check again. It does not say that Music Index needs time (finding 84).
- The check box "Also delete the audio and image files" gives only a count (finding 85).

## Decision

### The First Sheet Of A Delete (Findings 79 And 83)

1. The first row is "Move the feed to a different file host", with "Apps and Music Index follow. Nothing is lost." It opens the sheet "Move This Release…". This changes ADR 0299 item 96.
2. The second row is "Take the feed out of the apps", with "The file stays. You can stop this later." It does not show when the hosted file already has "Hide from apps" on. The core gives this state in the answer of the retire state, and the UI adds no rule (ADR 0065). This changes ADR 0299 item 97.
3. The third row is "Delete the feed", with "The feed stops working in each app." The line of a leftover copy (ADR 0299 item 103) stays below it. This changes ADR 0299 item 98.
4. The final sheet has the title "Delete the Feed", and step 3 of the Retire block has the text "Delete the feed" and the button **Delete the Feed**. The same word thus names the row, the step and the sheet (musicindex ADR 0085 R-CONFIRM-1 item 2). This is a choice of the main session. It changes ADR 0299 items 98, 109, 112 and 113. The write button of the review keeps **Delete the Feed File** (ADR 0299 item 118), because it names the file operation of the diff.

### The Section "Retire And Remove" (Finding 80)

5. The fold "Feed facts" holds only the facts: the address source, the new feed address, the feed GUID, the file, the version and the announcement.
6. The last section of a release page, of a publisher page and of a playlist page has the heading "Retire and remove". `pages.js` gives it after the section "Feed", in the tier `setup` (ADR 0277 items 61 to 70).
7. The section holds, in this sequence: the domain line (ADR 0299 item 136 or 137), the Retire block or **Delete from File Host…** of a feed with a file host (ADR 0299 items 95 and 109), and **Remove from Collection** or **Discard the Release…** (ADR 0285).
8. The domain line of the section "Feed" moves to this section. This changes ADR 0299 item 140.
9. A destructive button is the first button of its row (musicindex ADR 0064 R-ACT-8 to R-ACT-12).

### The Steps Before And After The Write (Finding 83)

10. Before the write of a retire (`ask` is `draft_only`), the head line is "Review and write to start." Step 1 has no done mark, and its text is "Not written yet." Step 2 says "Waits for step 1." This changes ADR 0299 items 109 and 110.
11. Step 1 then has **Stop Retiring** and **Review**, with **Review** as the last button and the primary button. **Review** opens Review, as the button of the top bar does. This is a choice of the main session.
12. After the write (`ask` is `written`), step 1 has the done mark and "Written at {time}, with a podping." The core gives the time of the write that set "Hide from apps", and whether a podping went out for it. When no podping went out, the text is "Written at {time}." The UI adds no rule (ADR 0065).
13. With `ask` `written_cleared`, the head line is "Review and write to stop." This is a choice of the main session, so that the two head lines have the same form.

### The Check After The Write (Finding 84)

14. After the write of a retire, step 2 says "Music Index reads the feed after the podping. Studio checks again by itself for 10 minutes." Then it shows "Checked at {time}" with **Check Again**, then "Studio cannot check Podcast Index." It shows no countdown.
15. While the page is open, Studio reads the retire state again each 30 seconds until `removal_done` is true or 10 minutes after the time of item 12. The 10 minutes count from the write time of the core, so that a page that opens again continues the same window. This is a choice of the main session.
16. After the 10 minutes, step 2 says "Music Index reads the feed after the podping." and keeps **Check Again**.
17. A failed check of item 15 does not show an error notice. Step 2 keeps the last answer and its time. **Check Again** shows an error as before. This is a choice of the main session.

### The File List Of A Delete (Finding 85)

18. Below the check box "Also delete the audio and image files", a fold "Show the files ({n})" lists each file that the delete can remove. Each file has its own check box, its type and its size. The fold has **Select All** and **Deselect All**. This layout is a choice of the main session from the drawing.
19. The check box of the row is on when each file is selected, off when no file is selected, and in the mixed state when some files are selected.
20. Below the list, the files that stay are listed with their reason: a file that a different feed uses, or a pointer file (ADR 0299 items 114 and 116).
21. The core gives the list, the type, the size and the reason of each file. The delete draft route takes the selected files. The core refuses a file that must stay. The UI adds no rule (ADR 0065). This changes ADR 0299 item 114.
22. Review names each selected file, as it does now. A file that the person did not select is not in the diff.

### What Does Not Change

23. The final sheet keeps its three state points and the typed title (ADR 0299 item 113).
24. Open item 170 of ADR 0299 does not change in this record. This is a choice of the main session: the open point is a conflict of earlier records, not a finding of this check.
25. The rule of ADR 0299 items 101 and 102 does not change. A feed that Music Index holds has no delete in Studio.

## Invariants

- No feed rule in the UI (ADR 0065). The core gives the hide state of the hosted file, the write time, the podping, the file list and the reason of each file that stays.
- No step shows the done mark before an app can know about it.

## Mechanical Guards

- A Node test of the first sheet model: the three rows and their texts, and no second row when the hosted file hides the feed.
- A Node test of `retireSteps` and `retireHeadLine`: `draft_only` gives no done mark, "Not written yet.", "Waits for step 1." and "Review and write to start."; `written` gives the done mark and the text of item 12 with and without a podping; `written_cleared` gives "Review and write to stop."
- A Node test of the check window: a model function gives the next check for a time in the window, and no check after 10 minutes or after `removal_done`.
- A Node test of `pages.js`: "Retire and remove" is the last section of the three feed pages, and the section "Feed" holds only the row `facts`.
- A core test and an API test: the retire state gives the hide state of the hosted file, the write time and the podping. The delete draft route takes a list of files, deletes only those, and refuses a file that a different feed uses and a pointer file.
- A Node test of the file list model: Select All, Deselect All and the mixed state.

## Visual Checks

- The first sheet of a feed that Music Index does not hold, with the three rows, and the same sheet with the hosted file hidden, with two rows.
- The Retire block before the write, after the write within the 10 minutes, and after the 10 minutes.
- A release page with the fold "Feed facts" open and the section "Retire and remove" below it.
- The final sheet with the fold of the files open and a mixed selection.
- Each in Light and in Dark, at 1280 px and at 390 px, with the sheet check at 390 px and 761 px.

## Alternatives Considered

- A countdown in step 2 (finding 84). Not chosen by the operator.
- A Podcast Index key for a check of Podcast Index (finding 84). Not chosen by the operator.
- An Undo button for each file in the final sheet in place of a list (finding 85). Not chosen: Review already gives **Undo**, and the person must see the files before the delete.

## Consequences

- The retire state answer has more fields.
- An open page of a retire sends up to 20 requests to Music Index in 10 minutes.
