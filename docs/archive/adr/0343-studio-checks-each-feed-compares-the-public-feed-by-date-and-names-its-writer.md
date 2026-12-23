> Archived: superseded by [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) on 2026-12-23. ADR 0370 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0343: Studio Checks Each Feed, Compares The Public Feed By Date, And Names Its Writer

- Status: Superseded by ADR 0370
- Date: 2026-12-15
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-13 by the operator, through the questionnaire of finding 170 of the [UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected "Compare by date". This record makes that change, and it restates each live rule of the two records that it supersedes.
- Supersedes: [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md), Studio Checks Each Feed And The Left Panel Marks Its State. ADR 0259 had three "Changed by" lines.
- Supersedes: [ADR 0269](0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md), A Change From Outside Gives Choices By Case And Names Its Writer.
- Changes: [ADR 0321](0321-catalog-and-overview.md) item 67. The text "No changes" becomes "No edits in Studio" (item 24).
- Technical choices: items 3, 25 and 26 are choices of the main session. The operator did not receive them as a question.
- Uses: [ADR 0288](0288-studio-takes-each-change-from-outside-at-the-start.md) and [ADR 0315](0315-only-a-conflict-from-outside-gives-a-notice.md) for the start step and its notice. They stay current. [ADR 0211](0211-studio-follows-a-move-that-a-different-studio-made.md) for the moved result and the Warning color. [ADR 0184](../../adr/0184-after-a-move-studio-shows-the-podping-of-the-move.md) for the notice after a move by Studio. [ADR 0129](0129-a-draft-takes-a-change-of-the-hosted-file.md) for the merge. [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) item 3 for the conflict check and item 6 for a draft with no edits. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md), no feed rule in the UI. [ADR 0345](../../adr/0345-catalog-and-overview.md) items 28 and 49 for the Overview rows and the Catalog rows.
- Bar: crosses modules (core, API and UI). An agent can also make the opposite choice by mistake: without this record, the mark names a cause that Studio does not know.

## Context

- ADR 0259 gave the check for a change from outside and the state marks. ADR 0269 gave the notice by case and the line about the writer. ADR 0259 had three changes, so a fourth change needs one current record.
- On 2026-12-13 the operator added an old local copy of the live data as a folder file host. Studio read that copy. The public feed was newer, and the release showed "Changed outside Studio". Nobody changed the feed after a write of Studio, so the mark gave a wrong cause (finding 170).
- The check compares only a SHA-256 hash of the bytes. The result tells only that the two files are different. The core already reads the channel `generator` and the channel `lastBuildDate` of the public file (ADR 0269 items 1 to 4).
- The line "No changes" below the mark reads as "nothing changed". It means that Studio has no edits that are not saved.

## Decision

### The Check

1. After the feed list loads, Studio checks each feed with a public address: releases, artist pages, label pages, publisher pages and other feeds. Each open of Overview checks again (ADR 0345 item 28). A feed page checks its feed when it opens. No worker runs in the background.

2. The check compares the file at the public address with the last file that Studio read or wrote. The result "changed" shows a mark on the row of the feed and a notice on the feed page (items 14 to 17). The mark and the notice have the Warning color and the triangle icon (ADR 0211 items 20 and 22).

3. For the result "changed", the core reads the channel `lastBuildDate` of the public file and of the last file that Studio read or wrote. The answer of the check gives `direction`:
    - `newer` when the date of the public file is later.
    - `older` when the date of the public file is earlier.
    - `differs` when one file or the two files have no date, or when the two dates are the same.

    The answer also gives `public_date` and `studio_date`, as Unix seconds or null.

4. A pointer file at the folder address gives the result "moved" (ADR 0211 items 1 to 5). The folder address is the address that the file host gives for the path of the feed. A pointer file names a different address in `itunes:new-feed-url`. The last read can name no new address, or a different one, in `itunes:new-feed-url`. A new value in the public file also gives "moved".

    The result "moved" comes before "changed". Studio shows no second notice about other sources for the same address. The move notice has the Warning color and the triangle icon (ADR 0211 item 20).

5. The warning says "A different Studio moved this feed." It gives the new address and the connected file host that gives it, when one does. It says "The old address has a pointer file." It has **Follow the Move**, **Move It Back…**, **Show the Difference** and **Keep This File Host** (ADR 0211 items 6 to 8). **Show the Difference** opens the comparison of ADR 0129. **Move It Back…** shows only in the conditions of ADR 0211 item 18. **Keep This File Host** hides the notice until the public file changes again.

6. The check asks Music Index for the feed address of each feed page. A different address gives a notice on the feed page, with the two addresses, and no mark on the row. With no answer, or with no entry for this feed, the page shows nothing. The source address of the last written move by this Studio gives the move notice of ADR 0184 items 3 to 9. That notice gives the podping state. ADR 0189 items 3 to 7, ADR 0191 item 4 and ADR 0299 item 146 give its current line and send buttons.

7. The check reads only public addresses, so it needs no vault. A feed with no public address has no check.
8. A read that fails shows nothing, and it does not change an earlier result. A page does not wait for a check.
9. The check writes nothing and changes no draft. Only the start step of ADR 0288 and a button of items 15 and 16 change a draft.
10. The core makes the comparison, selects the case and gives the result. The UI shows it (ADR 0065).
11. Settings has the check box "Check for outside changes", which starts on. With the box off, a page sends no request for this check.
12. Each read has a time limit, and Studio reads a maximum of 4 feeds at one time. On a server, the network policy of ADR 0057 applies.
13. A feed with no record takes the bytes of its first check as its start, so that check gives no result. Each subsequent read or write of Studio records its bytes. After a write, the bytes from before that write are not a change, because a public address can give them for a short time.

### The Notice On The Feed Page

14. The words of the result give only what Studio knows. The mark of the result "changed" says:
    - "Public feed is newer" for the direction `newer`.
    - "Public feed is older" for the direction `older`.
    - "Public feed differs" for the direction `differs`.

    The mark of the result "moved" says "Moved to a new address".

15. A feed with the result "changed" and a draft with no edits (ADR 0007 item 6) shows the notice with two buttons:
    - **Take the New File** reads the public file again, as "Read Again" does.
    - **Show What Changed** opens the comparison of ADR 0129 in Review. With no edits, it lists only the changes of the public file. It changes no draft.

16. A feed with the result "changed" and a draft with edits shows the notice with the added sentence "You have edits that are not written." It has three buttons:
    - **Merge My Edits…** opens the merge of ADR 0129 items 1 to 8.
    - **Take the New File, Discard My Edits…** asks for a confirm. Then Studio discards the draft and reads the public file again.
    - **Keep My Draft** hides the notice until the public file changes again, as **Keep This File Host** does (item 5). A subsequent write meets the conflict check of ADR 0007 item 3 and the notice of ADR 0186.

    The notice of this item shows only for a feed that waits for a choice, or for a change after the start step (ADR 0288 item 11).

17. The first sentence of the notice of items 15 and 16 says what Studio knows:
    - "The public feed is newer than the copy in Studio." for `newer`.
    - "The public feed is older than the copy in Studio." for `older`.
    - "The public feed is different from the copy in Studio." for `differs`.

    The notice then gives the two dates: "Public feed: DATE, TIME. Copy in Studio: DATE, TIME." A side with no date says "no date".

18. The notice names the writer of the public file: "Written by TEXT on DATE, TIME". With no `generator`, the line says "Written by an unknown app". With no build date, the line has no time.

19. The core gives the case in the answer of the check, as `draft_edited`. It uses the rule of ADR 0007 item 6. The UI selects the buttons from that value only.

### The Writer Of The Public File

20. The core reads the channel `generator` and the channel `lastBuildDate` of the public bytes of each check. The answer of the check gives `writer` with `text`, `studio_version`, `newer` and `written_at`.
21. The core compares versions only when the text starts with `Music Index Studio ` and the rest is a SemVer 2.0.0 version, for example `0.1.0-rc.33`. The comparison uses SemVer precedence. `newer` is true when that version is higher than the version of the running Studio. Each other text gives `studio_version` and `newer` of null.
22. The text of a different tool is only shown. No rule of Studio reads it for a decision.

### A Newer Studio Wrote The File

23. When `newer` is true, these rules apply:
    - The feed page shows a Warning notice: "A newer Studio wrote this feed (VERSION). This Studio is VERSION. A write from here can use older rules." The notice shows also when the result of the check is not "changed".
    - Before a write of the feed, Review asks one confirm: "Write with an older Studio?", with **Cancel** and **Write Anyway**. The write of a change set asks one confirm that names each such feed.
    - The core gives `newer_writer` in the answer of the diff, from the base bytes of the draft. Review does not compare versions.
    - Editing stays available, and Studio does not block the write.

### The Marks And Their Store

24. A row of the left panel and a row of Overview show at most one state mark, between the name and the count. A current feed has no mark. The marks, from the most urgent:
    - **Outside**: a cloud with "!", in the Warning color (ADR 0211 items 20 and 21). The check found the result "changed" or "moved". The tooltip gives the words of item 14.
    - **Changes not written**: a pencil, in the color `changed` of musicindex ADR 0105. The draft state is "new" or "changed".
    - **Not checked**: a dashed circle, in the `--muted` color. Since the start, Studio did not read the public file correctly. The check runs, the read did not succeed, the feed has no public address, or the check is off in Settings. A click on "Not checked" also checks the feeds that are not checked (ADR 0261 items 17 to 19). During that check, the mark is a spinner with the text "Checking".

    The text of a feed with no edits in its draft is "No edits in Studio", in place of "No changes".

25. When a set of feeds has more than one direction, the tooltip of the row gives "Public feed differs". A set with only one direction gives the words of that direction.

26. The words of item 14 use "Public feed" for each kind of feed, because the check reads the public address. Each notice uses the words of the Catalog for the kind (ADR 0274) only in its title.

27. A tree row covers its feed and each release that it shows, also when the row is open. It does not cover the rows below it, because these rows have their own marks. "No artist yet" and "Other feeds" cover the feeds that they hold (ADR 0345 item 49).

28. Each mark has a tooltip and an accessible name. The accessible name of the row adds the state. The shape of each mark is different, so the color is not the only sign.

29. One store in the shell keeps the results. The left panel and the rows of Overview read the same results. After each write of a feed, the store checks that feed again. This applies also to each feed of a change set.

30. The response of `GET /feeds/{id}/outside` gives `read`. It is true when the read of the public file succeeded in this request.

31. Each draft answer of the core gives `draft_state`, with the same value as the feed list. The UI puts this value in the row of that feed in the list. Thus the pencil shows or goes after each save, with no new read of the list. The core stays the source of the state (ADR 0065).

32. The feed list loads again when the window gets the focus again. Thus a change from a different window shows. At most one load runs in 30 seconds.

33. **Show the List** of the start notice (ADR 0315 item 3) opens a sheet with one row for each changed feed. A row opens its feed page.

34. The words of the buttons are the words of items 15, 16 and 23. "Read Again" stays only on a feed with no result.

35. A subsequent record decides a button "Check Everything", the check of the media files and the report of the results. That record needs a mockup of the report first.

## Alternatives Considered

- Keep "Changed outside Studio". Not chosen by the operator: the words give a cause that Studio does not know (finding 170).
- Compare by the time of the file host. Rejected by the main session: a file host can change the time of a file with no change of the feed. A folder copy has the time of the copy.
- A date only in the notice, with "Public feed differs" on each row. Not chosen by the operator: the row then does not tell which file is newer.

## Consequences

- Each open of Overview sends one read for each feed, and each host can see these reads in its log.
- Each open of a feed page sends one request to Music Index with the feed GUID.
- A file host that changes the bytes of a file can give a false result. The comparison uses the file bytes, so a change of a header does not count.
- The direction comes from the feed, not from the file host. A tool that does not set `lastBuildDate` gives "Public feed differs".
- An older Studio warns about each feed that a newer Studio wrote. The warning goes after that Studio is updated, or after it writes the feed.
- The answer of the check and the answer of the diff each have more keys.

## Invariants

- The check writes nothing to a host and changes no draft (item 9).
- A draft with edits never loses an edit without a confirm of the user.
- Only the core compares dates and versions and selects the case.

## Non-goals

- A version check of a feed that no check read.
- A decision from the tag of a different tool.
- An update of Studio from the notice.

## How This Decision Is Checked

Mechanical:

- A core test: the check of a public file with a later `lastBuildDate` than the last file of Studio gives `direction` `newer`. An earlier date gives `older`. A missing date on one side, or the same date, gives `differs`.
- A core test: the check of bytes with `Music Index Studio 0.1.0-rc.33` in a Studio of version `0.1.0-rc.32` gives `newer` true. The same Studio gives false for `0.1.0-rc.32` and `0.1.0-rc.9`. `MSP 2.0 - Music Side Project Studio` gives `text` and null for `studio_version` and `newer`. No tag gives a null `text`.
- A core test: the check gives `draft_edited` false for a draft with no edits, and true for a draft with an edit.
- A core test: the answer of the diff gives `newer_writer` from the base bytes of the draft.
- An API test: the answer of `GET /feeds/{id}/outside` has the keys `read`, `writer`, `draft_edited`, `direction`, `public_date` and `studio_date`.
- A Node test: the mark words of item 14 for each direction and for "moved". The UI has no text "Changed outside Studio" or "Moved outside Studio".
- A Node test: the notice model gives the two buttons of item 15 for `draft_edited` false, and the three buttons of item 16 for true. The first sentence follows item 17, and the date line gives "no date" for a missing side.
- A Node test: the writer line of item 18 for a Studio text, a different tool and no tag.
- A Node test: the mark function gives these results, and a more urgent state wins:
    - "outside" for a set with a changed or a moved feed
    - "pending" for a set with a draft that is not written
    - "unchecked" for a set with a feed that Studio did not read correctly
    - no mark for a set of current feeds
- A Node test: the draft label of a feed with no edits is "No edits in Studio".
- A Node test: the write of a change set asks the store to check each written feed again.
- A Node test: Review asks the confirm of item 23 when a feed has `newer_writer` true.

Visual, from agent screenshots at 1280 px in the dark and the light theme, and at 390 px:

- The marks show between the name and the count. An up-to-date row has no mark. A tooltip shows on each mark.
- The notices of items 15, 16 and 23, with the date line and the writer line.

Human, by the operator:

- In the desktop app, a folder file host with an old copy of a live feed gives "Public feed is newer" on its row.

## Item Map

| Superseded item | New item | Source of the change |
| --- | --- | --- |
| ADR 0259 items 1 and 18 | 1 | ADR 0345 item 28: Overview in place of Releases. |
| ADR 0259 item 2 | 2 and 3 | This record: the direction by date. ADR 0269 item 5 and 6 for the notice. |
| ADR 0259 item 3 | 4 | None. |
| ADR 0259 item 4 | 5 | None. |
| ADR 0259 item 5 | 6 | None. |
| ADR 0259 items 6 to 7 | 7 and 8 | None. |
| ADR 0259 item 8 | 9 | ADR 0288 item 1 and ADR 0269 items 5 and 6. |
| ADR 0259 item 9 | 10 | None. |
| ADR 0259 items 10 and 11 | 11 and 12 | ADR 0345 item 28: no Releases page. |
| ADR 0259 items 12 and 13 | 13 | None. |
| ADR 0259 items 14 and 15 | 24 | This record: the tooltip words and "No edits in Studio". ADR 0280 item 15: the pencil color. |
| ADR 0259 item 16 | 27 | None. |
| ADR 0259 item 17 | 28 | None. |
| ADR 0259 item 19 | 29 | None. |
| ADR 0259 item 20 | 30 | None. |
| ADR 0259 items 21 and 22 | 31 and 32 | None. |
| ADR 0259 item 23 | 35 | None. |
| ADR 0269 items 1, 3 and 4 | 20 to 22 | None. |
| ADR 0269 item 2 | 18 | None. |
| ADR 0269 items 5 and 6 | 15 to 17 | This record: the first sentence by direction and the date line. ADR 0288 item 11. |
| ADR 0269 item 7 | 5 | None. |
| ADR 0269 item 8 | 19 | None. |
| ADR 0269 items 9 to 12 | 23 | None. |
| ADR 0269 items 13 to 15 and 17 | None | ADR 0288 item 9 and ADR 0315 replaced the banner. |
| ADR 0269 item 16 | 33 | ADR 0315 item 3. |
| ADR 0269 item 18 | 29 | None. |
| ADR 0269 items 19 and 20 | 34 and 2 | None. |
| ADR 0321 item 67, "No changes" | 24 | This record. |
