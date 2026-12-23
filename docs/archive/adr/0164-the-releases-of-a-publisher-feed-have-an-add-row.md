> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0164: The Releases Of A Publisher Feed Have An Add Row

- Status: Superseded by ADR 0381
- Date: 2026-11-10
- Owner: operator
- Accepted: 2026-11-10 by the operator, through the questionnaire. The operator selected the drawing "Row in Releases".
- Revised: 2026-11-10 by the operator. Items 6 and 7 come from the check of the first version: the list view of a group also gets the action, and the title of the sheet names the page.
- Changed: 2026-11-14 by the operator, at the human check walk. Item 2 gives **＋ Add a Release** to each role.
- Changes: [ADR 0119](0119-a-new-user-starts-as-a-musician-or-a-label.md) item 9.
- Uses: [ADR 0041](0041-publisher-feeds-and-two-way-links.md) for the two-way link and its notices. [ADR 0260](0260-the-welcome-page-and-the-first-steps.md) item 8 for the first-step rows. [ADR 0369](../../adr/0369-review-and-write.md) for the write.
- Changed by: [ADR 0213](0213-a-release-starts-on-the-page-of-its-artist.md) items 1, 4 and 6 to 8: only the page of an artist has the add row, and the form of a release has its own fields.
- Changed by: [ADR 0224](0224-a-finding-that-stops-the-write-and-a-new-release-opens-add-tracks.md) items 7 and 8, on 2026-11-19. Item 3: a new release with no track opens with the sheet "Add tracks".
- Changed by: [ADR 0388](../../adr/0388-feed-check.md) items 56 and 57, on 2026-12-23. It restates the change of the archived [ADR 0326](0326-feed-check.md) items 56 and 57, on 2026-12-07. It restates the change of the archived [ADR 0302](0302-feed-check.md) items 56 and 57 of 2026-12-04, which restates the change of the archived [ADR 0273](0273-feed-check-and-issues.md) items 56 and 57 of 2026-11-29, which restates the archived ADR 0224. Item 3: a new release with no track opens with the sheet "Add tracks".

## Context

ADR 0119 item 8 gives a publisher feed with no release one large first-step row. Since the correction of item 3 of the [findings of 2026-11-10](../../reviews/2026-11-10-local-use-findings.md), that row does not show for a feed with a release.

Thus an artist with releases had no action on its page that makes a new album. The section **Releases** only linked an album of the collection. The operator asked where an artist makes a new album.

The first-step row also did not link the new album to the artist. The form sent no publisher feed, so the album was not a release of the artist.

## Decision

1. The section **Releases** of a publisher feed has an add row at its end, below the releases. The row shows when the feed has a file host and has no first-step row of ADR 0260 item 8.
2. The words of the row come from the first role of the feed:
    - artist: **＋ Add a Release**. The form starts with the name of the artist in **Artist**.
    - each other role: **＋ Add a Release**. The form has no start value.
3. The row opens the same form as the first-step row. When the form makes an album or a playlist, Studio links it to this publisher feed with the two-way link of ADR 0041. Then the page of the new release opens. This applies also to the first-step rows, and it changes ADR 0119 item 9.
4. When the link fails, the publisher page stays open and shows the error. The new release stays in the collection, and the field **Release** offers it.
5. The link changes the two drafts, as each link of ADR 0041 does. The user writes them through Review (ADR 0007).

### The List View Of A Group

6. The list view of a group of a publisher feed (ADR 0345 item 69) has the same action, as a button adjacent to "Open the Feed". It has the words of item 2, and it shows when the feed has a file host. It shows also when the group has no release, because the list view has no first-step row. Items 3 to 5 apply, but when the link fails, the list view stays open. At 760 px or less, a group opens in the one stack of the left panel, which has no list view. There, the add row of item 1 is the action.

### The Title Of The Sheet

7. The title of the sheet that makes a feed names the page that it makes. It follows the type and the role in the form:
    - album: "Make a new release"
    - artist or label, with the role artist, label or hosting: "Make a new artist page", "Make a new label page" or "Make a new hosting page"
    - artist or label, with no role: "Make a new artist or label page"
    - show: "Make a new show"
    - playlist: "Make a new playlist"

    The button of the type "Artist or label" is "Make the Page". The group "Make a new feed" of the Add feeds page keeps its words (ADR 0119 item 10).

## Alternatives Considered

- **A button in the toolbar of the publisher page.** Not chosen: the toolbar holds the actions of the draft, not the content of a section.
- **The large first-step row for each artist.** Not chosen: the row is a first step. It is large so that a new user sees it, and it takes space from the releases.

## Consequences

- One function of the UI gives the add action: its words and its start value, or no action. One function gives the title of item 7.
- A new album of the artist is a release of the artist before its first write.

## Acceptance Criteria

Mechanical:

- The function gives "Add a Release" with the artist name for an artist with a release.
- The function gives "Add a Release" with no start value for a label with a release.
- The function gives no action for a feed with no file host. The page of the feed does not show the row with a first-step row.
- The title function gives the words of item 7 for each type and role.
- The Node tests pass.

Visual, from agent screenshots at 1280 px in the dark theme, and at 390 px in the light theme:

- The add row is at the end of the section **Releases**, in the style of the other add rows.
- The row opens the form, with the artist name for an artist.
- After **Make the Release**, the page of the new release opens, and the publisher page lists it.
- The list view of a group shows the button, and a new release from it shows in the group.
- The title of the sheet changes when the type or the role changes.
