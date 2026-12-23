> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0220: A Release Page Links Its Page On Music Index

- Status: Superseded by ADR 0381
- Date: 2026-11-19
- Owner: operator
- Accepted: 2026-11-19 by the operator, through the questionnaire, from drawings. The operator selected "Header, when held".
- Technical choices: the main session selected items 2, 4 and 5.
- Orchestrator choice: 2026-12-23, for items 1 to 3. The text "Not in the index yet" follows musicindex ADR 0085 R-LINK-1 item 5. The operator can change it.
- Bar: crosses repositories. The address form belongs to musicindex ADR 0085 R-LINK-1, and HitIt uses the same form. An agent can also make the opposite choice by mistake: a link that shows before Music Index holds the feed.
- Uses: [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) for the outside check of the release page. [ADR 0277](0277-shell-and-navigation.md) item 107 for a link to another origin. [ADR 0388](../../adr/0388-feed-check.md) items 24 and 25 for the reads of Music Index.
- Source: [analysis of two journeys for a new independent artist](../../research/2026-11-18-user-journeys/analysis.md), theme T1 and observation O8.

## Context

- **O8.** No control opens the release on musicindex.org. HitIt has such a link (`HitIt/src/view_models/musicindex_link.rs:9`).
- The address of a feed page is `https://musicindex.org/#feed={podcast:guid}`. Studio already makes it with `musicindexFeedUrl` (`people.js:2496`), and the People page shows it as "Open on musicindex.org" (`peoplepages.js:822`).
- Right after the first write, Music Index does not hold a new feed. A link at that time opens an empty page.
- The release page asks Music Index when it opens and after each write. The route `GET /feeds/{id}/outside?index=true` (`routes.rs:1856`) asks the index for the feed. Its answer does not tell if the index holds the feed.

## Decision

1. The header of a release page shows the link "Open on musicindex.org" under the feed address when Music Index holds the feed. When Music Index does not hold the feed, the text "Not in the index yet" shows in place of the link. At 760 px or less, the header shows no feed address ([ADR 0383](../../adr/0383-catalog-and-overview.md) items 66 and 84). The link is then an item of the menu **⋯** of the header, and the text is a disabled item. Choice of the main session for finding 206, 2026-12-22. The operator can change it.
2. The fact comes from the outside check of the release page. Its answer gets the field `held`:
   - `true`: the index holds the feed. The header shows the link.
   - `false`: the index does not hold the feed. The header shows the text.
   - `null`: the route did not ask the index, the read failed, or a new GUID replaced the GUID of the feed in the index. The header shows neither of them. It keeps an empty line in their place, so that an answer does not move the page.

   A feed that is hidden from apps, or whose file is deleted on its host, shows no link, no text and no empty line. Such a feed does not come into the index later. A feed with no public address has no empty line.
3. The link address and the link text are the same as on the People page (Context). A feed with no `podcast:guid` shows no link and no text.
4. The link opens in the system browser (ADR 0277 item 107).
5. Studio sends no new request for the link. When the outside check is off in Settings, the link and the text do not show.

## Alternatives Considered

- A button in the result panel after a write. Not selected. For a new release, the page can be empty for some minutes.
- The header link and the result panel button. Not selected. Two controls for one action.
- A link that always shows. Not selected. It can open an empty page.

## Consequences

- An artist opens the release page on Music Index from Studio when the page exists.
- After the first write, the header shows "Not in the index yet". The link shows when the outside check of the release page finds the feed in the index.

## How This Decision Is Checked

Mechanical:

- An API test examines `held` for a held feed, a feed that is not held, a replaced GUID, and a request with no `index=true`.
- A UI test examines the link and the text for each value of `held`, and the empty line. A feed with no GUID, a hidden feed and a deleted feed have none of them.

Visual, by screenshots of the main session before the commit:

- The release page header with the link, and with the text, at 1280 px and 390 px.
