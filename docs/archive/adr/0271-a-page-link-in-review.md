> Archived: superseded by [ADR 0369](../../adr/0369-review-and-write.md) on 2026-12-23. ADR 0369 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0271: A Page Link In Review

- Status: Superseded by ADR 0369
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). This ADR makes no new decision. It restates each live rule of the ADR items that it supersedes, with each change from a subsequent ADR.
- Supersedes: [ADR 0218](0218-a-page-link-in-review-and-a-suggestion-starts-with-no-person.md) items 1 to 9, A Page Link In Review. [ADR 0332](../../adr/0332-people.md) restates items 10 to 14.
- Changed by: [ADR 0388](../../adr/0388-feed-check.md) items 48 and 73, on 2026-12-23. It restates the change of the archived [ADR 0326](0326-feed-check.md) items 48 and 73, on 2026-12-07. It restates the change of the archived [ADR 0302](0302-feed-check.md) items 48 and 73 of 2026-12-04, which restates the change of the archived [ADR 0275](0275-a-page-has-one-feed-check-row-and-the-findings-open-in-a-sheet.md) items 8 and 16 of 2026-11-29. Item 8: on a release, the row "Artist page" gives the finding with one button. On each other feed, the sheet "Feed Check" gives it.
- Uses: [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 5 to 8 for the links of a publisher feed. [ADR 0388](../../adr/0388-feed-check.md) for the findings. [ADR 0007](0007-draft-diff-write-and-announce.md) for Review.
- Uses: [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) items 17 to 21 for the page rule, its finding and the stop in Review. [ADR 0217](0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md) item 2 for the result panel.
- Uses: these current ADRs own a part of this area. This ADR names each one at its item. [ADR 0251](0251-review-writes-the-two-sides-of-a-changed-link.md) item 13 (the choice "New artist page…"), [ADR 0388](../../adr/0388-feed-check.md) item 68 (a link with no role), [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 2 and 19 (the field **Artist** of a release).

## Context

- ADR 0218 gave two decisions of the journeys of a new independent artist ([analysis](../../research/2026-11-18-user-journeys/analysis.md), themes T4 and T6). T4 put the page link into Review. T6 started a suggestion with no person.
- ADR 0251, ADR 0252 and ADR 0257 then changed the T4 items. A new change to ADR 0218 needs a fourth "Changed by" line. The global decision of 2026-11-14 (musicindex-research `df7b823`) permits three.
- This ADR restates T4, items 1 to 9, with the same item numbers. ADR 0270 restates T6, items 10 to 14, as a part of People.
- ADR 0213 gave the page refusal and its finding. ADR 0256 restates ADR 0213 with the same item numbers. Thus this ADR cites ADR 0256 items 18 and 21 where ADR 0218 cited ADR 0213 items 18 and 21.
- The archived ADR 0218 keeps its context, its alternatives and its checks for research.

## Decision

1. When Review shows the page refusal of ADR 0256 item 21, the refusal panel holds the link. The panel has the title of ADR 0256 item 18 and one line of explanation. It also has the select menu of the pages and the button **Link and Continue**. ADR 0252 item 5 gives the panel of a release with a link with no role (ADR 0252 item 1):
   - The panel has the line of item 8 under its first line. It has the button **Make It the Artist Link** above the select menu.
   - The button does the repair of item 8 and loads the diff again. When the refusal goes, the write button works.
2. The texts:

   | Refusal | Line | Menu label | Write line |
   |---|---|---|---|
   | No artist page | "Music Index lists each release under its artist." | "Artist page" | "Link an artist page first." |
   | No artist, label or publisher page | "Music Index lists each feed under its page." | "Page" | "Link a page first." |

3. The menu has the placeholder "Select a page" and the same pages as the menu "Link to an artist or label page" of the feed. For a release, the menu has the pages of the field **Artist** (ADR 0257 items 2 and 19). In Review of a release, the menu always shows, and its last choice is "New artist page…" (ADR 0251 item 13). **Link and Continue** is disabled until a selection.
4. **Link and Continue** makes the same link as **Link to This Page** of the section. For a release, **Link and Continue** sets the value of **Artist** (ADR 0257 item 19). Then Review reads the diff again. When the refusal goes, the write button works.
5. While the refusal shows, the write button shows disabled. The write line of item 2 shows above the footer.
6. The panel can make an artist page:
   - For a release, with the choice "New artist page…" selected, **Link and Continue** opens the form that makes an artist page (ADR 0251 item 13). The new artist page gets the `itunes:author` text of the release as its name (ADR 0257 item 19). After the page is made, Studio links the release to it, and the user is on the release with Review open. The panel of a release has no button **Make an Artist Page…**.
   - For a playlist and a show feed, when the collection has no page for the menu, the panel has the button **Make an Artist Page…**, not the menu. It opens the form that makes an artist page. After the page is made, Studio links the feed to it, and the user is on the feed with Review open.
7. A link in Review can also change the draft of a page. Then the result panel of ADR 0217 has the line "{page title} also changed." under its first line, with the button **Open {page title}**.
8. The finding of ADR 0256 item 18 on the tab **Issues** (ADR 0228 item 13) gets the line "Studio cannot write it before the link." The level and the button **Link a Page** stay. ADR 0252 items 2 to 4 and 6 give these changes:
   - A release can have the finding "This release has no artist page." and a link with no role. Then the finding gets the line "The link to {title} has no role." Its first button is **Make It the Artist Link**, and its second button is **Link a Page**.
   - `{title}` is the title of the linked feed in the collection. With no such feed, it is the `title` attribute of the link. With no `title`, it is the `feedUrl` of the link.
   - **Make It the Artist Link** adds `rel="artist"` to the first link with no role, in the draft (ADR 0174). It changes no other attribute and no other link. The user then writes the draft in Review.
   - On a read-only feed (ADR 0174), the findings "This release has no artist page." and "This feed has no artist, label or publisher page." (ADR 0256 item 18) have the level Notice. They have no button and no line "Studio cannot write it before the link." On a feed that Studio can write, the level stays Stop.
9. The section "Linked artist and label pages" of a playlist and of a show feed does not change. Its button **Link to This Page** stays. A release has the fields of ADR 0257 items 1 to 8 in place of the section (ADR 0257 item 20).

## Alternatives Considered

From ADR 0218 (T4):

- A link in Review and one button that writes the release and the page. Not selected. One button makes two writes, and a failed second write gives a mixed result.
- A better explanation, with the trip to the section. Not selected. The journey stays at 8 to 11 steps.
- A warning in place of the stop. Not offered. The operator selected the stop on 2026-11-14 (ADR 0213, restated in ADR 0256).

The archived ADR 0218 and the changing ADRs give the alternatives of each change.

## Consequences

- A user with no artist page can make one from Review. The release then has a link, and the artist page has a draft to write.
- The write of the artist page stays a separate write. The result panel tells it.

## How This Decision Is Checked

Mechanical. The tests of ADR 0218 and of the changing ADRs enforce these items, and this ADR adds no test:

- A UI test examines the view of the page refusal: the texts of item 2 and the state of **Link and Continue** with and without a selection (`crates/api/ui-tests/feedcheck.test.mjs`).
- A UI test examines the line of item 7 in the result panel.
- A core test examines the line of item 8 in the finding.
- The checks of ADR 0251 item 13, ADR 0252 and ADR 0257 item 19 examine their changes to items 1, 3, 4, 6 and 8.

Visual: no new visual check. Task 175 and the changing ADRs give the visual checks of these items.

Human: no new human check.

## Item Map

The map gives the item of this ADR for each item of ADR 0218. "Changed" names the subsequent ADR that gave a change to the item.

| Old item | New item |
| --- | --- |
| ADR 0218 item 1 | 1 (changed: ADR 0252 item 5) |
| ADR 0218 item 2 | 2 |
| ADR 0218 item 3 | 3 (changed: ADR 0251 item 13 and ADR 0257 item 19) |
| ADR 0218 item 4 | 4 (changed: ADR 0257 item 19) |
| ADR 0218 item 5 | 5 |
| ADR 0218 item 6 | 6 (changed for a release: ADR 0251 item 13 and ADR 0257 item 19) |
| ADR 0218 item 7 | 7 |
| ADR 0218 item 8 | 8 (changed: ADR 0252 items 2 to 4 and 6, the tab name of ADR 0228 item 13 and the finding text of ADR 0256 item 18) |
| ADR 0218 item 9 | 9 (changed: ADR 0257 item 20) |
| ADR 0218 items 10 to 14 | [ADR 0332](../../adr/0332-people.md) items 39, 38, 96, 97 and 37 |
