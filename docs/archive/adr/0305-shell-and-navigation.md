> Archived: superseded by [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) on 2026-12-23. ADR 0376 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0305: Shell And Navigation

- Status: Superseded by ADR 0376
- Date: 2026-12-04
- Owner: operator
- Accepted: 2026-12-04. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0277 had three "Changed by" lines, the limit of that decision, and findings 88 and 90 of the [UI findings](../../reviews/2026-11-23-ui-findings.md) change its item 46. Thus the rule applies to area 11, "Shell and navigation", again. This ADR makes no new decision. It restates each live rule of ADR 0277, with each change from ADR 0280, ADR 0281, ADR 0294 and ADR 0301, and it keeps each item number of ADR 0277.
- Operator choice (restated from ADR 0277): 2026-11-29, for finding 20 of the [UI findings](../../reviews/2026-11-23-ui-findings.md). The person tab "Feeds" has the label "Credits", because the row "Credits" of Profile opens it (item 93). The tab ID stays `feeds`.
- Supersedes: [ADR 0277](0277-shell-and-navigation.md), Shell And Navigation. ADR 0277 names the eleven ADRs that it superseded, and each of them is in `docs/archive/adr/`.
- Changed by: [ADR 0306](../../adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 1 to 9, on 2026-12-04. Item 46: the tab "Value Routes" is "Payments". Item 51: the first page has no row for Payments, Credits or Settings.
- Changed by: [ADR 0335](../../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md), on 2026-12-12. Item 93: the tab **Credits** starts with the section "Person feed", and then "New credits to add" when it has a row.
- Changed by: [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) items 11 and 12, on 2026-12-23. It restates the change of the archived [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 13, on 2026-12-21. It restates the change of the archived [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 13 of 2026-12-13. Items 105 and 108: each save of the desktop app shows the notice with **Show in Folder**, and the route of **Show in Folder** accepts each saved path.
- Revised: 2026-12-12, through the orchestrator session, with the operator choice of task 321 (UI finding 163). Item 105 adds the save route and **Show in Folder**. Item 108: **Export People** of the app opens the save sheet and shows a notice.
- Changes: [ADR 0002](0002-rust-core-json-api-browser-ui.md) item 4, the form of the Tauri shell. The desktop shell is a Tauri window on the local API (items 103 to 131).
- Changes: [ADR 0010](0010-studio-uses-the-afterglow-direction.md) item 1, for the editor page. The editor page of a feed has a compact header, not the detail hero (item 54).
- Changes: [ADR 0216](0216-the-linux-packages-of-the-desktop-app.md) item 1 and its consequence on the binary name. The installed program is `musicindex-studio-desktop` (items 101 and 102).
- Uses: [ADR 0318](../../adr/0318-the-shell-and-the-editor-pages.md) for the destinations, the narrow stack, the bar of a narrow window and the start values of the page sequences. [ADR 0345](../../adr/0345-catalog-and-overview.md) item 51 for "‹ Catalog". [ADR 0345](../../adr/0345-catalog-and-overview.md) items 27, 28 and 42 for Overview and the panel sequence.
- Uses: [ADR 0332](../../adr/0332-people.md) items 36 and 44 for the bottom group and the sections of a person. [ADR 0272](../../adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 10 and 11 for the tab Profile. [ADR 0242](0242-the-collection-row-of-the-footer-opens-switch-collection.md) for the collection row and its sheet.
- Uses: [ADR 0157](../../adr/0157-the-page-tabs-are-a-segmented-control.md) items 1 and 2 and [ADR 0197](../../adr/0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) for the look of the tabs and the field rows. [ADR 0388](../../adr/0388-feed-check.md) item 19 for the tab sequences. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 2, 3, 22 for Undo and Redo. [ADR 0345](../../adr/0345-catalog-and-overview.md) item 96 for the bar of a change set.
- Uses: [ADR 0364](../../adr/0364-connected-apps-and-grants.md) items 12 to 16 and 57 for the `/app/v1/` routes. [ADR 0384](../../adr/0384-library-and-file-operations.md) item 55 for the folder dialog. [ADR 0385](../../adr/0385-collections-and-account-transfer.md) for the collections of the desktop app.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0364](../../adr/0364-connected-apps-and-grants.md), [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md), [ADR 0372](../../adr/0372-artwork-and-file-fields.md), [ADR 0116](../../adr/0116-the-page-of-a-person-has-save-and-discard.md) items 8 and 10, and [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) item 15.
- Uses: musicindex ADR 0022 (the shared Lucide icons), musicindex ADR 0032 R-DOT-1 (the type dot) and musicindex ADR 0059 R-SET-1 to R-SET-5 (the layout of Settings).
- Uses: musicindex ADR 0068 R-ICON-1 (the icon size), musicindex ADR 0080 (the shared shell) and musicindex ADR 0085 R-CASE-1 (title case on a button).
- Restates: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 36, 39 and 41 and [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 39 and 40 in item 80. [ADR 0281](../../adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 2, 6, 17 and 18 in items 49, 52, 93 and 94. [ADR 0294](../../adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) item 1 in item 93. These ADRs stay current for their other items.
- Source: the [Tauri desktop shell research](../../research/2026-11-03-tauri-desktop-shell-research.md), the [human check of rc.27](../../reviews/2026-11-19-rc27-human-check.md) and the [findings of local use](../../reviews/2026-11-06-local-use-findings.md).

## Context

ADR 0277 restated eleven ADRs of this area on 2026-11-29. ADR 0280, ADR 0281 and ADR 0301 then changed its items 49, 52, 80, 93 and 94, and ADR 0294 changed the Profile rows that item 93 lists. Findings 88 and 90 change item 46, which would be a fourth change. This ADR restates ADR 0277 with these changes, and keeps each item number, so that each citation of an item of ADR 0277 stays correct for this ADR. The text below about the eleven ADRs is the context of ADR 0277.

Eleven ADRs gave the access to the local API, the shell of Studio, the editor bar, the outline and the tabs. They also gave the background levels, the tiers of a page, Settings, the file hosts, the person tabs and the desktop app. Subsequent ADRs changed most of them. ADR 0226 had three "Changed by" lines. The operator wants to change a person tab, and that change needs a fourth line. The global decision of 2026-11-14 permits three.

This ADR restates each live rule of the eleven ADRs in one place, with each change from a subsequent ADR. The item map gives the new item of each old item. The eleven ADRs move to `docs/archive/adr/`.

ADR 0258 has its first area in "Add and release fields". Thus this ADR cites ADR 0258 and does not restate it. ADR 0226 has its first area in this area, so this ADR restates its person tabs.

ADR 0226 changed ADR 0223 items 7 and 10. ADR 0223 already has three "Changed by" lines. Thus this ADR has no "Changes" line for ADR 0223. The "Changed by" line of ADR 0223 names the archived ADR 0226, and items 14, 15 and 97 to 100 of this ADR restate that change.

ADR 0029 item 16 puts each label of a sheet above its field at 760 px or less. ADR 0197 items 6 and 8 are subsequent. They put the label of each field row by the width of its group, and the styles follow them (`@container (min-width: 560px)` in `crates/api/ui/styles.css`). Thus item 59 keeps only the sheet part of ADR 0029 item 16, and the position of a label follows ADR 0197.

## Decision

### Access To The Local API

Items 1 to 13 apply to the local mode. The server shell uses sign-in sessions ([ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md)).

1. In local mode, the API listens only on a loopback address.
2. At each start, the API makes a random access token of 32 bytes.
3. The API gives the UI address with the token in the URL fragment. The browser does not send a fragment to a server or in a `Referer` header.
4. The UI keeps the token in session storage. It sends the token in an `Authorization: Bearer` header with each API request.
5. The API refuses each `/api/` request without the correct token, with status 401.
6. The API refuses each request with a `Host` header that is not `127.0.0.1`, `localhost` or `[::1]` with the port of the API, with status 403. This stops DNS rebinding.
7. The API accepts a request body only as `application/json`. Only one route accepts a different body. `PUT /api/v1/uploads/{upload}/parts/{n}` takes the bytes of the part (ADR 0059). That route also needs the token.
8. The API sends no CORS headers.
9. The UI files themselves need no token. They contain no secret.
10. Two kinds of route are not `/api/` routes, and the token of item 2 does not open them:
    - The audio route `/media/audio` accepts a media ticket in its query. The UI gets a ticket from an `/api/` route, with the token (ADR 0062 item 29). A media element cannot send a header.
    - The `/app/v1/` routes accept only the signed event of a connected app (ADR 0364 items 12 to 16).
11. No `/api/` route answers in local mode without the token.
12. No `/api/` route accepts the credential of a connected app or a media ticket.
13. No route answers a request with a `Host` that is not a loopback name.

### The Left Panel And The Root Page

14. On the root page of a narrow window, Overview comes first (ADR 0345 item 27). Then come the heading "Catalog" with the tree, "No artist yet", "No curator yet" and "Other feeds" (ADR 0345 item 42). Then come People, File hosts and Settings. The root page ends with the collection row, then "Lock Studio" or "Unlock Studio", then "Sign Out" on a server (ADR 0242 item 3).
15. The wide left panel has the same sequence as item 14.
16. "Settings" is a destination of the bottom group of the left panel, after File hosts. ADR 0332 item 36 gives the sequence of the group. The bottom group stays at its position while the outline shows (ADR 0318 item 6). At 760 px or less, the root page shows Settings at the same position.
17. On a server, the footer of the left panel has the row "Sign Out" after "Lock Studio" or "Unlock Studio". The row has the Lucide icon `user` of musicindex-assets. The shared set has no `log-out` icon, and this ADR adds no shared icon.
18. "Sign Out" calls the route `POST /auth/v1/signout`, as the button of Settings does. Then Studio shows the sign-in page. The button of Settings, tab Account, stays.
19. The collection row of ADR 0242 item 1 opens the sheet "Switch Collection" (ADR 0242 item 2). The sheet has one row for each collection, in the sequence of Settings. The open collection has the text "Open now" and no button. Each other collection has the button **Open**. The footer of the sheet has the link "Manage Collections…" and **Cancel** (ADR 0242 item 4).
20. **Open** does "Open" of ADR 0149 item 14: the rules of a write that runs, the restart on that collection, and the locked vault of that collection.
21. A desktop has no "Sign Out". A server has no collection row (ADR 0242 item 6).

### File Hosts And The Icons

22. The destination for the connectors has the name "File hosts".
23. Each UI text that names a connector uses "file host", for example "Add a file host first" and "the file host of this feed". The word "host" alone in a UI text is the role `host` only.
24. The page title, the bar title and the bottom row show "File hosts".
25. The code names `connector` and `host`, the routes and the API fields do not change.
26. Each fixed destination of the left panel and of the root page shows an icon before its label:

    | Destination | Lucide icon |
    | --- | --- |
    | Overview | `library` |
    | People | `users` |
    | File hosts | `hard-drive` |
    | Settings | `settings` |
    | Lock Studio | `lock` |
    | Unlock Studio | `lock-open` |

    ADR 0345 item 27 gives Overview the icon of Releases. ADR 0332 item 36 gives People the icon `users`. Item 17 gives the icon of "Sign Out". ADR 0242 item 1 gives the icons of the collection row.
27. A row of a publisher feed shows its art, not an icon ([ADR 0345](../../adr/0345-catalog-and-overview.md)).
28. Studio draws each icon inline, with the path of its Lucide icon and `currentColor`. The icon has the line height of the row text (musicindex ADR 0068 R-ICON-1 item 1) and a stroke of 2 (item 3). The icon has `aria-hidden="true"`, and the label gives the accessible name.
29. The icon of the current destination has the accent color. Its label keeps the text color, because accent text on the gloss fill has less than 4.5:1. The icon of each other destination has the color of its label.
30. No destination row shows a type dot.
31. `lock-open` comes into `musicindex-assets/icons/lucide/` in a commit of that repository, before the Studio commit that uses it (musicindex ADR 0022).
32. The label of a destination is not a role heading of `shell.js`.

### The Editor Bar

33. The bar at the top of the editor stays in view when the page scrolls. It shows the draft status, a "Versions" button and a "Review" button at all times. **Undo** and **Redo** are at the left of the draft status (ADR 0227 item 2). While a change set is open, the bar shows "{N} changes not written", and **Review** opens the Review of the change set (ADR 0345 items 96 and 97). At 760 px or less, the bar of a feed has two rows (ADR 0258 item 12).
34. "Review" opens a sheet with the diff. The sheet has **Discard the Draft** and **Write to the File Host**. The write rule of [ADR 0369](../../adr/0369-review-and-write.md) does not change.
35. "Versions" opens a sheet with the snapshots and **Put in the Draft**.
36. The editor page has no Changes panel and no Earlier versions panel.
37. The user can see the draft status, "Versions" and "Review" at all scroll positions and at all widths. This rule is situational, until a decision replaces this layout.

    Operator choice, 2026-12-23: a trial. **Settings**, General, "Appearance" has the check box "Quieter editor bar". It is off at the start, and then item 33 applies with no change. With the check box on:

    - The bar of a feed does not show **Undo**, **Redo** and the draft status while the draft has no change and no error, and **Undo** and **Redo** have no step. The undo keys operate at all times.
    - They show when the draft has a change or an error, when **Undo** or **Redo** has a step, while Studio saves, and while a change set is open. A change of the menu **Kind** has an Undo step and no draft change ([ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 10), and a phone has no undo keys.
    - The bar has no "Versions" button at each width. "Versions" is an item of the menu **⋯** of the page, before "Refresh" (ADR 0317 item 6). It opens the same sheet. The outline page and the Inbox have no such menu, so "Versions" is one step away there, on the feed page.
    - **Review** and the other controls keep their places.

    Studio keeps the check box on this device, as it keeps the UI scale (item 84). Open point: after one week of use, the operator decides if this bar replaces item 33 or if the trial goes.

### The Outline

38. The outline of an album holds its head, its tracks and "Add tracks". Its first row is "‹ Catalog" (ADR 0345 item 51).
39. A publisher feed has no outline (ADR 0345 item 51). A playlist has no track pages, so its outline holds only its head after "‹ Catalog".
40. The head of the outline is one button: the cover, the title and the type label of the feed. It opens the first tab of the feed: the release page, the playlist page, or the page of a read-only feed.
41. The outline has no row that names the first page of the feed. The rows "Album", "Playlist", "Artist", "Label" and "Feed" do not show.
42. When a tab of the feed is open, the head has the selected fill and `aria-current="page"`, as each other row of the outline has. The head is not selected on a track page.
43. The accessible name of the head is the title of the feed, then its type label.
44. The head is the same in the left panel and on the outline page at 760 px or less (ADR 0318 item 14).
45. Each item of the outline opens one page of the editor. A track page shows one track, with buttons that go to the track before it and to the track after it.

### The Tabs Of A Feed Page

46. The page of a feed has tabs below its head. A feed that the editor does not open has no tabs. The tabs are, in this sequence (ADR 0326 item 19):
    - A release (medium `music`): Release, Live Shows, Value Routes, Credits, Files and Settings.
    - A publisher feed (an artist, a label or a publisher, [ADR 0345](../../adr/0345-catalog-and-overview.md)): its type word, Value Routes, Credits, Files and Settings.
    - A playlist: Playlist, Tracks, Value Routes, Files and Settings.
47. The first tab of a feed with the medium `music` is "Release" for each kind. The first tab of an artist, a label and a playlist does not change.
48. The page head gives the kind that Studio shows: "Album", "EP" or "Single" (`feedKind` in `shell.js`). A release with no known kind has no type label (musicindex ADR 0080 R-WORD-1). The first tab has no heading for the kind (ADR 0314 item 2).
49. The tab Live Shows has one row for each show and the button that adds a show. The page of one show keeps this tab. A track page has the tabs of ADR 0281 items 1 to 5.
50. The tabs are a segmented control with the selected look of musicindex ADR 0051 R-SELECT-1 (ADR 0157 items 1 and 2). When a segment cannot hold its longest label on one line, the tabs are one select menu. Then no tab starts outside the column (ADR 0197 items 1 to 4). Operator choice, 2026-12-22 ([finding 206](../../reviews/2026-11-23-ui-findings.md)): at 760 px or less, the tabs of a feed page and of a track page are one row of segments. The row moves sideways, and these pages have no select menu (ADR 0197 item 1).
51. The first page of a feed has no row for Value Routes, Credits or Settings. It keeps the Feed facts.
52. The tabs of a feed page are in `pageTabs` of `crates/api/ui/shell.js`. `pages.js` gives the tabs of a track page from its sections, as for the person page and Settings (item 95, ADR 0281 item 2).

### The Editor Pages

53. The value routes of a track are a section of the track page. They are not in a disclosure group.
54. The editor page of a feed has a compact header: the cover, the type, the title, the feed address and **Read Again**. The feed facts are a collapsed row. The read-only view keeps the large hero ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 15).

### Background Levels

55. The editor uses three background levels:
    - level 1: the page.
    - level 2: a group, which holds the rows of one section.
    - level 3: an open entry in a group.
56. Each level changes the fill only. A border does not identify a level. Thin separators divide the rows of a group.
57. A text field has a fill and no border. A field is not a level.
58. Studio has three tokens for the levels. The dark values are the values of `--bg`, `--surface` and `--surface2`. The light values are `#f2f2f7`, `#ffffff` and `#f2f2f7`. The tokens from `search.html` do not change ([ADR 0374](../../adr/0374-interface-components.md)).
59. At 760 px or less, a sheet comes up from the bottom of the screen. The position of each label follows ADR 0197 items 6 and 8.
60. The editor uses at most three background levels. A level changes the fill only. This rule is durable.

### The Tiers Of A Page

61. Each section of a page has one tier. The tiers are, in their sequence:
    1. `identity`: the item of the page, or the objects that the page is for. Examples: the release fields, the file host cards.
    2. `content`: the parts of the item that the user changes in most visits. Examples: the tracks, "Add a file host".
    3. `details`: money, credits, lyrics and the links to other feeds.
    4. `setup`: the settings that the user sets one time.
    5. `limits`: the technical facts, and the limits that most users keep at their default values.
62. A page shows its sections in the sequence of their tiers. Two sections with the same tier can come in a sequence that the module selects.
63. A row of a section has the tier of its section. A row does not move a section to a different tier.
64. A notice is not a section. A result notice and an error notice show where the user can see them, and they have no tier.
65. `crates/api/ui/pages.js` gives the sections of each page, in their sequence, each with its tier. It gives the editor pages, the File hosts page, the Settings page and the page of a person. Each of these pages shows its sections from this list.
66. A Node test examines each page of the module:
    - Each section has a tier of item 61.
    - The tiers do not go down in the sequence of a page.
    - The error message names the owning decision, the page, the section and its tier, and the fix: give the section its tier, and put it after each section of a lower tier in `crates/api/ui/pages.js`.
67. A new section, or a new page in the module, needs no ADR for its position. The task packet gives the tier of each new section, and why. The review of the diff compares that tier with item 61. When the tier is not sure, the task packet escalates to the operator.
68. An ADR is necessary only to change the tiers of item 61, or to change the guard of item 66.
69. The module owns the sequence of each page, and the tier test is the guard. No test compares a page with a fixed list. ADR 0318 items 30 to 41 give the start values of the editor pages.
70. On each page of the module, the tiers of the sections do not go down. This rule is durable.

### The Settings Page

71. The bar title of the Settings page is "Settings". The settings of one feed are in the tab Settings of its page (item 46).
72. The Settings page has a segmented control below its bar (musicindex ADR 0059 R-SET-1). The tabs, in this sequence:
    - **General**: Appearance, Lock, Window and Outside changes.
    - **Account**, on a server only: the Account section.
    - **Nostr**: the Nostr section.
    - **Apps**: Connected apps.
    - **Data**: Collections, Move Studio and Library on the desktop. On a server: Library, or "Files on this server" when the server holds no assets.

    `pages.js` gives the current sections of each tab (item 76).
73. The desktop app has four tabs, and a server has five.
74. When the tabs do not fit their column, they are one select menu, as on a feed page (item 50, ADR 0197 items 1 to 4).
75. The page opens on General. The open tab is part of the view, so Back and Forward go between tabs.
76. `crates/api/ui/pages.js` gives the tabs and the sections of each tab. The sections of one tab keep the tier sequence of item 61, and the tier test examines each tab.
77. Each setting is one row: the name and a hint at the start, and the control at the end (musicindex ADR 0059 R-SET-2). The Nostr search relay and the two library limits are text fields, and they can be below their name.
78. These settings are part of the draft: the UI scale, the check box "Quieter editor bar" (item 37), the lock time, the close of the window, the check of outside changes, the Nostr search relay and the two library limits. A change of one of them stays pending until Save (musicindex ADR 0059 R-SET-3).
79. The bar shows the state, **Discard** and **Save**, with the texts of the page of a person: "No changes", "1 change not saved", "N changes not saved". After a save, it shows "Saved".
80. A changed row of Settings has the Undo button of [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 40 (musicindex ADR 0113 R-UNDO-1). The button puts back the saved setting and sends no request. A tab with a pending change shows the count of musicindex ADR 0113 R-UNDO-2, for example "General (2)". Its accessible name is "General, 2 changes not saved" (ADR 0301 item 7).
81. The draft stays when the user goes to a different tab. A change of the tab does not ask the leave question.
82. When the user leaves Settings with a pending change, Studio opens the sheet "Leave without saving?" (ADR 0116 item 8). A close or a load of the page asks through `beforeunload` (ADR 0116 item 10).
83. Save sends each pending setting to its current route. When a route refuses a value, that setting stays pending, and its row shows the cause. The other settings keep their save.
84. The UI scale shows immediately when the user selects it (musicindex ADR 0059 R-SET-4). Save stores it on this computer. Discard, or a leave with no save, puts back the saved scale.
85. The Nostr section and the Library section have no Save button of their own.
86. Connected apps, Collections, Move Studio and each operation of Account keep their buttons and their sheets. They run immediately, and Save and Discard do not include them (musicindex ADR 0059 R-SET-5).
87. **Open** of a different collection restarts the app. With a pending change, Studio asks the leave question first.
88. Studio knows before Save that it cannot save the draft in these conditions (musicindex ADR 0059 R-SET-3 item 6):
    - A library limit is not a number greater than 0.
    - The Nostr search relay is not empty, and does not start with `wss://` or `ws://`. The route refuses this value with `invalid_relay`.
89. In each condition of item 88, Save is off. The page bar gives the cause, and the row of the field shows the cause. Discard stays on.

### The File Hosts Page

90. The File hosts page has these sections:
    1. The file host cards (`identity`).
    2. "Add a file host" (`content`). When no file host is connected, "Connect your first file host" is the only section.

    The file host cards are the first section when a file host is connected.
91. The result notices of a new file host stay above the file host cards.
92. No setting of Studio is on the File hosts page.

### The Person Tabs

93. The person page has four tabs, in this sequence. In each tab, the sections keep the sequence of ADR 0332 item 44, with the changes of ADR 0272 items 10 and 11, ADR 0281 items 15 and 18, and ADR 0294 item 1:
    - **Profile**: the section "Profile" (the groups "Pictures", "Websites" and "Nostr keys"), then the row "Check your feeds", then "Linked artist and label pages". It has no row "Credits" and no row "Payment addresses".
    - **Credits**: "Credits" (the field "Name", the usual role, the fold of the credit names and **Add a Credit Name**), "Where this person is" and "More from your feeds".
    - **Payment**: "Payment" and "Support links".
    - **Settings**: "Change your feeds", "Delete Person" and "Merge with a Person".
94. The head of the person page stays above the tabs: the picture, the name with its pencil button, the role line and "Find a Page for {name}". It does not list the Nostr keys, because the group "Nostr keys" of the tab **Profile** shows them (ADR 0281 item 17). The merge notice with **Undo** and the error notice also stay above the tabs.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
95. The section list of `pageSequence('person')` names the tab of each section, as the sections of `studio-settings` do. One function gives the tabs of a page from its sections. Settings and the person page use that function.
96. The open tab is part of the view, as in Settings (items 74 and 75). The page opens on Profile. A tab with a change that is not saved shows the count of item 80. **Save** and **Discard** stay in the bar and apply to all tabs. A change of the tab keeps the draft and does not ask the leave question (item 81).

### The Start Folder Of "Choose Folder…"

97. When the field has an absolute path of a folder that exists, the dialog starts at that folder. Items 97 to 99 apply to each field with "Choose Folder…": the first-run library sheet and the folder sheet of the Files page (ADR 0287 item 55).
98. When the typed folder does not exist, the dialog starts at its nearest parent folder that exists.
99. In these conditions, the dialog starts at the library folder when it is set, else at the home folder of the user:
    - The field is empty.
    - The path is not absolute.
    - No parent folder exists.
100. The UI sends the text of the field to `POST /api/v1/choose-folder` as `start`. The route selects the start folder. The UI does not examine the file system.

### The Program Name

101. The Cargo binary of the package `studio-desktop-app` is `musicindex-studio-desktop`. Each package installs this program: the Arch package, the `.deb`, the `.rpm` and the AppImage. The Cargo package name `studio-desktop-app` does not change, so `cargo … -p studio-desktop-app` stays correct.
102. The Arch desktop file has `Exec=musicindex-studio-desktop` and `StartupWMClass=musicindex-studio-desktop`. The window class follows the program name, so the two lines change together.

### The Desktop App

103. The crate `crates/desktop-app` is the Tauri app. Tauri 2 is the version, with the Rust pin of `rust-toolchain.toml`.
104. The app runs the `studio-api` router in its own process on the loopback address, with the access token of item 2. It opens one window at `http://127.0.0.1:PORT/#token=…`. The window exposes no Tauri command to the page, so the app has no `remote` capability.
105. The UI and the access rules of the API do not change for the app. The UI has no code for Tauri. The local router of the app has four more routes: the route of item 124, `POST /api/v1/choose-folder` (ADR 0287 item 55), `POST /api/v1/people/export/save` and `POST /api/v1/show-in-folder`. The save route opens the save sheet of the system with the name and the downloads folder, and writes the People export to the selected path. **Show in Folder** accepts only a path that the save route wrote in this run of the app. The session answer tells the UI that the save route exists (`file_saver`).
106. On macOS and on Windows, the window turns off the drop handler of Tauri. Thus the drop of a file goes to the page (ADR 0062). Items 124 to 126 give the drop on Linux.
107. A link that leaves the origin of the window, or a link with `target="_blank"`, opens in the system browser. The window does not go to it.
108. A download of the page goes to the downloads folder of the user, and the app tells the user the name of the file. In the app, **Export People** does not download. It opens the save sheet of item 105. After the save, the People page shows the notice "Studio saved {name}." with **Show in Folder**, and no message box shows. A browser and the server mode download the file.
109. The default port of the two desktop shells, the app and `studio-desktop`, is 42069. When a different program has that port, the shell uses a free port for that start. The UI then has its default settings for that start. `--port` still sets a port, and `--port 0` gives a free port.
110. The app has a tray icon, with the menu items "Open Studio" and "Quit". A left click opens the window. On Linux, the app uses the `ksni` backend of `tray-icon`, because the `libappindicator` backend gives no left click.
111. When the user closes the window with the choice "Keep in Tray", the window hides, and the app and its API keep running. A connected app can thus write under a show grant (ADR 0058). "Open Studio" shows the window again. "Quit" stops the API and ends the app.
112. A second start of the app shows the window of the first one, through the single instance plugin. No second API starts. Each desktop shell also locks a file in its data folder at its start. When a different shell holds that lock, the start stops with the message "Studio is already running." The lock works with no D-Bus. It also applies to `studio-desktop`.
113. The app uses the data folder of `studio-desktop`: `directories::ProjectDirs::from("", "", "musicindex-studio")` and `data_local_dir()`. A user of the archive keeps the collection and the vault. The data folder holds each collection in `collections/{folder}/` (ADR 0149 items 1 to 3).
114. The name is "Music Index Studio", the publisher is "Music Index", and the identifier is `org.musicindex.studio`. The identifier does not change after the first installer.
115. The release keeps the five archives of `studio-desktop`, and adds the Tauri installers: AppImage, DEB and RPM on Linux, DMG on macOS, MSI on Windows. A Flatpak waits ([distribution plan](../../plans/distribution-phase-plan.md)).
116. The first installers are not signed. The macOS app has an ad-hoc signature with no identity, because Apple Silicon needs a signature on an app from the internet. The release notes tell the user how to open an unsigned app on macOS and on Windows.
117. The first installers have no updater. The user installs a new version over the old one. The updater needs a decision with its key and its recovery test.
118. When no work runs, "Quit" ends the app immediately and shows no dialog.
119. Work is a request that writes to a file host, and an upload in parts. A write is each request that calls the write pipeline, also the writes of a change set and the granted writes. An upload is work from its first part to its last part. An upload with no new part for 2 minutes is not work. A download into the library and the announcement queue are not work, because they continue at the next start.
120. When work runs, "Quit" shows a dialog of the operating system. It is not a sheet of the page, because the window can be hidden. The title names the work, for example "Studio Is Writing 1 Feed". The message is "If you quit now, the write stops. You then must do the write again." The buttons are "Cancel", "Quit Now" and "Quit After Write". "Quit After Write" is the default button. When the dialog of the system can mark a destructive button, "Quit Now" has that mark.
121. "Cancel" closes the dialog, and the app continues. "Quit Now" ends the app immediately, and the write stops.
122. "Quit After Write" hides the window. The API continues, and the app waits with no time limit until no work runs. Then it stops the API, waits for each request that started, and ends.

     While it waits, the tray menu starts with the item "Quits after the write…", which the user cannot select. Then it has "Open Studio" and "Quit Now". "Open Studio" shows the window and cancels the quit. "Quit Now" ends the app immediately.
123. Items 118 to 122 apply to the app only. In `studio-desktop`, Ctrl+C stops the shell immediately.
124. The local router has the route `GET /api/v1/dropped-files/{id}`, with the access rule of item 5. It gives the bytes of each file of the last drop, one time. The ID is random, and the app sets it for each drop. The page cannot name a path. The router of the server does not have this route.
125. On Linux, the window keeps the drop handler of Tauri, so the engine does not put the file address in a text box. The app gives the page the names of the dropped files, the position and the ID of each regular file. A file path does not go to the page.
126. On Linux, the app adds a script to the window. For a drag of `text/uri-list`, the script sends each `dragover` to the page as a file drag. Thus a field shows its drop state with no change to the UI. At a drop, the script sends a `drop` with the files to the element at the position. The script gets no bytes when that element does not accept a file drag. It also gets no bytes when the element takes one file and the drop has many.
127. On Linux, the same script connects Ctrl+Z to the undo command in a text field. It connects Ctrl+Shift+Z and Ctrl+Y to the redo command. On a page with an undo history, the page takes the undo keys first, also in a text field. The script then does nothing (ADR 0227 item 9).
128. The AppImage holds a fixed list of GStreamer plugins (`bundleMediaFramework`, `APPIMAGE_PLUGINS` in `tools/release_desktop.py`). The release workflow installs the plugin packages and `patchelf`, and gives the bundler only that list. The release check refuses an AppImage with a different set.
129. On Linux, the same script makes the toolbar opaque through `--bar-bg`. WebKitGTK does not always draw a backdrop blur, and the page text then shows through the translucent bar. A browser and the other systems keep the translucent toolbar of the Studio page.
130. On Linux with an NVIDIA graphics card, the app starts itself again one time with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. A value that the user sets stays.
131. At the first close of the window for a data folder, a native dialog asks "Keep in Tray" or "Quit on Close". A file in the data folder keeps the choice, and the Settings page changes it through the local router. A shell with no window has no choice. "Quit on Close" uses the steps of "Quit".

     With no tray host, the app starts with no icon, and a close quits. A host that starts after the app gives no icon until the next start, and a close also quits. On Linux, the app asks the session bus for `org.kde.StatusNotifierWatcher`.
132. No signing key or credential is in the repository, an artifact or a log.
133. The page cannot name a file path for the route of item 124.
134. The app has no Tauri command and no native menu for a function of Studio. Signed installers, notarization, the updater, a Flatpak, a Snap, Windows ARM64 and a mobile app are not part of this decision.

## Alternatives Considered

The archived ADRs keep the alternatives of each decision. This ADR adds none, because it makes no new decision.

- Keep the eleven ADRs and add a fourth "Changed by" line to ADR 0226. Rejected: the global rule permits three.
- Restate ADR 0258 here. Rejected: its first area is "Add and release fields", and its consolidation belongs to that area.

## Consequences

- An artist who opens the UI in a second browser needs the address with the token again. The Tauri app gives the token to its own window when it opens it.
- `crates/desktop` has a library with the start of the shell. `studio-desktop` and the app use it. `studio-api` counts the work of item 119, and it serves with a graceful shutdown.
- CI installs the Linux libraries of Tauri, and the four checks build the app crate. The release workflow builds the installers on the native runners, adjacent to the archives.
- An installed `.deb` or Arch package of rc.27 or earlier has `/usr/bin/studio-desktop-app`. The upgrade removes it and installs `/usr/bin/musicindex-studio-desktop`. A user command or script with the old name stops.
- A section that a test or a walk opens by its heading must open its tab first.
- Two sections of one tier can change their sequence, and the tier test continues to pass. The visual check examines that sequence.
- Some test messages in code name the archived ADRs, for example ADR 0071 item 1 in `crates/api/ui-tests/pages.test.mjs`. The item map gives the new item. A subsequent task can change these messages.

## How This Decision Is Checked

Mechanical:

- `crates/api/src/tests.rs` examines items 5, 6 and 11 to 13. Each `/api/` route refuses a request with no token, or with a host that is not a loopback name. The file also examines the background tokens of `styles.css` (items 55 to 60). It examines the folder dialog with a typed folder, a folder that does not exist and an empty field (items 97 to 100).
- `crates/api/ui-tests/shell.test.mjs` examines the outline, the head and `pageTabs` (items 38 to 52), "Sign Out" and the collection row (items 17 to 21), and the sequence of the root page (items 14 and 15).
- `crates/api/ui-tests/pages.test.mjs` and `crates/api/ui-tests/changemark.test.mjs` examine the count of each tab of a feed, a track, a person and Settings (item 80).
- `crates/api/ui-tests/quietbar.test.mjs` examines the two states of the check box of item 37, each with and without a change.
- `crates/api/ui-tests/narrow-root.test.mjs` examines the root page of a narrow window (item 14).
- `crates/api/ui-tests/pages.test.mjs` examines the tiers of each page (items 61 to 70), the Settings tabs (items 72, 73 and 76) and the person tabs (items 93 and 95).
- `crates/api/ui-tests/destinations.test.mjs` and `crates/api/ui-tests/words.test.mjs` examine the icons of item 26, item 30, item 32 and the word "file host" of item 23.
- A Node test of the draft model of Settings examines the state texts, Discard and a refusal that keeps one setting pending. It also examines each condition of item 88.
- The Rust tests of `crates/desktop-app` and `crates/desktop` examine the port (item 109), the link rule (item 107), the data folder (item 113) and the lock (item 112). They also examine the work count, the quit decision (items 118 to 122), the binary name and the desktop file (items 101 and 102). `crates/api/src/dropped.rs` examines the route of item 124.
- `tools/release_desktop.py installers` refuses an AppImage with plugins that are not the list of item 128.

Visual, by screenshots of the main session before each commit, at 1280 px and 390 px, in the two themes:

- The left panel and the root page with each destination current (items 14 to 32).
- The tabs of a feed page and the heading of the first tab of a release (items 46 to 51).
- Each Settings tab and each person tab, with a tab that has a change that is not saved (items 72 to 96).
- `$edges()` of `tools/drive-ui.mjs` finds no content at the edge of a group.
- A drive of `tools/drive-ui.mjs` changes the UI scale and the lock time, goes to a different Settings tab, selects Discard, then does the same with Save (items 72 to 92).
- A page that scrolls in the desktop app on Linux shows no text through the toolbar (item 129).

Human:

- The operator selects "Choose Folder…" with a typed folder in the first-run sheet of the desktop app (items 97 to 99). A screenshot cannot open the dialog of the system.
- The operator installs the app on each system that the operator has. The app keeps the theme after a restart, hides on close and shows again from the tray. A file drop, a download, the audio and "Quit" during a slow write work (items 103 to 131).
- The operator installs the Arch package and starts Music Index Studio from the application menu. The window list shows the app icon (items 101 and 102).
- The operator installs a new version of the desktop app over the old one. The app keeps the collection and the vault (item 113).
- The operator examines the select menu of the Settings tabs on the iPhone (items 72 to 76).

## Item Map

The map gives the item of this ADR for each old item. "Changed" names the subsequent ADR that gave a change to the item. "None" gives the reason and the owner of a rule that is not live. "Owned by" names the current ADR that holds a rule that is live but not restated here.

| Old item | New item |
| --- | --- |
| ADR 0017 items 1 to 9 | 1 to 9 |
| ADR 0017 item 10 | 10 (changed: ADR 0110 items 12 to 16 and ADR 0255 item 44, the signed event of a connected app) |
| ADR 0017 Invariants | 11 to 13 (changed: ADR 0255 item 44, the credential of an app) |
| ADR 0017 Consequences | Consequences |
| ADR 0029 item 1 | 33 (changed: ADR 0227 item 2, ADR 0267 item 7 and ADR 0258 item 12) |
| ADR 0029 item 2 | 34 (changed: the labels use title case, musicindex ADR 0085 R-CASE-1, and "File Host", ADR 0092 item 2) |
| ADR 0029 item 3 | 35 |
| ADR 0029 item 4 | 36 |
| ADR 0029 items 5 and 6 | None. Archived ADR 0039 replaced them. ADR 0318 items 6 to 9 own the outline. The page "Recipients" is "Value Routes" (musicindex ADR 0085 R-WORD-2) |
| ADR 0029 item 7 | 45 |
| ADR 0029 item 8 | None. ADR 0212 items 15 to 18 own "Add tracks" (archived ADR 0073 changed this item) |
| ADR 0029 item 9 | 53 (changed: "recipients" is "value routes", musicindex ADR 0085 R-WORD-2) |
| ADR 0029 item 10 | 54 |
| ADR 0029 items 11 to 14 | 55 to 58 |
| ADR 0029 item 15 | None. Archived ADR 0039 replaced the drawer. ADR 0318 item 11 owns the narrow stack |
| ADR 0029 item 16 | 59 (changed: ADR 0197 items 6 and 8 own the position of a label) |
| ADR 0029 durable invariant | 60 |
| ADR 0029 situational invariant | 37 |
| ADR 0029 invariant of the sidebar tree | None. Archived ADR 0039 replaced it |
| ADR 0069 item 1 | 40 (changed: ADR 0239 item 3, the first tab. ADR 0254 item 7, a publisher feed has no outline) |
| ADR 0069 item 2 | 41 |
| ADR 0069 item 3 | 42 (changed: ADR 0239 item 3 and archived ADR 0135, selected on each tab) |
| ADR 0069 item 4 | 43 |
| ADR 0069 item 5 | 44 (changed: ADR 0258 item 14, the outline page) |
| ADR 0069 items 6 to 8 | None. ADR 0254 item 7 replaced them: the first row of an outline is "‹ Catalog" (ADR 0263 item 2) |
| ADR 0069 invariant of the first page | 41 |
| ADR 0069 invariant of the link to Releases | None. ADR 0254 item 7 replaced the link |
| ADR 0071 items 1 to 4 | 61 to 64 |
| ADR 0071 item 5 | 65 (changed: the page of a person, ADR 0226 item 11. "Hosts" is "File hosts", ADR 0092 item 1) |
| ADR 0071 item 6 | 66 (the test message in code names ADR 0071 item 1) |
| ADR 0071 items 7 and 8 | 67 and 68 |
| ADR 0071 item 9 | 16 (changed: ADR 0278 item 36 and ADR 0258 items 1 and 6, the bottom group) |
| ADR 0071 item 10 | None. ADR 0166 item 1 replaced the sections with tabs. Now item 72 |
| ADR 0071 item 11 | 71 (changed: ADR 0239 item 2, the tab Settings of a feed) |
| ADR 0071 item 12 | 90 (changed: ADR 0092 item 2, "file host") |
| ADR 0071 item 13 | 91 |
| ADR 0071 item 14 | None. ADR 0136 item 2 removed the announcement section |
| ADR 0071 item 15 | 69 (changed: ADR 0258 items 30 to 41 hold the start values) |
| ADR 0071 durable rule and first invariant | 70 |
| ADR 0071 invariant of the host cards | 90 |
| ADR 0071 invariant of the Hosts page | 92 |
| ADR 0092 items 1 to 4 | 22 to 25 |
| ADR 0092 item 5 | 26 (changed: ADR 0263 item 1, Overview. Archived ADR 0099 and ADR 0278 item 36, People replaces Recipients) |
| ADR 0092 items 6 to 10 | 27 to 31 |
| ADR 0092 invariant of the role heading | 32 |
| ADR 0092 invariant of the type dot | 30 |
| ADR 0124 items 1 and 2 | 103 and 104 |
| ADR 0124 item 3 | 105 (changed: ADR 0180 item 8, `POST /api/v1/choose-folder`) |
| ADR 0124 items 4 to 10 | 106 to 112 |
| ADR 0124 item 11 | 113 (changed: ADR 0149 items 1 to 3, the collections) |
| ADR 0124 items 12 to 24 | 114 to 126 |
| ADR 0124 item 25 | 127 (changed: ADR 0227 item 9) |
| ADR 0124 items 26 to 29 | 128 to 131 |
| ADR 0124 invariants 1 and 2 | 1, 5 and 11. ADR 0016 owns the second invariant |
| ADR 0124 invariants 3 and 4 | 132 and 133 |
| ADR 0124 Non-goals | 134 |
| ADR 0166 items 1 to 18 | 72 to 89 (changed: ADR 0197 items 1 to 4 change item 3, now 74) |
| ADR 0225 items 1 and 2 | 47 and 48 |
| ADR 0226 items 1 to 4 | 97 to 100 |
| ADR 0226 items 5 and 6 | 101 and 102 |
| ADR 0226 item 7 | 14 (changed: ADR 0263 items 1 and 9, Overview and the Catalog tree. ADR 0241 item 3 and ADR 0242 item 3, the end of the root page) |
| ADR 0226 item 8 | 15 |
| ADR 0226 item 9 | 93 (changed: ADR 0272 items 10 and 11, the tab Profile) |
| ADR 0226 items 10 to 12 | 94 to 96 |
| ADR 0239 item 1 | 38 (changed: ADR 0254 item 7, "‹ Catalog") |
| ADR 0239 item 2 | 46 (changed: ADR 0275 item 1, no tab Check and no tab Issues) |
| ADR 0239 item 3 | 40 and 42 |
| ADR 0239 item 4 | 39 (changed: archived ADR 0240 item 7 and ADR 0254 item 7, a publisher feed has no outline and no add row) |
| ADR 0239 items 5 to 8 | 49 to 52 |
| ADR 0239 Item Map | The rows of archived ADR 0135 resolve through the rows of ADR 0239 above |
| ADR 0241 items 1 and 2 | 17 and 18 |
| ADR 0241 item 3 | None. ADR 0242 item 3 replaced it. Item 14 restates the sequence |
| ADR 0241 item 4 | None. ADR 0242 item 1 replaced the two rows with one collection row |
| ADR 0241 item 5 | 19 (changed: ADR 0242 items 1, 2 and 4) |
| ADR 0241 item 6 | 20 |
| ADR 0241 item 7 | Owned by ADR 0242 item 5. The rule is live: the sheet has no "New Collection…", rename or delete |
| ADR 0241 item 8 | 21 (changed: ADR 0242 item 6) |
