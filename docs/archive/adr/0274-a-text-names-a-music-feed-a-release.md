> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0274: A Text Names A Music Feed A Release

- Status: Superseded by ADR 0374
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29 by the operator: "release" in each text, and the kind (album, EP or single) is a property of the release.
- Technical choices: the main session selected the words of items 4 to 8. The operator did not receive them as a question.
- Bar: crosses modules (the person pages, the track editor, the confirmations, the Artwork sheet, the import of files and the Welcome page), and an agent can make the opposite choice by mistake. Without this record, an agent can write "album" or the kind of the feed in a new text.
- Changes: [ADR 0070](0070-a-cover-opens-the-artwork-sheet.md) item 6, [ADR 0258](0258-the-shell-and-the-editor-pages.md) item 23, [ADR 0260](0260-the-welcome-page-and-the-first-steps.md) items 2 and 8, [ADR 0268](../../adr/0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 1 to 3, [ADR 0270](0270-people.md) item 60, [ADR 0272](../../adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) item 10 and [ADR 0273](0273-feed-check-and-issues.md) item 62.
- Uses: musicindex ADR 0080 R-WORD-1 items 1 and 2, and `../musicindex/docs/glossary.md`.

## Context

- The page of a person showed **Open the Album** for a feed that the Check sheet calls "Single". `releaseWord` gave "album" for each music feed.
- The track page, its confirmations and the Artwork sheet said "album" for each music feed: "Use the album credits", "Uses the album cover" and "This track uses the album recipients".
- The Welcome page said "Add your first album" and "Your albums go on it". The first release of an artist can be a single or an EP.
- musicindex ADR 0080 R-WORD-1 item 1 gives the type label of one music feed: "Album", "EP" or "Single". Item 2 makes "Release" the name of the group.
- A first correction put the kind of the feed in each text, for example "Use the single credits". The operator prefers one word in each text. The kind is a property of the release, not its name.

## Decision

1. Each text names a music feed "release", and more than one music feed "releases". This includes sentences, hints, buttons, menu options and confirmations.
2. The texts of a track and of a live show use "release" where the old text used "album": "Uses the release cover", **Use the Release Cover**, "Use the release credits", "Use the release support links", "This track uses the release credits.", "This track uses the release support links.", "This track uses the release recipients.", "These recipients replace the release recipients for this track only." and **Use the Release Recipients**. The confirmations to remove the credits, the support links and the recipients of a track end with "of the release".
3. The kind shows only as a property of the release: the type label above the title, the line below the title in the Catalog, the menu "Kind" and the type part of a summary line, for example "Single · 2 credits differ". The type label comes from `kind_shown` through `feedKind` (R-WORD-1 item 1). "Release" is not a type label. A music feed with no kept kind and no known track count has no type label (R-WORD-1 items 2 and 7).
4. The page of a person says **Open the Release**, "In the release" and "Credited as vocalist on the release". The row "Credits" of the tab Profile says "the release" for one feed with a channel credit, and "N releases" for more than one.
5. The import of files says **Cover image** in the menu "Use for", and **＋ Add the Cover Image** when the user selects only a cover. "Cover image" is the first term of its glossary row.
6. The menu "Type of this feed" says "Release (music)".
7. The Welcome page and the first steps use "release": "Your releases go on it.", "Find your artist or releases, and bring them into Studio.", "Their releases go on it.", "Add your first release" and "makes the release page".
8. The where line of a person names the channel of a music feed "Release", for example "Paid on the release and 12 tracks".

## Alternatives Considered

- The kind of the feed in each text, for example "Use the single credits". This was the first version of this record. Not selected by the operator: one word in each text is easier to learn, and the type label above the title already gives the kind.
- "Album" in each text. Not selected: it is incorrect for an EP and for a single.

## Consequences

- An agent that writes a new text uses "release", and does not read the kind of the feed for it.
- The names of code, routes and pages keep "album", for example the page `album` of `pages.js`, `AlbumPage` and the value `album` of the menu "Use for".

## Non-Goals

- The note of a feed that Studio does not edit keeps "Studio edits albums, playlists, and artist and label feeds" ([ADR 0345](../../adr/0345-catalog-and-overview.md) item 64). A change of this text needs a subsequent decision that changes ADR 0345 item 64. This point is open.
- The "album title" of a feed and the glossary rows do not change.

## Acceptance Criteria

Mechanical:

- A Node test: `releaseWord` gives "release" for a single, and `openLabel` gives **Open the Release** (item 4).
- A Node test: `checkSummary` gives "Single · 2 credits differ" (item 3).
- A Node test: `profileRows` gives "the release" for one feed and "2 releases" for two feeds with a channel credit (item 4).
- A Node test: `artworkSummary` of a track gives "Uses the release cover" (item 2).
- A Node test: the three confirmations of item 2 end with "of the release".
- A Node test: the Welcome texts of item 7.
- A Node test: `whereSummary` gives "Paid on the release and 2 tracks" (item 8).

Visual, by the main session:

- The track page of a single, at 1280 px and 390 px, in Light and Dark. The Credits menu, the Support links menu, the Value routes hint and the Artwork row say "release". The type label above the title says "Single".
- The page of a person with a credit on a single shows **Open the Release** and "on the release".
