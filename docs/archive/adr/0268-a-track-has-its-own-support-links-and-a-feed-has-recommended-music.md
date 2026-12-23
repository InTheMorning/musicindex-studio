> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0268: A Track Has Its Own Support Links, And A Feed Has Recommended Music

- Status: Superseded by ADR 0373
- Date: 2026-11-26
- Changed by: [ADR 0374](../../adr/0374-interface-components.md) item 70, on 2026-12-23. It restates the change of the archived [ADR 0274](0274-a-text-names-a-music-feed-a-release.md) item 2, on 2026-11-29. Items 1 to 3: "Use the release support links" replaces "Use the album support links".
- Changed by: [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 5 to 7, on 2026-12-04. Items 1 and 3: the track menu values are "Same as the release" and "Support links of this track". Item 5: "Recommended music" is at the end of the tab **Settings**.
- Owner: operator
- Accepted: 2026-11-26 by the operator, in a questionnaire with mockups. The operator selected these four options:
  - A menu in the track Credits section for the support links of a track (items 1 to 4).
  - A section on the Credits page for the podroll (items 5 to 12).
  - The name "Recommended music" (item 13).
  - A Warning with a repair for a podroll entry with no feed GUID (items 14 to 17).
- Technical choices: the main session selected the attributes that Studio writes (item 9), the row text (item 7) and the error text of item 16. The operator did not receive them as a question.
- Bar: opposite choice by mistake. Without this record, an agent can copy the funding editor for a track, or make a Stop for a podroll entry that another tool wrote.
- Source: the request of the operator on 2026-11-26, through the orchestrator. The survey `research_notes/music-feeds/funding-and-podroll.md` of musicindex-research commit 002b6d0 gives the state of each project. Its "Gaps" item 3 is the Studio gap.
- Uses: [ADR 0374](../../adr/0374-interface-components.md) for the sheet "Add a Support Link". [ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) item 4 for the picker sheet of a playlist. [ADR 0388](../../adr/0388-feed-check.md) items 39 and 40 for a link check of the podroll. [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) item 18 for the read of Music Index by feed address.

## Context

- The core model reads and writes `podcast:funding` of the channel and of each item (`Feed.fundings`, `Item.fundings`). It reads and writes `podcast:podroll` with the `podcast:remoteItem` attributes `feedGuid`, `feedUrl`, `medium` and `title`.
- The editor shows only the channel support links, on the Credits page. A track has no control for its own support links.
- The editor has no control for the podroll. Review shows the label "Podroll" and the changed values.
- The Podcast Namespace makes `feedGuid` necessary on a `podcast:remoteItem`. A feed that another tool wrote can have an entry with no `feedGuid`.
- The core model documents that the persons of an item take the place of the channel persons for that item. The track menu "Use the album credits" follows that rule.

## Decision

### The Support Links Of A Track

1. The Credits section of a track has a second menu, "Support links", below the credits. Its values are "Use the album support links" and "Support links for this track".
2. A track with no item `podcast:funding` uses the album support links. The support links of a track take the place of the album support links for that track, as the persons of a track do.
3. "Support links for this track" copies the album support links into the track. The track then shows the list and **＋ Add a support link**. "Use the album support links" asks for a confirmation when the track has links, and then removes each item `podcast:funding`.
4. The list and the sheet are the components `Fundings` and `FundingSheet` of the album. They get the address path of the item, so that a bad address shows on the correct field. The code does not copy them.

### Recommended Music

5. The Credits page of each feed has the section "Recommended music" below "Support links". It edits the `podcast:podroll` of the channel.
6. The section lists each `podcast:remoteItem` of the podroll in its sequence. Each row has Remove, Move Up and Move Down. An entry is not edited as text.
7. A row shows the `title` of the entry. With no title, it shows the `feedUrl`, and with no `feedUrl`, the `feedGuid`. The row shows a type word from `medium` when the entry has one, for example "Album" or "Playlist".
8. **＋ Recommend a release or artist** opens the sheet "Recommend music". The sheet has the segments "Search Music Index" and "My Releases". "My Releases" lists the feeds of the collection. The sheet extends the picker sheet of a playlist with a mode for whole feeds. It does not copy it.
9. **Add** writes `feedGuid`, `feedUrl` and `title`. It writes `medium` when Studio knows the medium of the feed. Add keeps the sheet open.
10. A feed is in the list one time. The sheet shows "Recommended" on a feed that the list has. The sheet does not list the open feed.
11. When the user removes the last entry, Studio removes the `podcast:podroll` element. Studio does not write an empty podroll.
12. Review shows the podroll changes with the word of item 13.

### The Word

13. Studio shows "Recommended music" for the podroll. The review label is "Recommended music (podroll)", so that a person who knows the tag finds it. The shared glossary `../musicindex/docs/glossary.md` names the tag "Podroll". The orchestrator changes that row (musicindex ADR 0087).

### A Podroll Entry With No Feed GUID

14. The feed check gives the Warning `podroll_no_guid` for each podroll entry with no `feedGuid`. The title is "Recommended music: entry {n} has no feed GUID". The reason is "Apps cannot find this entry."
15. When the entry has a `feedUrl`, the first repair is **Find the GUID**. The second repair is **Remove the Entry**. With no `feedUrl`, **Remove the Entry** is the only repair.
16. **Find the GUID** looks for the address in the collection first, then in Music Index (`GET /v1/feeds/by-url`). It sets `feedGuid` from the match. With no match, the repair changes nothing and shows "Music Index has no feed at {address}."
17. The Warning does not stop a write. The old link check of ADR 0247 continues to examine the podroll.

## Consequences

- A track can link to its own shop page or support page. A listener app that reads item funding shows it.
- The podroll is visible and editable. Music Index does not keep the podroll yet, so the website and HitIt do not show it (survey "Gaps" item 1).
- The sheet of item 8 has the search of Music Index. A search hit has no medium, so an entry from the search can have no `medium`.

## Checks

Mechanical:

- The view model of the track Credits section gives the menu value from `item.fundings`, and the two changes of item 3 (UI test).
- The picker of item 8 gives an entry with `feed_guid`, `feed_url` and `title`, and `medium` only when it is known (UI test).
- The list helper refuses a second entry with the same `feedGuid`, and the removal of the last entry gives no podroll (UI test).
- The core gives `podroll_no_guid` with the repairs of item 15. The repair sets the GUID from the collection, and from a test Music Index. With no match, it changes nothing (core tests).
- The review word table has "Recommended music (podroll)" for `podroll` (UI test).

Visual, by a person:

- The track Credits section with the two menus, in Light and Dark, at 1280 px and at 390 px.
- The section "Recommended music" and the sheet "Recommend music", in Light and Dark.
- The Warning on the Issues tab with its two buttons.
