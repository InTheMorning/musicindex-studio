# ADR 0274: A Text Names The Kind Of Its Release

- Status: Accepted
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29 by the operator, who asked for the correction of the album, single and release texts.
- Technical choices: the main session selected the words of items 3 to 6. The operator did not receive them as a question.
- Bar: crosses modules (the person pages, the track editor, the confirmations and the Welcome page), and an agent can make the opposite choice by mistake. Without this record, an agent can write "album" in a new text for a track of a single.
- Changes: [ADR 0070](0070-a-cover-opens-the-artwork-sheet.md) item 6, [ADR 0258](0258-the-shell-and-the-editor-pages.md) item 23, [ADR 0260](0260-the-welcome-page-and-the-first-steps.md) items 2 and 8, [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 1 to 3 and [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) item 10.
- Uses: musicindex ADR 0080 R-WORD-1 items 1 and 2, and `../musicindex/docs/glossary.md`.

## Context

- The page of a person showed **Open the Album** for a feed that the Check sheet calls "Single". `releaseWord` gave "album" for each music feed.
- The track page, its confirmations and the Artwork sheet said "album" for each music feed: "Use the album credits", "Uses the album cover" and "This track uses the album recipients".
- The Welcome page said "Add your first album" and "Your albums go on it". The first release of an artist can be a single or an EP.
- musicindex ADR 0080 R-WORD-1 item 1 gives the type label of one music feed: "Album", "EP" or "Single". Item 2 makes "Release" the name of the group.

## Decision

1. A text about one music feed uses the word of its kind: "album", "EP" or "single". The word comes from `kind_shown` through `feedKind` (R-WORD-1 item 1). A feed with no known kind is an album. `releaseKindWord` in `crates/api/ui/shell.js` gives the word.
2. A text about the group, or about more than one music feed, uses "release" or "releases" (R-WORD-1 item 2).
3. The track page and the Artwork sheet put the word of the feed in each text that said "album": "Uses the {kind} cover", **Use the {Kind} Cover**, "Use the {kind} credits", "Use the {kind} support links", "This track uses the {kind} credits.", "This track uses the {kind} support links.", "This track uses the {kind} recipients." and "These recipients replace the {kind} recipients for this track only." A live show uses the same texts with "show" for "track".
4. The confirmations to remove the credits, the support links and the recipients of a track end with "the credits of the {kind}", "the support links of the {kind}" and "the recipients of the {kind}".
5. The page of a person uses the word of each feed: **Open the Single**, "In the EP", "Single · 2 credits differ" and "Credited as vocalist on the single". The row "Credits" of the tab Profile gives "the {kind}" for one feed with a channel credit, and "N releases" for more than one.
6. The Welcome page and the first steps use "release": "Your releases go on it.", "Find your artist or releases, and bring them into Studio.", "Their releases go on it.", "Add your first release" and "makes the release page".

## Alternatives Considered

- "Release" in each text of the track page. Not selected: R-WORD-1 item 1 gives the kind for one feed, and the user knows the kind of the feed that is open.
- "Add your first album" with the kind of the first release. Not selected: the release does not exist yet, so it has no kind.

## Consequences

- An EP or a single shows its own word on each page of the editor and of a person.
- The names of code, routes and pages keep "album", for example the page `album` of `pages.js` and `AlbumPage`.

## Non-Goals

- The note of a feed that Studio does not edit keeps "Studio edits albums, playlists, and artist and label feeds" ([ADR 0090](0090-studio-names-the-feeds-that-it-does-not-edit.md) item 1). ADR 0090 has three "Changed by" lines, so a change needs its consolidation first. This point is open.
- The glossary term "Album art" and the "album title" of a feed do not change.

## Acceptance Criteria

Mechanical:

- A Node test: `releaseKindWord` gives "album", "EP", "single", "release", and "album" for no kind (item 1).
- A Node test: `openLabel` gives **Open the Single** and **Open the EP**. `checkSummary` gives "Single · 2 credits differ" (item 5).
- A Node test: `profileRows` gives "the single" for one feed and "2 releases" for two feeds with a channel credit (item 5).
- A Node test: `artworkSummary` of a track gives "Uses the single cover" with the word "single" (item 3).
- A Node test: the three confirmations of item 4 end with the word that the caller gives.
- A Node test: the Welcome texts of item 6.

Visual, by the main session:

- The track page of a single, at 1280 px and 390 px, in Light and Dark. The Credits menu, the Support links menu, the Value routes hint and the Artwork row show "single".
- The page of a person with a credit on a single shows **Open the Single** and "on the single".
