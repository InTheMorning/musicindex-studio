> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0318: The Shell And The Editor Pages

- Status: Superseded by ADR 0373
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0311 had three "Changed by" lines, the limit of that decision. The operator choice of 2026-12-05 on the tab row of a narrow feed page (UI finding 125) changes its item 14. Thus the rule applies again to the part of area 5, "Add and release fields", of the [ADR consolidation plan](../../plans/adr-consolidation-plan.md) that ADR 0311 held. This ADR makes no new decision. It restates each live rule of ADR 0311 with each change from ADR 0312, ADR 0313 and ADR 0317. It keeps each item number of ADR 0311, and thus of ADR 0258.
- Supersedes: [ADR 0311](0311-the-shell-and-the-editor-pages.md), The Shell And The Editor Pages. ADR 0311 names the ADR that it superseded, and that ADR is in `docs/archive/adr/`.
- Restates: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 46, with the name of [ADR 0345](../../adr/0345-catalog-and-overview.md) item 112 (item 14). This ADR owns that rule. ADR 0228 has three "Changed by" lines, so a change of item 14 changes this ADR and not ADR 0228.
- Changed by: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 44, 50 and 54, on 2026-12-23. It restates the change of the archived [ADR 0319](0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 5 to 8, on 2026-12-05. Item 14: at narrow width, a release or a playlist has no button "‹ Sections". The first item of the menu **⋯** in the tab row opens the outline page.
- Changed by: [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) items 92 to 94, on 2026-12-23. It restates the change of the archived [ADR 0341](0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 6 to 9, on 2026-12-15. Item 21: the page "Feed settings" has no switch "Lock against import". A feed with `podcast:locked` shows **Remove the Lock**.
- Uses: musicindex ADR 0080 R-SHELL-1, R-NAV-2 and R-LIST-1. musicindex ADR 0028 R-PAGE-1, musicindex ADR 0080 R-SHELL-2 and musicindex ADR 0080 R-NAV-3. [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 33 to 37 and 45 to 60 for the editor pages and the bar. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the model modules.
- Uses: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 40 to 44 (the outline head), [ADR 0372](../../adr/0372-artwork-and-file-fields.md) (the Artwork sheet), [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 16 and 61 to 70 (Settings and the tiers), [ADR 0072](../../adr/0072-add-a-feed-opens-from-releases.md) (Add a feed).
- Uses: [ADR 0212](../../adr/0212-the-add-pages.md) (Add tracks), [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) (the Nostr keys), [ADR 0372](../../adr/0372-artwork-and-file-fields.md) (OP3), [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) (the disc).
- Uses: [ADR 0085](0085-each-artist-and-label-is-a-destination.md) (the earlier publisher destinations), [ADR 0345](../../adr/0345-catalog-and-overview.md) (Overview, the Catalog and Other feeds), [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 22 to 32 (File hosts and the icons).
- Uses: [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) (the credit roles), [ADR 0260](0260-the-welcome-page-and-the-first-steps.md) (the Welcome page), [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) (the audio facts), [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 46 to 52 (the tabs).
- Uses: [ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) (the button **＋ Add**), [ADR 0374](../../adr/0374-interface-components.md) (the word "release" in the texts of a track), [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) (the tab Payments), [ADR 0332](../../adr/0332-people.md) (People).
- Uses: [ADR 0312](0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md) and [ADR 0313](0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md) (the groups of the first tab and of the tab Track), [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) (the narrow bar of a feed).

## Context

ADR 0311 restated ADR 0258 on 2026-12-05. ADR 0312, ADR 0313 and ADR 0317 then changed its items 12, 22, 32, 33 and 38. The operator choice of 2026-12-05 on the tab row changes item 14. That is a fourth change.

This ADR restates ADR 0311 with the three changes, and keeps each item number. Thus each citation of an item of ADR 0311 or ADR 0258 stays correct for this ADR. A subsequent decision changes item 14. This ADR does not change it.

ADR 0312, ADR 0313 and ADR 0317 stay current. Each has rules that this ADR does not restate, for example the groups of the first tab of a release and the menu item "Refresh".

The earlier context stays correct:

- musicindex ADR 0080 changed items 10 to 12. ADR 0223 changed the narrow layout, and ADR 0254 changed the Catalog and the outline. ADR 0345 now holds these rules.
- ADR 0226 and ADR 0228 changed the narrow layout of ADR 0223. This ADR keeps those changes.
- `crates/api/ui/pages.js` owns the current page sequences. Items 31 to 38 keep the recorded start values and do not override that module.
- The archived ADR 0206, ADR 0258 and ADR 0311 keep their earlier context, alternatives and item maps. The Uses lines keep the owners of the other rules.

## Decision

### The Destinations

1. With no feed open, the left panel holds the destinations:
   - The top group holds Overview, then the heading "Catalog" with the tree, then "No artist yet", "No curator yet" and "Other feeds" ([ADR 0345](../../adr/0345-catalog-and-overview.md) items 27, 42 and 44). "No artist yet" shows only when an album has no link to an artist page of the collection, and it holds only albums. "No curator yet" shows only when a playlist has no curator link (ADR 0345 item 59). "Other feeds" shows only when the collection has a feed that is not a release and not a publisher feed (ADR 0345 item 42).
   - The head of Overview has the button **＋ Add** ([ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 1, ADR 0345 item 29). The Add feeds page is a page of Overview ([ADR 0072](../../adr/0072-add-a-feed-opens-from-releases.md) item 5, ADR 0345 item 28).
   - The bottom group holds Inbox, People, File hosts, Settings and Lock Studio, in this sequence ([ADR 0332](../../adr/0332-people.md) item 36, [ADR 0386](../../adr/0386-the-inbox-and-link-requests.md) item 7, [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 16 and 22). On the desktop with the list of collections, the collection row follows Settings ([ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 19 and 21). On a server, the row "Sign Out" follows "Lock Studio" or "Unlock Studio" (ADR 0305 items 17 and 21). The bottom group stays at the bottom of the panel at each height of the window.
   - On a server with a locked vault, "Unlock Studio" is in the place of "Lock Studio". It opens the unlock sheet of [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md).
   - Each fixed destination shows its icon, and no destination row shows a type dot (ADR 0305 items 26 and 30). Overview has the icon of Releases (ADR 0345 item 27).
2. Overview is a page at the full width of the content area. It lists each album and each playlist as a tile, below the headings of ADR 0345 items 32 to 37. A tile shows the art, the title and the release date (ADR 0345 item 38). ADR 0345 item 29 gives the parts of the page. A publisher feed opens from its row in the Catalog, not from Overview (ADR 0345 item 42).
3. Overview has no select menu "Sort", no reversed sequence, no view icons and no letter bar. Below a heading, the newest release date is first, then the releases with no date. The compare uses the instant of the date. Releases with the same instant, or with no date, go A to Z (ADR 0345 item 35). The address of Overview has no query, and an address from an earlier version with `sort`, `reversed` or `view` opens Overview with no error. Overview keeps the filter and the search in the navigation record of the session (ADR 0345 item 40).
4. Overview is the start page. A user with no feed in the collection sees the page "Welcome to Studio" in the place of Overview ([ADR 0260](0260-the-welcome-page-and-the-first-steps.md) item 1, ADR 0345 item 27).
5. No page is a placeholder. The text "Select a feed" does not show.

### The Outline Of An Open Feed

6. While a release or a playlist is open, the left panel shows its outline in place of the Catalog tree. The bottom group stays at the bottom (item 1). The left panel is one panel at each time. A publisher feed has no outline (ADR 0345 item 51).

7. The outline of an album starts with "‹ Catalog" and the head of the feed (ADR 0345 item 51). Then it shows each track by its number and title, and "Add tracks" (ADR 0305 item 38, ADR 0212 item 15). The head opens the first tab of the feed. The outline has no row for the first page (ADR 0305 items 40 to 42). The outline of a playlist holds only its head after "‹ Catalog" (ADR 0305 item 39, ADR 0345 item 51). Payments, credits, files and the settings of a feed are tabs of its page (ADR 0305 item 46, [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) item 1).

8. The first row of the outline is "‹ Catalog". When a publisher page opened the release, the row goes back to that publisher page. With no such page, the row shows the tree again, with the same open rows (ADR 0345 item 51). Operator choice, 2026-12-05: the row goes back to the publisher page that opened the release.

9. Each item of the outline opens one page of the editor. [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 45 and 53 stay.

### Back

10. The editor bar has the back control of musicindex ADR 0080 R-NAV-2 at its leading edge, in each layout (R-NAV-1 item 1). The controls are the icons `‹ ›` on Desktop, and the circular icon button `‹` named "Back" on Touch (musicindex ADR 0080 R-NAV-3).

### Narrow Width

11. At 760 px or less, Studio is one stack (musicindex ADR 0080 R-SHELL-2). It has no menu button and no drawer. musicindex ADR 0070 gives the website the same stack. On each page other than the root page, the bar starts with the back control of item 10, then Forward with a mouse, then the home button, then the title button (R-SHELL-2 item 6). The home button is the musicindex mark, and its accessible name is "Destinations" (R-TITLE-2).

    The back control starts at the content margin. The home button starts after the back control or Forward, with the bar gap (R-TITLE-1 item 2). The title button is the title area.

    The two buttons add the root page as a new history entry after the current entry, with `history.pushState` (R-TITLE-1 item 4). Back on that root page opens the page that the user left, and Forward has no page after the action.

    The root page and a wide window have no home button, and the back control is the first control of the bar. Studio shows no edge indicator.
12. At 760 px or less, the bar of a feed has two rows. The first row has the back control, the home button and the title button. The second row has the draft status, then "Versions" and "Review". "Versions" is a round icon button with the icon `history` (ADR 0317 items 1 and 2). The bar does not show the draft status when the page head shows the same text and the status has no error (ADR 0317 item 5). No other part of the bar is hidden. The trial of [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) item 37 hides more parts while its check box is on.
13. The root page "Studio" shows the destinations of item 1. It has no back control. Overview stays the start page (item 4), and the root page is below it in the stack. People, File hosts and Settings stay at the bottom, in the two layouts (ADR 0305 items 14 and 15). The root page ends with the collection row, then "Lock Studio" or "Unlock Studio", then "Sign Out" on a server (ADR 0242 item 3). The root page has the color of the left panel, and its bar has the color of the other bars.

14. At narrow width, a tap on a release or a feed opens its feed page (ADR 0223 item 8). The button "‹ Sections" is at the left of the select menu of the tabs. It opens the outline page (ADR 0228 items 11 and 12, ADR 0345 item 112).

    The stack is Overview, the feed page, the outline page and a part. Back goes one level down in that stack. The outline page has the color of the left panel. A publisher feed keeps the tree page and has no outline (ADR 0345 items 51 and 54).

### Payments

15. The page Payments is at most 560 px wide (ADR 0306 item 2). A share segment and a percentage show a tooltip immediately, with the name, the percentage and the raw share (musicindex ADR 0080 R-VALUE-1 item 3).

### The MSP 2.0 Fields In The Core

16. The core models these elements: `itunes:explicit` of the channel and of each item, `itunes:owner` with `itunes:name` and `itunes:email`, `itunes:keywords`, `managingEditor`, `webMaster`, and `podcast:season` with its `name`. A read and a write with no edit give the same bytes.
17. Each new element takes its hosted position ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)).
18. Studio writes no field that the user did not set. A feed with no `itunes:explicit` gets none from Studio. A new track gets no `podcast:season`.
19. A switch keeps the form of the feed. The UI sends `true` or `false`. At the draft save, the core compares the sent value with the draft value. It does the same for the GUIDs and the track numbers. When the draft has `yes` or `no`, the core writes `yes` or `no`, with the same capital letter. In each other condition, the core writes `true` or `false`, as Apple specifies.
20. Studio keeps a text value as the user types it, with no space at its ends ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)). Studio does not refuse a `managingEditor`, a `webMaster` or an owner email that is not an email address.

### The Channel Fields

21. The album page, the playlist page and the publisher page get these fields, as [ADR 0063](0063-one-switch-hides-a-feed-from-apps.md) item 3 does for its switch:
    - "Explicit": one switch for `itunes:explicit`.
    - "Owner": the owner name and the owner email.
    - "Keywords": one text field.
    - "Lock against import": one switch for `podcast:locked`, and the owner email of the lock.
    - "Managing editor" and "Webmaster": one text field each.
22. "Explicit" is the last field of the first section of the page. On a release, it is the last field of the group "This release" (ADR 0312 item 1, ADR 0313 item 4). Apple requires this tag. "Hide from apps" is the first row of the section "Feed" on each feed page. On a release, "Nostr profile" comes before it (ADR 0313 items 1 and 2). The other fields of item 21 are on the page "Feed settings", with "Language" (item 34). The Settings tab of the feed opens that page (ADR 0305 items 46 and 51). The user does not change these fields in each visit ([ADR 0028](0028-summary-lines-and-one-open-entry.md)). The page "Feed settings" of an album also has the switch "OP3 statistics" ([ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 60).

### The Track Fields

23. The track page gets these fields:
    - "Explicit": one switch for the item `itunes:explicit`.
    - "Credits": a selection between "Use the release credits" and "Credits for this track" ([ADR 0374](../../adr/0374-interface-components.md) item 70). The second selection shows the People control of the album. When the user selects it, the list starts with a copy of the album credits, because the item list replaces the channel list.

      The copy keeps the Nostr key of each person ([ADR 0378](../../adr/0378-credits-and-nostr-keys.md) item 6).

      A change back to "Use the release credits" removes each item `podcast:person`, after a confirmation. The role of a credit is a select menu from the role list, then "Other role…" ([ADR 0378](../../adr/0378-credits-and-nostr-keys.md) item 15).
    - "Lyrics": a list of `podcast:transcript` entries. Each entry has the address, the type, the language and a "Captions" check box for `rel="captions"`. The address field uses the file picker ([ADR 0372](../../adr/0372-artwork-and-file-fields.md)).
    - "Season": a number field and a name field, in the "Identity" row. They show as the experimental entry "Disc", with the fields "Disc number" and "Disc name". The fields write `podcast:season` and its `name` ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) items 18 to 21).
24. The file picker gets a third kind of file: a lyrics file. The extensions are `.srt`, `.vtt`, `.txt`, `.json` and `.html`. The three sources of ADR 0062 item 2 and the drop of ADR 0062 item 20 accept this kind in the lyrics field. An upload of a lyrics file goes to the release folder, as an image does. This extends ADR 0062 items 1 and 3.

### More Artwork

25. The album and each track have a list of `podcast:image` entries. Each entry has the address, the description for accessibility (`alt`), the `purpose` tokens and the dimensions. The address field uses the file picker. The list is in the Artwork sheet of the item, not on its page ([ADR 0372](../../adr/0372-artwork-and-file-fields.md) items 11 and 14).
26. When the user selects an image, Studio reads its width, its height and its type from the file. Studio gives the ratio, and selects a near ratio from a list, such as `16/9`. The user can change each value.
27. The `purpose` field offers the tokens of the specification as check boxes: `artwork`, `social`, `canvas`, `banner`, `publisher`, `circular` and `poster`. Studio keeps each other token of the feed.

### Not In This Decision

28. `itunes:category`: deferred by the operator on 2026-10-27.
29. The fields of a live item.

### The Principle Of A Page

30. A page shows the fields that identify the item first, then the content of the item, then its money and its credits. The settings that the user sets one time come next. The technical facts are last. The tiers of ADR 0305 item 61 apply this principle to each section.

### The Start Values Of The Page Sequences

31. The start values of the album page were these sections in this sequence. ADR 0305 item 51, with the text of ADR 0306 item 1, changes them: the first page has no row for Payments, Credits or Settings, and it keeps the Feed facts. `pages.js` owns the current sequence (item 40).
    1. "Album": Title, Artist, Artwork, Description, Website, Hide from apps, Explicit. "Artwork" is the row of ADR 0070 item 9.
    2. "Tracks": each track, then "Add tracks" (ADR 0212 item 15).
    3. "Album details": the rows Value routes, then Credits and links.
    4. "Artists and labels".
    5. "Feed": the rows Feed settings, then Feed facts.
32. "Explicit" is the last field of the first section, and "Hide from apps" is in the section "Feed" (item 22).
33. On the playlist page and the publisher page, the first section has the field sequence of the "Album" section of item 31, with no "Hide from apps" (item 22). "Nostr profile" stays in the first section (ADR 0313 item 3). The second field has the name "Author" or "Name".
34. "Language" is on the page "Feed settings", not on the first page. This applies to the album, the playlist and the publisher feed.
35. The start values of the publisher page were the first section, "Releases", "Role", then a section with the rows Feed settings and Feed facts.
36. The start values of the playlist page were the first section, then a section with the rows Feed settings and Feed facts. Its tracks stay on their own tab ([ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) item 4, ADR 0305 item 46).
37. The start values of the page "Feed settings" were these sections in this sequence: "Language", "Keywords", "Owner", "Lock against import", "Editors".
38. The start values of the track page were these sections in this sequence:
    1. "Track": Title, the audio file with its duration and its alternative enclosures, Artwork, Description.
    2. "Credits".
    3. "Lyrics".
    4. The payments of the track (ADR 0305 item 53).
    5. "More": Publication date, Explicit, Identity.

    UI finding 111 (operator choice of 2026-12-05, [UI findings](../../reviews/2026-11-23-ui-findings.md)) moved "Publication date" to the section "Track". The tab Track now has the groups "This track" (Title, Artwork, Description, Publication date) and "Files" (the audio file, then the music video) (ADR 0313 items 6 to 8). `pages.js` owns the current sequence (item 40).
39. The duration is in "Properties" of the audio file. It is text until the user selects "Advanced", and then the user can change it ([ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) items 8, 9 and 11). The publication date keeps the hint of [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) item 54.

### The Module And The Check

40. `crates/api/ui/pages.js` gives the sections of each page, in their sequence, each with its tier. Each page shows its sections from that list. The module owns the sequence, and the tier test of ADR 0305 item 66 is the guard (ADR 0305 items 65 and 69).
41. The outline keeps the sequence of item 7 and musicindex ADR 0028 R-PAGE-1. A page sequence does not change the outline.

## Consequences

- The Catalog tree shows the publisher feeds. An open release or playlist shows its outline (ADR 0345 item 51).
- The draft status, "Versions" and "Review" stay in the editor bar (ADR 0305 items 33 to 36). At narrow width, "Versions" is an icon (item 12).
- An MSP 2.0 user can change each field that MSP 2.0 edits. The categories are the only field that stays with no control.
- A feed with no `itunes:explicit` stays with no tag until the user sets the switch. Apple requires the tag, but Studio does not add it without the user.
- The page code reads its sections and fields from the model module (ADR 0042).
- ADR 0345 item 30 gives the search of Overview, which replaces the release search of ADR 0223 items 5 and 6.
- The code and the tests cite this ADR with the item numbers of ADR 0258 and ADR 0311.

## Non-Goals

- `itunes:category` (item 28).
- The fields of a live item (item 29).

## Invariants

Situational, until a decision replaces this layout:

- The left panel holds the Catalog, or the outline of an open release or playlist. The bottom group always shows at its bottom. On a server with a locked vault, "Unlock Studio" is in the place of "Lock Studio". At 760 px or less, the root page and the outline page hold the same content.
- Studio writes no field that the user did not set.
- A switch keeps the form of the value in the feed.

Durable:

- The sections of each page show in the sequence of the model module, and their tiers do not go down (ADR 0305 item 70).

## How This Decision Is Checked

Mechanical. This ADR adds no test. The requirements below are the check lines of ADR 0311. `pages.test.mjs` examines the changes of items 22, 32, 33 and 38 (ADR 0312 and ADR 0313). `feed-buttons.test.mjs` examines the change of item 12 (ADR 0317). After each requirement, this section names the current test that examines it. The list "Requirements With No Test" names each part that no test examines.

- The model modules of ADR 0042, with the Node tests in `crates/api/ui-tests/`:
  - With no feed open, the model of the left panel gives the destinations of item 1, and no text "Select a feed". `shell.test.mjs` "with no open feed, the left panel gives Overview at the top" examines Overview as the first row, the bottom group and the text. "the panel gives Overview, the tree, then "No artist yet"" examines the top group. "ADR 0241 items 1 and 8 and ADR 0242 items 1, 3 and 6" examines the footer rows. "Unlock Studio takes the place of Lock Studio" examines the locked vault. `destinations.test.mjs` examines the icon of each fixed destination, and that no destination row has a type dot.
  - With a feed open, the outline model gives its items in the sequence of item 7. `shell.test.mjs` "an open album gives the outline of ADR 0239 item 1", "a playlist has only its head and the row Catalog in the outline" and "a feed that the editor does not open gives no page, and a publisher feed has no outline" examine items 6 and 7.
  - The target of the row "Catalog" (item 8). `shell.test.mjs` "a release opened from a page goes back to that page with the row "Catalog"" examines it: when a publisher page opened the release, the target is the page of that publisher feed. With no such page, the row has no target, and the tree shows again.
  - The Overview model gives the tiles below a heading in the sequence of item 3, and it gives no sort, no letters and no view. `shell.test.mjs` "ADR 0264 item 4: tiles sort by newest date, then no date, then A to Z" examines only the sequence of the tiles of Overview. "a list page gives the sequence of Overview" examines the same sequence on `releasesList`, the model of a list page. It also examines that `releasesList` gives no sort, no letters and no view. "ADR 0263 item 8: an old Releases view and an old address open Overview" examines the address from an earlier version.
  - The navigation model disables Forward when no subsequent page exists (musicindex ADR 0080 R-NAV-2 item 4). `shell.test.mjs` "Forward is false when no entry follows, and Back is false at the start" examines it.
  - At narrow width, the navigation model gives the sequence of item 14, and the root page below Overview (item 13). `shell.test.mjs` "the narrow stack gives the root page below each view" and `narrow-root.test.mjs` "the narrow stack of an outline is root, Overview, feed, outline" examine it. `narrow-root.test.mjs` "ADR 0228 item 11: the button "‹ Sections"" examines the position of the button of item 14.
  - The tier test of ADR 0305 item 66 examines each page of `pages.js`. `pages.test.mjs` does this. It also examines that `ChannelFields` has no field "Language" (item 34), and that the date of a track is on the tab Track (UI finding 111, item 38).
  - The model module of the credits selection, the `purpose` tokens and the near ratio. `credits.test.mjs` examines `withTrackCredits`, `withAlbumCredits` and the Nostr key of each person. `artwork.test.mjs` examines the `purpose` tokens and the near ratio. `explicit.test.mjs` examines the explicit value. `picker.test.mjs` examines the drop of a lyrics file on a lyrics field.
- The core tests:
  - Each feed gives the same bytes after a read and a write with no edit. `crates/core/tests/corpus.rs` examines it.
  - A test for each new element of item 16: an edit changes only that element, and a new element takes its hosted position. `crates/core/tests/edits.rs` examines the read and the change of each new element. "a_new_element_with_no_hosted_file_goes_before_the_first_item_or_to_the_item_end" examines each new element with no hosted file. "a_new_explicit_takes_the_position_of_the_hosted_file" examines the hosted position of the channel `itunes:explicit` only.
  - A test saves a sent `true` over a draft `no`, and over a draft `false`. The draft then holds `yes` and `true`. A sent `false` over a draft `Yes` gives `No`. `crates/core/tests/pipeline.rs` examines it, and it examines the explicit value of an item with the same rules.
  - A test gives the kind of each lyrics extension, in lower case and in upper case. `crates/core/src/media.rs` examines it.
  - A test sets "Credits for this track", then sets "Use the release credits" again. The item has no `podcast:person`. No test does these two steps in sequence. `credits.test.mjs` examines that `withAlbumCredits` gives an empty list. `crates/api/src/tests.rs` "an_empty_persons_list_of_a_track_removes_its_persons_and_keeps_the_channel_persons" saves an empty list over a track with persons from the source feed.
  - A test keeps an unknown `purpose` token after an edit of the image. `crates/api/src/tests.rs` "a_change_of_the_alt_of_an_image_with_an_unknown_purpose_token_changes_only_the_alt" examines it. It is an API test, not a core test.
- The API tests in `crates/api/src/tests.rs`:
  - No UI file has the text "Select a feed" (item 5).
  - The release picker and the host picker list only the lyrics files for a lyrics field (item 24).

### Requirements With No Test

- Item 8: the Catalog link keeps the same open rows. `app.js` keeps them in a Preact `useState` value, and the Node tests do not read that value.
- Item 3: no test examines that the Overview model gives no sort, no letters and no view. The test of that rule examines `releasesList` only.
- Item 3: no test examines the compare by the instant of the date, or A to Z for releases with the same instant. No test examines that the navigation record keeps the filter and the search of Overview.
- Item 17: the hosted position of each new element other than the channel `itunes:explicit`.
- Item 23: the change to "Credits for this track" and back to "Use the release credits", as one sequence.

Visual: no new visual check. The archived ADR 0039, ADR 0064 and ADR 0068 keep their visual checks.

## Item Map

| Superseded item | New item | Source of the change |
| --- | --- | --- |
| ADR 0311 items 1 to 11 | 1 to 11 | None. |
| ADR 0311 item 12 | 12 | ADR 0317 items 1, 2 and 5: the icon of "Versions" and the draft status at narrow width. |
| ADR 0311 item 13 | 13 | None. |
| ADR 0311 item 14 | 14 | None. This ADR also restates ADR 0228 items 11 and 12. A subsequent decision changes item 14. |
| ADR 0311 items 15 to 21 | 15 to 21 | None. |
| ADR 0311 item 22 | 22 | ADR 0312 item 1 and ADR 0313 items 1, 2 and 4: "Explicit" is last in the first section, and "Hide from apps" is in the section "Feed". |
| ADR 0311 items 23 to 31 | 23 to 31 | None. |
| ADR 0311 items 32 and 33 | 32 and 33 | ADR 0313 items 1 to 4. |
| ADR 0311 items 34 to 37 | 34 to 37 | None. |
| ADR 0311 item 38 | 38 | ADR 0313 items 6 to 8: the groups of the tab Track. The start values do not change. |
| ADR 0311 items 39 to 41 | 39 to 41 | None. |

The item map of the archived ADR 0311 gives the map from ADR 0258.
