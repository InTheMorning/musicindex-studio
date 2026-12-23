# ADR 0376: Shell, Navigation And Page Fit

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0214](../archive/adr/0214-each-sheet-fits-the-window-and-the-walk-opens-it.md), Sheet fit and the sheet walk.
- Supersedes: [ADR 0242](../archive/adr/0242-the-collection-row-of-the-footer-opens-switch-collection.md), The collection row.
- Supersedes: [ADR 0305](../archive/adr/0305-shell-and-navigation.md), Shell and navigation.
- Supersedes: [ADR 0317](../archive/adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md), Secondary feed buttons.
- Supersedes: [ADR 0319](../archive/adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md), The podping menu and the page menu.
- Supersedes: [ADR 0329](../archive/adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md), Page fit and the candidate check.
- Supersedes: [ADR 0337](../archive/adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md), The start sheet file host dropdown and menu keys.

## Context

Studio has a desktop shell and a server shell. The shells share the destinations, editor pages and settings of Studio. The desktop app also has a window, a tray and system dialogs. Each page, sheet and menu must fit the window. The page walk and the full sheet walk check fit before a release candidate.

## Decision

### Access To The Local API

Items 1 to 13 apply to the local mode. The server shell uses sign-in sessions ([ADR 0363](0363-the-server-sign-in-and-sessions.md)).

1. In local mode, the API listens only on a loopback address.
2. At each start, the API makes a random access token of 32 bytes.
3. The API gives the UI address with the token in the URL fragment. The browser does not send a fragment to a server or in a `Referer` header.
4. The UI keeps the token in session storage. It sends the token in an `Authorization: Bearer` header with each local `/api/` request.
5. The API refuses each `/api/` request without the correct token, with status 401. The error code for a missing or incorrect Bearer token is `token_required`.
6. The local API permits `127.0.0.1`, `localhost` and `[::1]` in `Host`, each with the API port. It refuses other values with status 403 and `host_not_allowed`. This stops DNS rebinding.
7. The API accepts a request body only as `application/json`. Only one route accepts a different body. `PUT /api/v1/uploads/{upload}/parts/{n}` takes the bytes of the part ([ADR 0059](../archive/adr/0059-uploads-in-parts-and-the-home-screen-app.md)). That route also needs the token.
8. The API sends no CORS headers.
9. The UI files themselves need no token. They contain no secret.
10. These routes outside `/api/` have their own access rules:
    - The audio route `/media/audio` accepts a media ticket in its query. The UI gets a ticket from an `/api/` route, with the token ([ADR 0372](0372-artwork-and-file-fields.md) item 51). A media element cannot send a header. For `/media/download`, see [ADR 0384](0384-library-and-file-operations.md) item 140.
    - The `/app/v1/` routes accept only the signed event of a connected app ([ADR 0364](0364-connected-apps-and-grants.md) items 12 to 16).
    - The local session route follows [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 3.

    The access token of item 2 alone gives no access to `/media/audio` or `/app/v1/`.
11. No local `/api/` route accepts a request without the access token. A second browser needs the address with the token.
12. No `/api/` route accepts the credential of a connected app or a media ticket. A signed app credential on an `/api/` route gives 401 `app_credential_refused`.
13. No route answers a request with a `Host` that is not a loopback name.

### The Left Panel And The Root Page

14. On the narrow root page, Overview comes first. Then come the heading "Catalog" and its tree. The rows "No artist yet", "No curator yet", "Other feeds" and "Podcasts" follow in that sequence when applicable. The "Other feeds" group excludes podcasts. See [ADR 0345](0345-catalog-and-overview.md) items 27, 42 and 43 and [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 16.

    The bottom group starts with Inbox, then People, File hosts and Settings. See [ADR 0386](0386-the-inbox-and-link-requests.md) items 7 and 8. The footer shows the collection row when it applies (item 19), then "Lock Studio" or "Unlock Studio". On a server, "Sign Out" follows the lock row.
15. The wide left panel has the same sequence as item 14.
16. The bottom group of item 14 stays at its position while the outline shows. See [ADR 0318](0318-the-shell-and-the-editor-pages.md) item 6.
17. On a server, the footer of the left panel has the row "Sign Out" after "Lock Studio" or "Unlock Studio". The row has the Lucide icon `user` of musicindex-assets. The shared set has no `log-out` icon, and this ADR adds no shared icon.
18. "Sign Out" calls the route `POST /auth/v1/signout`, as the button of Settings does. Then Studio shows the sign-in page. The same action is available in Settings, tab Account.
19. The desktop footer shows one collection row after Settings when the desktop has a collection list. With one collection, the row shows "Switch Collection…" and the Lucide icon `folder-open`. With two or more, it shows "Collection: {name}" in the accent color, with the Lucide icon `folder`. Each form opens "Switch Collection".

    The sheet lists collections in the sequence of Settings. The open collection shows "Open now" at the right end of its row, in the column of the **Open** buttons. It has no button. Each other collection has **Open**.

    The footer places "Manage Collections…" to the left of **Cancel**. The link closes the sheet and opens Settings, tab Data, section Collections. **New Collection…**, rename and delete stay in Settings.
20. **Open** uses the same action as Settings. See [ADR 0385](0385-collections-and-account-transfer.md) items 23 to 25 for write, restart and vault access. The sheet stays open during restart and says "Studio restarts on this collection…".
21. A desktop has no "Sign Out". A server and a desktop with a single folder from `--data-dir` have no collection row ([ADR 0385](0385-collections-and-account-transfer.md) item 12).

### File Hosts And The Icons

22. The destination for the connectors has the name "File hosts".
23. Each UI text that names a connector uses "file host", for example "Add a file host first" and "the file host of this feed". The word "host" alone in a UI text is the role `host` only.
24. The page title, the bar title and the bottom row show "File hosts".
25. The code names `connector` and `host`, the routes and the API fields do not change.
26. Each fixed destination of the left panel and of the root page shows an icon before its label:

    | Destination | Lucide icon |
    | --- | --- |
    | Overview | `library` |
    | Inbox | `inbox` |
    | People | `users` |
    | File hosts | `hard-drive` |
    | Settings | `settings` |
    | Lock Studio | `lock` |
    | Unlock Studio | `lock-open` |

    [ADR 0345](0345-catalog-and-overview.md) item 27 gives Overview the icon of Releases. [ADR 0332](0332-people.md) item 36 gives People the icon `users`. Item 17 gives the icon of "Sign Out". Item 19 gives the icons of the collection row.
27. A row of a publisher feed shows its art, not an icon ([ADR 0345](0345-catalog-and-overview.md)).
28. Studio draws each icon inline, with the path of its Lucide icon and `currentColor`. The icon has the line height of the row text (musicindex ADR 0068 R-ICON-1 item 1) and a stroke of 2 (item 3). The icon has `aria-hidden="true"`, and the label gives the accessible name.
29. The icon of the current destination has the accent color. Its label uses the text color because accent text on the gloss fill has a contrast ratio below 4.5:1. The icon of each other destination has the color of its label.
30. No destination row shows a type dot.
31. `lock-open` comes into `musicindex-assets/icons/lucide/` in a commit of that repository, before the Studio commit that uses it (musicindex ADR 0022).
32. The label of a destination is not a role heading of `shell.js`.

### The Editor Bar

33. The editor bar stays in view during scroll. **Undo** and **Redo** precede the draft status. **Versions** and **Review** follow it. See [ADR 0375](0375-undo-and-changed-fields.md) item 2.

    The bar shows "{N} changes not written" when the open change set writes the feed or the draft has no changes. **Review** then opens the Review of the change set. If the change set does not write a changed draft, the page keeps its draft status and **Review**. See [ADR 0345](0345-catalog-and-overview.md) items 96 and 97.

    While a change set is open, Overview shows its count and **Review**.

    At 760 px or less, the feed bar has two rows. With touch, the first row starts with Back, the home button and the title button. With a mouse, Forward follows Back. Back starts at the content margin. See [ADR 0318](0318-the-shell-and-the-editor-pages.md) items 10 to 12.

    The narrow bar omits the draft status when the head shows the same text. A status with an error stays.

    **Versions** is a circular button with the Lucide icon `history` at that width. It has the accessible name and tooltip "Versions". The wide button shows its label. **Review** keeps its text at each width and is the primary action.

    **Review** stays at the right edge of its row. When the row has no draft status, space before **Versions** keeps the buttons in position.
34. "Review" opens a sheet with the diff. The sheet has **Discard the Draft** and **Write to the File Host**. The write rule of [ADR 0369](0369-review-and-write.md) does not change.
35. "Versions" opens a sheet with the snapshots and **Put in the Draft**.
36. The editor page has no Changes panel and no Earlier versions panel.
37. The editor bar keeps its controls at each scroll position and width, with the exceptions in item 33 and this trial. The check box "Quieter editor bar" is in Settings, General, "Appearance". It starts off. Studio saves it on this device as it saves the UI scale (item 84). With the trial on:

    - The feed bar hides **Undo**, **Redo** and the draft status when the draft has no edit or error and the buttons have no step. The undo keys operate at all times.
    - These controls show with a draft edit, an error, an Undo or Redo step, a save in progress or an open change set. A change of **Kind** has an Undo step with no draft edit ([ADR 0375](0375-undo-and-changed-fields.md) item 10). The buttons also give access to Undo and Redo on a phone.
    - The bar has no **Versions** button at any width. "Versions" opens the same sheet from **⋯** on the feed page. See item 54 for its position in the menu. The outline and Inbox have no such menu. Open the feed page to get "Versions" from those pages.
    - **Review** and the other controls keep their places.

    The current layouts of the editor bar, the feed page head, the narrow tab row and the write notice are situational rules.

### The Outline

38. The outline of an album holds its head, its tracks and "Add tracks". Its first row is "‹ Catalog" ([ADR 0345](0345-catalog-and-overview.md) item 51).
39. A publisher feed has no outline ([ADR 0345](0345-catalog-and-overview.md) item 51). At 760 px or less its page has no "‹ Catalog". The bar mark and title open the root page (musicindex ADR 0080 R-TITLE-1 and R-TITLE-2). A playlist outline has only its head after "‹ Catalog", because it has no track pages.
40. The head of the outline is one button: the cover, the title and the type label of the feed. It opens the first tab of the feed: the release page, the playlist page, or the page of a read-only feed.

    The outline head shows the state mark of the open release above the track list. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 46 and 47.
41. The outline has no row that names the first page of the feed. The rows "Album", "Playlist", "Artist", "Label" and "Feed" do not show.
42. When a tab of the feed is open, the head has the selected fill and `aria-current="page"`, as each other row of the outline has. The head is not selected on a track page.
43. The accessible name of the head gives the feed title, then its type label. It includes the state when a state mark shows. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 46.
44. The outline head is the same in the left panel and on the narrow outline page. The narrow stack uses Overview, the feed page, the outline page and the part ([ADR 0318](0318-the-shell-and-the-editor-pages.md) item 14).
45. Each item of the outline opens one page of the editor. A track page shows one track, with buttons that go to the track before it and to the track after it.

### The Tabs Of A Feed Page

46. Each editable feed has tabs below its head. A feed that the editor does not open has no tabs. The editor has no **Check** or **Issues** tab ([ADR 0388](0388-feed-check.md) item 19). The tab names follow [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 1 and 2:

    - Release (medium `music`): Release, Live Shows, Payments, Credits, Files and Settings.
    - Publisher feed (artist, label or publisher): its type word, Payments, Credits, Files and Settings.
    - Playlist: Playlist, Tracks, Payments, Files and Settings.

    The Payments page keeps the ID `recipients` and its route names. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 15 for podcast pages.
47. The first tab of a feed with the medium `music` is "Release" for each kind. The first tab of an artist, a label and a playlist does not change.
48. The page head gives the kind that Studio shows: "Album", "EP" or "Single" (`feedKind` in `shell.js`). A release with no known kind has no type label (musicindex ADR 0080 R-WORD-1). The first tab has no heading for the kind ([ADR 0314](0314-each-group-is-its-own-block.md) item 2).
49. The tab Live Shows has one row for each show and the button that adds a show. The page of one show keeps this tab. A track page has the tabs of [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 1 to 5.
50. The tabs use the segmented control of [ADR 0157](0157-the-page-tabs-are-a-segmented-control.md) items 1 to 3. When the longest label needs more than one line, use one select menu. See [ADR 0197](0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) items 1 to 4 for the fit calculation.

    At 760 px or less, a feed or track page has one row of segments with horizontal scroll. The row holds only the tabs. It has no select menu or "‹ Sections".

    Each tab has the width of its label plus padding. The selected tab moves into view. Each edge with a tab out of view has a fade. See [ADR 0197](0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) item 1 and musicindex ADR 0051 R-SEG-1 item 9.
51. The first feed page has no row for Payments, Credits or Settings. "Feed facts" is a fold that starts closed. On a publisher page, it is in Settings. On other feed pages, it is on the first page. See [ADR 0345](0345-catalog-and-overview.md) item 66.
52. The tabs of a feed page are in `pageTabs` of `crates/api/ui/shell.js`. `pages.js` gives the tabs of a track page from its sections, as for the person page and Settings (item 95, [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 2).

### The Editor Pages

53. The value routes of a track are a section of the track page. They are not in a disclosure group.
54. The feed editor has a compact head with the art, type and title. At more than 760 px it also shows the feed address. At 760 px or less it shows the art, type line and name row. See [ADR 0345](0345-catalog-and-overview.md) items 66 to 68 for the publisher head. See [ADR 0299](0299-feed-moves-and-retirement.md) item 15 for the read-only hero.

    The menu **⋯** is in the page head at each width, also on pages without a tab row. At 760 px or less it is beside the name. The button shows only when the menu has an item.

    On a narrow release or playlist, the first item opens the outline. Its label is "Tracks and Sections" on a release and "Sections" on a playlist. When more items follow the outline item, a separator divides it from them. A publisher feed has no outline item.

    The page actions come next. "Refresh" reads the feed again. The editor offers it only when the feed has a hosted version and no check result. While the read runs, the disabled item says "Refreshing…".

    The head of an editable feed has no **Read Again** button. A feed page without the editor keeps **Read Again**. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 26.

    The refresh group follows a separator when there are earlier items. With the trial of item 37 on, "Versions" starts this group and goes directly before "Refresh" when available. The refresh action is last in this group.

    On a narrow page, the last group has "Copy the Feed Address" when the feed has a public address. The Music Index item of [ADR 0220](0220-a-release-page-links-its-page-on-music-index.md) item 1 follows when applicable. A separator precedes this group when the menu has earlier items. The copy uses the copy control and its confirmation. [ADR 0345](0345-catalog-and-overview.md) item 66 gives the "Feed address" row.

### Background Levels

55. The editor uses three background levels:
    - level 1: the page.
    - level 2: a group, which holds the rows of one section.
    - level 3: an open entry in a group.
56. Each level changes the fill only. A border does not identify a level. Thin separators divide the rows of a group.
57. A text field has a fill and no border. A field is not a level.
58. Studio has three tokens for the levels. The dark values are the values of `--bg`, `--surface` and `--surface2`. The light values are `#f2f2f7`, `#ffffff` and `#f2f2f7`. The tokens from `search.html` do not change ([ADR 0374](0374-interface-components.md)).
59. At 760 px or less, each sheet opens from the bottom of the window and spans its width. The header, body and footer keep controls, pictures and text a minimum of 16 px from each side. At 390 px, the close button is 16 px from the right side. [ADR 0197](0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) items 6 and 8 give the position of each label.
60. The editor uses at most three background levels. A level changes the fill only. This rule is durable.

### The Tiers Of A Page

61. Each section of a page has one tier. The tiers are, in their sequence:
    1. `identity` describes the item or objects of the page, such as release fields and file host cards.
    2. `content` holds the parts the user changes in most visits, such as tracks or "Add a file host".
    3. `details`: money, credits, lyrics and the links to other feeds.
    4. `setup`: the settings that the user sets one time.
    5. `limits`: the technical facts, and the limits that most users keep at their default values.
62. A page shows its sections in the sequence of their tiers. The module selects the sequence within one tier. A visual check examines that sequence.
63. A row of a section has the tier of its section. A row does not move a section to a different tier.
64. A notice is not a section. A result notice and an error notice show where the user can see them, and they have no tier.
65. `crates/api/ui/pages.js` gives the sections of each page, in their sequence, each with its tier. It gives the editor pages, the File hosts page, the Settings page and the page of a person. Each of these pages shows its sections from this list.
66. The Node tier test examines each section for a tier from item 61 and each page for the sequence in item 62. A tier error message must name the owning decision, page, section and tier. It must tell the author to set the tier in `crates/api/ui/pages.js`. It must also tell the author to put the section after each section with a lower tier.
67. A new section, or a new page in the module, needs no ADR for its position. The task packet gives the tier of each new section, and why. The review of the diff compares that tier with item 61. When the tier is not sure, the task packet escalates to the operator.
68. An ADR is necessary only to change the tiers of item 61, or to change the guard of item 66.
69. The module owns the sequence of each page. The tier test must examine tier membership and sequence without a fixed section list. A test or a walk that uses a section heading opens its tab first. [ADR 0318](0318-the-shell-and-the-editor-pages.md) items 30 to 41 give the start values of the editor pages.
70. On each page of the module, the tiers of the sections do not go down. This rule is durable.

### The Settings Page

71. The bar title of the Settings page is "Settings". The settings of one feed are in the tab Settings of its page (item 46).
72. The Settings page has a segmented control below its bar (musicindex ADR 0059 R-SET-1). The tabs, in this sequence:
    - **General**: Appearance, Lock, Window where available, Outside changes and the version line.
    - **Account**, on a server only: the Account section.
    - **Nostr**: the Nostr section.
    - **Apps**: Connected apps.
    - **Data**: Collections or Move Studio on the desktop, as [ADR 0385](0385-collections-and-account-transfer.md) items 13 and 26 specify. The tab also has Library, or "Files on this server" when the server holds no assets.

      After Library, the tab can show "{n} folders in the library belong to no feed." A server that holds no assets omits this section. See [ADR 0346](0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) item 11.

    `pages.js` gives the current sections of each tab (item 76).
73. The desktop app has four tabs, and a server has five.
74. At 760 px or less, Settings and the person page use one select menu for their tabs. At a larger width, they use the menu when the segments do not fit their column. See [ADR 0197](0197-the-tabs-and-the-field-rows-follow-the-editor-column.md) items 1 to 4. The closed menu at narrow width follows musicindex ADR 0051 R-SELECT-1 item 6.
75. The page opens on General. The open tab is part of the view, so Back and Forward go between tabs.
76. `crates/api/ui/pages.js` gives the tabs and the sections of each tab. The sections of one tab keep the tier sequence of item 61, and the tier test examines each tab.
77. Each setting is one row: the name and a hint at the start, and the control at the end (musicindex ADR 0059 R-SET-2). The Nostr search relay and the two library limits are text fields, and they can be below their name.
78. The Settings draft includes UI scale, "Quieter editor bar", the lock time and the "At start" menu when available. See [ADR 0362](0362-vault-and-keys.md) item 34 for "At start". The window close behavior, outside change check, Nostr search relay and two library limits are also in the draft. Each change stays pending until **Save** (musicindex ADR 0059 R-SET-3).
79. The bar shows the draft status, **Discard** and **Save**, with the texts of the page of a person: "No changes", "1 change not saved", "N changes not saved". After a save, it shows "Saved".
80. A changed row of Settings has the Undo button of [ADR 0375](0375-undo-and-changed-fields.md) item 40 (musicindex ADR 0113 R-UNDO-1). The button puts back the saved setting and sends no request. A tab with a pending change shows the count of musicindex ADR 0113 R-UNDO-2, for example "General (2)". Its accessible name is "General, 2 changes not saved" ([ADR 0301](../archive/adr/0301-a-changed-field-has-an-undo-button.md) item 7).
81. The draft stays when the user goes to a different tab. A change of the tab does not ask the leave question.
82. When the user leaves Settings with a pending change, Studio opens the sheet "Leave without saving?" ([ADR 0116](0116-the-page-of-a-person-has-save-and-discard.md) item 8). A close or a load of the page asks through `beforeunload` ([ADR 0116](0116-the-page-of-a-person-has-save-and-discard.md) item 10).
83. Save sends each pending setting to its current route. When a route refuses a value, that setting stays pending, and its row shows the cause. The other settings keep their save.
84. The UI scale shows immediately when the user selects it (musicindex ADR 0059 R-SET-4). Save stores it on this computer. Discard, or a leave with no save, puts back the saved scale.
85. The Nostr section and the Library section have no Save button of their own.
86. Connected apps, Collections, Move Studio and each operation of Account keep their buttons and their sheets. They run immediately, and Save and Discard do not include them (musicindex ADR 0059 R-SET-5).
87. **Open** of a different collection restarts the app. With a pending change, Studio first opens "Leave without saving?".
88. Studio disables **Save** in these conditions (musicindex ADR 0059 R-SET-3 item 6):
    - A library limit is not a number greater than 0.
    - The Nostr search relay is not empty, and does not start with `wss://` or `ws://`. The route refuses this value with `invalid_relay`.
89. In each condition of item 88, Save is off. The page bar gives the cause, and the row of the field shows the cause. Discard stays on.

### The File Hosts Page

90. File hosts has the file host cards first (`identity`), then "Add a file host" (`content`). With no connected file host, "Connect your first file host" is the only section. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 3 for **Add a File Host**.
91. A separate result notice shows above the file host cards when applicable. [ADR 0350](0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 1 to 4 own the found list inside the card.
92. No setting of Studio is on the File hosts page.

### The Person Tabs

93. The person page has four tabs in this sequence. See [ADR 0332](0332-people.md) item 44, [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 10 and 11, [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 15 and 18 and [ADR 0294](0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) item 1 for its sections:

    - **Profile**: "Profile" ("Pictures", "Websites" and "Nostr keys"), "Check your feeds", then "Linked artist and label pages". There is no "Credits" or "Payment addresses" row.
    - **Credits** (ID `feeds`): "Credits", "Where this person is" and "More from your feeds". "Credits" has the field "Name", the usual role, the credit names fold and **Add a Credit Name**. See [ADR 0335](0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) items 1 and 10 for "Person feed" and "New credits to add · N" above "Credits".
    - **Payment**: "Payment" and "Support links".
    - **Settings**: "Change your feeds", "Delete Person" and "Merge with a Person".
94. The person page head shows the picture, the name with its pencil button, the role line and the page search button above the tabs. The button is **Find a Page for {name}** when there is no linked page. Its sheet title is "Find a page for {name}". With a linked page, the button is **Find Another Page**. The merge notice with **Undo** and the error notice also stay above the tabs. Nostr keys show in **Profile** ([ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 17).
95. The section list of `pageSequence('person')` names the tab of each section, as the sections of `studio-settings` do. One function gives the tabs of a page from its sections. Settings and the person page use that function.
96. Item 74 gives the conditions for the select menu. The open tab is part of the view, as in Settings (item 75). The page opens on Profile. A tab with a change that is not saved shows the count of item 80. **Save** and **Discard** stay in the bar and apply to all tabs. A change of the tab keeps the draft without a confirmation (item 81).

### The Start Folder Of "Choose Folder…"

97. When the field has an absolute path of a folder that exists, the dialog starts at that folder. Items 97 to 99 apply to each field with **Choose Folder…**. See [ADR 0384](0384-library-and-file-operations.md) item 55 for the fields that use the dialog.
98. When the typed folder does not exist, the dialog starts at its nearest parent folder that exists.
99. In these conditions, the dialog starts at the library folder when it is set, else at the home folder of the user:
    - The field is empty.
    - The path is not absolute.
    - No parent folder exists.
100. The UI sends the text of the field to `POST /api/v1/choose-folder` as `start`. The route selects the start folder. The UI does not examine the file system.

### The Program Name

101. The Cargo binary of the package `studio-desktop-app` is `musicindex-studio-desktop`. Each package installs this program: the Arch package, the `.deb`, the `.rpm` and the AppImage. Use the Cargo package name `studio-desktop-app` in `cargo … -p studio-desktop-app`.
102. The Arch desktop file has `Exec=musicindex-studio-desktop` and `StartupWMClass=musicindex-studio-desktop`. The window class follows the program name, so the two lines change together.

### The Desktop App

103. The desktop binary and the app share the startup library in `crates/desktop`. The crate `crates/desktop-app` is the Tauri app. Tauri 2 is the version, with the Rust pin of `rust-toolchain.toml`.
104. The app runs the `studio-api` router in its own process on the loopback address, with the access token of item 2. It opens one window at `http://127.0.0.1:PORT/#token=…`. The window exposes no Tauri command to the page, so the app has no `remote` capability.
105. The app uses the same UI and API access rules. The UI has no Tauri code. The app router adds the route of item 124, `POST /api/v1/choose-folder`, `POST /api/v1/people/export/save` and `POST /api/v1/show-in-folder`.

     The People save route opens the system save sheet. The start name is `studio-people.json`. The sheet starts in the downloads folder, or the home folder if there is no downloads folder. If the app cannot get either folder, it gives the sheet only the start name.

     When that name is in use in the start folder, `free_path` gives the first available name. It adds ` 2`, ` 3` and subsequent numbers before the extension.

     The route writes to the selected path. The session answer identifies the save route with `file_saver`. It signals the folder action with `show_folder`. [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 12 specifies saved path registration and which paths **Show in Folder** accepts.
106. On macOS and on Windows, the window turns off the drop handler of Tauri. Thus the drop of a file goes to the page ([ADR 0062](../archive/adr/0062-a-file-picker-for-each-file-field.md)). Items 124 to 126 give the drop on Linux.
107. A link that leaves the origin of the window, or a link with `target="_blank"`, opens in the system browser. The window does not go to it.
108. A download from the page goes to the user's downloads folder. The app gives the file name. In the app, **Export People** opens the system save sheet in item 105. All file saves in the app use the notice "Studio saved {name}." with **Show in Folder** when available ([ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 11 and 12). A browser and the server use the browser download list.
109. The default port of the two desktop shells, the app and `studio-desktop`, is 42069. When a different program has that port, the shell uses a free port for that start. The UI then has its default settings for that start. `--port` still sets a port, and `--port 0` gives a free port.
110. The app has a tray icon, with the menu items "Open Studio" and "Quit". A left click opens the window. On Linux, the app uses the `ksni` backend of `tray-icon`, because the `libappindicator` backend gives no left click.
111. When the user closes the window with the choice "Keep in Tray", the window hides, and the app and its API keep running. A connected app can thus write under a show grant ([ADR 0058](../archive/adr/0058-grant-vaults-and-connected-apps-on-the-server.md)). "Open Studio" shows the window again. "Quit" stops the API and ends the app.
112. A second start of the app shows the window of the first one, through the single instance plugin. No second API starts. Each desktop shell also locks a file in its data folder at its start. When a different shell holds that lock, the start stops with the message "Studio is already running." The lock works with no D-Bus. It also applies to `studio-desktop`.
113. The app uses the data folder of `studio-desktop`, from `directories::ProjectDirs::from("", "", "musicindex-studio")` and `data_local_dir()`. An upgrade from the archive keeps the collection and vault. [ADR 0385](0385-collections-and-account-transfer.md) items 9 to 12 give the collection folders.
114. The name is "Music Index Studio", the publisher is "Music Index", and the identifier is `org.musicindex.studio`. The identifier does not change after the first installer.
115. The release keeps the five archives of `studio-desktop`, and adds the Tauri installers: AppImage, DEB and RPM on Linux, DMG on macOS, MSI on Windows. A Flatpak waits ([distribution plan](../plans/distribution-phase-plan.md)).

     CI installs the Linux libraries for Tauri and includes the app crate in the workspace checks. The release workflow builds the installers and archives on native runners.
116. The macOS release requires signing, notarization and verification. See [ADR 0387](0387-process-packages-and-releases.md) items 36 to 47. An unsigned Windows installer needs instructions in the release notes.
117. The first installers have no updater. The user installs the new version over the installed version. The updater needs a decision with its key and its recovery test.
118. When no work runs, "Quit" ends the app immediately and shows no dialog.
119. `studio-api` counts work and supports graceful shutdown. Work is a request that writes to a file host, and an upload in parts. A write is each request that calls the write pipeline, also the writes of a change set and the granted writes. An upload is work from its first part to its last part. An upload with no new part for 2 minutes is not work. A download into the library and the announcement queue are not work, because they continue at the next start.
120. When work runs, "Quit" shows a dialog of the operating system. The system can show the dialog when the window is hidden. The title names the work, as in "Studio Is Writing 1 Feed". The message is "If you quit now, the write stops. You then must do the write again."

     The buttons are "Cancel", "Quit Now" and "Quit After Write". "Quit After Write" is the default button. When the system dialog supports a destructive button, it marks "Quit Now" as destructive.
121. "Cancel" closes the dialog, and the app continues. "Quit Now" ends the app immediately, and the write stops.
122. "Quit After Write" hides the window. The API continues, and the app waits with no time limit until no work runs. Then it stops the API, waits for each request that started, and ends.

     While it waits, the tray menu starts with the item "Quits after the write…", which the user cannot select. Then it has "Open Studio" and "Quit Now". "Open Studio" shows the window and cancels the quit. "Quit Now" ends the app immediately.
123. Items 118 to 122 apply to the app only. In `studio-desktop`, Ctrl+C stops the shell immediately.
124. The local router has the route `GET /api/v1/dropped-files/{id}`, with the access rule of item 5. It gives the bytes of each file of the last drop, one time. The ID is random, and the app sets it for each drop. The page cannot name a path. The router of the server does not have this route.
125. On Linux, the window keeps the drop handler of Tauri, so the engine does not put the file address in a text box. The app gives the page the names of the dropped files, the position and the ID of each regular file. A file path does not go to the page.
126. On Linux, the app adds a script to the window. For a drag of `text/uri-list`, the script sends each `dragover` to the page as a file drag. Thus a field shows its drop state with no change to the UI. At a drop, the script sends a `drop` with the files to the element at the position. The script gets no bytes when that element does not accept a file drag. It also gets no bytes when the element takes one file and the drop has many.
127. On Linux, the same script connects Ctrl+Z to the undo command in a text field. It connects Ctrl+Shift+Z and Ctrl+Y to the redo command. On a page with an undo history, the page handles the undo keys first, also in a text field. If the page handles the key, the Linux script does nothing. See [ADR 0375](0375-undo-and-changed-fields.md) item 3.
128. The AppImage contains the fixed list of GStreamer plugins in `bundleMediaFramework` and `APPIMAGE_PLUGINS` in `tools/release_desktop.py`. The workflow installs the plugin packages and `patchelf`. It gives only the fixed plugin list to the bundler. The release check refuses an AppImage with a different set. See [ADR 0387](0387-process-packages-and-releases.md) item 34 for the helpers and Arch dependencies.
129. On Linux, the same script makes the toolbar opaque through `--bar-bg`. WebKitGTK does not always draw a backdrop blur, and the page text then shows through the translucent bar. A browser and the other systems keep the translucent toolbar of the Studio page.
130. On Linux with an NVIDIA graphics card, the app starts itself again one time with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. A value that the user sets stays.
131. On the first window close without a saved preference, a system dialog offers "Keep in Tray" and "Quit on Close". The app keeps the selection in the file `window-close` in the default data folder. See [ADR 0385](0385-collections-and-account-transfer.md) item 12. Settings changes it through the local router. A shell with no window has no such preference. "Quit on Close" uses the steps of "Quit".

     With no tray host, the app starts with no icon, and a close quits. A host that starts after the app gives no icon until the next start, and a close also quits. On Linux, the app asks the session bus for `org.kde.StatusNotifierWatcher`.
132. No signing key or credential is in the repository, an artifact or a log.
133. The page cannot name a file path for the route of item 124.
134. The app has no Tauri command or native menu for a Studio function. An updater, a Flatpak, a Snap, Windows ARM64 and a mobile app remain outside this decision.

### The Notice After A Write

135. A podping line in the write notice has no button. The actions row has **Dismiss**, then **⋯** to its right. The menu has **Check Again** when applicable ([ADR 0388](0388-feed-check.md) items 24 and 25). It then has **Send the Podping Again** or **Send the Podping** when applicable ([ADR 0299](0299-feed-moves-and-retirement.md) items 144 and 145).
136. The menu button shows only when it has an item. Its accessible name is "More for the podping". The actions row stays so the notice keeps its height ([ADR 0375](0375-undo-and-changed-fields.md) item 45).
137. At 760 px or less the podping line shows the state and time without the feed address. At larger widths it also shows the address.

### Menus And Sheets

138. A menu of `crates/api/ui/menu.js` leaves a minimum of 16 px on each side of the window. A menu with a button at the right end of a row opens to the left. The People sort menu uses this position. An overlay menu sizes to its longest item within its minimum width and window margin. Its list items have role `none`.
139. Use the shared `MenuControl` for the file host picker of the start sheet ([ADR 0338](0338-the-welcome-page-and-the-first-steps.md) items 6 to 9 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 1 to 4). A menu item can show more than one line. The start sheet picker opens in the page flow. It moves the content below it down and lets the sheet scroll with the menu open.

     A click or tap outside an open menu closes it without returning focus to the menu button. See [ADR 0374](0374-interface-components.md) item 59.

     In each Studio menu:

     - From the menu button, Down opens the menu and focuses the checked item, or the first available item without a checked item. Up opens the menu and focuses the last available item.
     - In an open menu, Down and Up move focus to the next and previous available item. Focus wraps from last to first and from first to last. Disabled items, separators and headings do not get focus.
     - Enter and Space select the focused item as a click does. Escape closes the menu and returns focus to its button.
140. At more than 760 px a sheet uses the smaller of its design width and the window width less 40 px. The sheet leaves a minimum of 20 px on each side. The design width is 760 px, or 520 px for a small sheet. The children of the sheet and its body use `min-width: 0`. The body scrolls only vertically. The folder path of a file host, the full key in the payee head, the folder name and selected folder of "Release Folder" have `data-fit-allow-break` (musicindex ADR 0065 R-FIT-3 item 3).

### The Page List And Page Walk

141. `tools/pages.json` lists each view, tab and feed page. Each entry gives its name, `covers` value, source component and drive-ui steps in `open`. It can give a start size in `size` and a data condition in `data`.
142. A router view uses its name as `covers`, for example `people`. A tab uses `VIEW:TAB`, for example `settings:apps`. A feed page uses `feed KIND:PAGE`, for example `feed release:lives`. The kinds are `release`, `publisher`, `playlist`, `podcast` and `track`. `feed live` covers a live show page. `feed followed` covers a feed that Studio only follows.
143. `crates/api/ui-tests/page-list.test.mjs` gets the destinations from `app.js`, `shell.js` and `pages.js`. The test fails for a destination with no entry. Add an entry for each new view, tab or feed page. `tools/gate.sh` runs the list tests with the other Node tests (item 147).
144. The step `{"pages": "tools/pages.json"}` of `tools/drive-ui.mjs` checks each entry in dark and light at 390 px and 761 px (musicindex ADR 0065 R-FIT-2). For each pass, the step loads the start address again and clears the saved navigation in `sessionStorage`. It opens the entry at its start size, then sets the check width.
145. Before the first `open` step, the walk waits a maximum of 30 seconds for the app and collection to load. It logs `slow load: MS ms before "NAME"` after a wait of more than 3 seconds. When an `open` step throws, the walk allows 8 attempts with 500 ms between attempts. If the eighth attempt fails, the walk reports the page that did not open and goes to the next entry.
146. The page walk uses musicindex ADR 0065 R-FIT-5. It exits with status 1 on an R-FIT-3 fault or a page that did not open. Run these commands with the walk harness at the repository root:

     ```sh
     TMPDIR=$PWD/.studio-dev/walk/tmp .studio-dev/walk/build.sh
     .studio-dev/walk/run.sh pages .studio-dev/walk/setup-pages.py .studio-dev/walk/steps-pages.json
     ```

     `steps-pages.json` contains `[{"pages": "tools/pages.json"}]`. The setup gives a podcast, a playlist, a track and three live shows (pending, live and ended). It also gives a connected app with a feed grant and its writes.

### The Sheet List And Sheet Walk

147. `tools/sheets.json` lists each sheet, dialog, popover and menu, with its name, source component and drive-ui steps. Add each new entry in the commit that adds the component. `crates/api/ui-tests/sheet-list.test.mjs` finds each component with a `<dialog` in `crates/api/ui/*.js`. It requires a `source` that starts with the file name and names the component. The gate runs this test. The review examines menus, popovers and dialogs that a component gets from a second component.
148. The sheet step `{"sheets": "tools/sheets.json", "data": NAME}` opens only entries of that data condition. An entry that needs data outside the default setup names its condition in `data`. The default `walk` includes the person from the tutorial walk of [ADR 0076](../archive/adr/0076-an-op3-switch-on-feed-settings.md).
149. For each sheet and each check width (390 px and 761 px), the walk loads the start address again. It clears saved navigation so that the pass starts at Overview. It waits for the app and retries an open step as in item 145. It opens at the start size before it sets the check width. A sheet available only through a narrow control needs a narrow start size.

     With `"openAtWidth": true`, the walk opens at the check width. Left panel entries need this because the panel leaves the page and closes its sheets at 760 px or less. Their open steps work at each width, for example through "Destinations".
150. The walk checks the selector in `panel`. Its default is `dialog[open]`. A menu entry names `.sort-menu`. An entry fails if its panel does not open.
151. The walk uses the width check of musicindex ADR 0077 R-SHEET-2 item 3 and the fit helpers of musicindex ADR 0065 R-FIT-5. The overflow and overlap checks apply to controls in the sheet. A nested dialog has its own entry. A box that clips its content fails the check. A text ellipsis is permitted. On a fault the walk exits with status 1 and gives the message of musicindex ADR 0077 R-SHEET-2 item 5.
152. The walk harness is in the Git-ignored folder `.studio-dev/walk`. A new computer needs a copy. Each condition other than `walk` has its own setup and steps files there.
153. The `collections` condition runs the example binary from `crates/desktop/examples/walk_collections.rs`. The setup requests it with the file `walk-collections` in the data folder. The example puts the walk data in the collection "main", adds a second collection and gives the API a `CollectionsPlace`. The `studio-desktop --data-dir` behavior follows [ADR 0385](0385-collections-and-account-transfer.md) item 12.
154. The full sheet walk runs the sheet step for each data condition with its own setup. It passes when each entry opens and there is no fault of musicindex ADR 0065 R-FIT-3 or musicindex ADR 0077 R-SHEET-1.

     ```sh
     .studio-dev/walk/sheets-all.sh
     ```

     The script prints `NAME exit=STATUS` for each condition. It exits with status 1 if a condition fails.

### The Fit Check Before A Candidate

155. Before a candidate, use one commit for the walk binary, the page walk and the full sheet walk (items 146 and 154). After both walks pass, record one line `Fit walk: pass at SHA` in `docs/releases/VERSION.md`. SHA has 7 to 40 hexadecimal characters. [ADR 0387](0387-process-packages-and-releases.md) items 27 to 29 give the other rules for the notes.
156. Before its first change, `tools/release-candidate.sh` calls `tools/check-fit-walk.sh VERSION COMMIT`. COMMIT is the commit of the tag, or `HEAD` if the tag does not exist. The check refuses a missing, duplicate or malformed line, or a SHA that does not identify a commit. SHA must be COMMIT or its ancestor. No file under `crates/api/ui/` can differ between SHA and COMMIT.
157. The error message names the owning section and gives the correction. Run both walks on a commit after the last change under `crates/api/ui/`. Add the line to the notes file and commit that file.
158. The check skips candidates `0.1.0-rc.1` through `0.1.0-rc.39`. Their notes have no such line.

## Rejected Options

- Inset a bottom sheet at narrow widths. The sheet spans the window and its content keeps the window margin.
- Keep the sheet entries inside the walk code. A separate JSON list lets other walks use the entries.
- Give collections two footer rows. One row gives access to one subject.
- Put collection management in the switch sheet or in a row menu. Settings owns management, and the sheet has room for the restart notice.
- Use an icon for **Review**. The label tells a new user what to select before a write.
- Put podping action icons in the line. The icon would make the purpose of the button unclear.
- Use tab icons or a tab to open the outline. Icons do not give clear names, and the outline is a separate page in the stack.
- Use a native select or an overlay for the file host picker. A native select cannot give the second line, and the sheet can clip an overlay.
- Run the full walks in the commit gate. The long walks belong before a candidate.
- Use a manual reminder alone for a candidate. A release can miss a walk when no task requests it.
- Invalidate a fit check for a change anywhere in the repository. The UI folder is the scope of the release check.

## Open Points

- After deployment, the operator uses the quieter editor bar for one week of work on releases. Do these steps on a computer and an iPhone:
  1. Turn on "Quieter editor bar" and select **Save**.
  2. Open a release with no changes. The bar shows no **Undo**, **Redo**, draft status or **Versions**.
  3. Change a field. **Undo**, **Redo** and the draft status show.
  4. Open **⋯** and select **Versions**. The sheet "Earlier versions" opens.

  After one week, the operator decides if the trial replaces item 33 for all users or ends.
- In the desktop app, open a feed page with a long status text. **Versions** and **Review** stay at the right edge.
- After deployment, open a release and a part of it on the iPhone. Back, the home button and the title button show in sequence. Touch the home button once. The root page "Studio" opens. Open a part again and touch Back. The release shows.
- In the desktop app, use **Choose Folder…** with a typed folder in the first-run sheet. Check the system dialog's start folder and the selected value.
- On each available desktop system, check theme persistence, the tray, file drop, download, audio and quit during a slow write. Install a new version over the old one. Check that the collection and vault remain available.
- Start the installed Arch app from the application menu. Make sure that the app icon shows in the window list.
- On the iPhone after deployment, check the Settings tab select menu. Open a release with no notice of a change from outside. **Versions** is a circular icon button, and **Review** shows its label. The page head has no **Read Again** button. Open **⋯** at the end of the feed name. The menu stays inside the window and shows "Refresh".
- On the iPhone after deployment, open a release. Touch **⋯** at the end of the feed name, then "Tracks and Sections". The outline opens. After a write that Music Index has not read, the notice shows **Dismiss**, then **⋯**. Open the notice menu. It shows **Check Again**, then **Send the Podping Again**.
- On an iPhone, scroll the feed tabs with a finger and select a tab by touch. Check "Copy the Feed Address" by pasting the address into a different app.
- On an iPhone and in a narrow desktop app window, check "Open on musicindex.org". The link opens in a new browser tab on the iPhone and in the system browser on the desktop.
- On the server, select "I run a label" as a new user. Connect a file host in step 2. Give an artist name in step 3. Write the two pages through Review. See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) and the [operator human checks](../runbooks/operator-human-checks.md).
- Check the desktop save notice and **Show in Folder** in the app. See Desktop items 10 and 12 in the [operator human checks](../runbooks/operator-human-checks.md).
- In the Linux desktop app, press Ctrl+Z in an editor text field. The page undoes the edit. Repeat on a page with no undo history. The text field undoes the edit. See [ADR 0375](0375-undo-and-changed-fields.md) item 3.
- The track head delays the first field until about 570 px at a width of 390 px. See observation 206e in the [UI findings](../reviews/2026-11-23-ui-findings.md).

## How This Decision Is Checked

- `crates/api/src/tests.rs` checks the local access refusals, background tokens and the start folder for the system dialog. `crates/api/src/dropped.rs` checks token access and one-time file reads.
- `crates/api/ui-tests/shell.test.mjs`, `narrow-root.test.mjs` and `collectionlist.test.mjs` check the panel, feed tabs, narrow navigation and switch sheet model.
- `crates/api/ui-tests/inbox.test.mjs` checks the sequence of the bottom group and the Inbox icon and count.
- `crates/api/ui-tests/rootbuttons.test.mjs` checks the control sequence, the accessible name "Destinations" and navigation history.
- `crates/api/ui-tests/destinations.test.mjs` and `words.test.mjs` check destination icons, type dots, headings and "file host".
- `crates/api/ui-tests/pages.test.mjs`, `changemark.test.mjs` and `settingsdraft.test.mjs` check tiers, tabs, change counts, the Settings draft and refusal conditions.
- The tier test gives the full correction when a lower tier follows a higher tier. Its first assertion for an unknown tier omits the tier value and the instruction about sequence. Tests for individual pages and tabs also compare sections with fixed lists.
- `crates/api/ui-tests/quietbar.test.mjs` and `feed-buttons.test.mjs` check the bar parts, button attributes, draft status and page menu items.
- `crates/api/ui-tests/outsidecheck.test.mjs` and `narrow-root.test.mjs` check the write notice menu actions and their position.
- `crates/api/ui-tests/menu.test.mjs` checks menu alignment, start focus, wrap and the items that do not get focus.
- `crates/api/ui-tests/welcome.test.mjs` checks the start sheet picker. `crates/api/ui-tests/people.test.mjs` checks the People save notice.
- `crates/desktop/src/lib.rs` checks the default port and data folder lock. `crates/desktop-app/src/main.rs`, `links.rs` and `quit.rs` check the binary name, desktop file, data folder, external links and quit choices.
- `crates/api/src/work.rs` checks the write count when a write ends, fails or panics. It checks the upload count from the first part until the upload ends. It also checks the two-minute idle limit. `tools/release_desktop.py installers` checks the AppImage plugin list.
- The gate checks page and sheet list coverage. The page walk checks each destination. The full sheet walk checks each data condition. The candidate script checks the notes line and the walk commit. For a page that does not open, the driver reports `ADR 0329: the page "NAME" did not open. Correct its "open" steps in PATH.`
- For the negative width check at 390 px, set the width to `min(760px, 100vw - 32px)`. Keep the narrow sheet at the bottom left. The walk must exit with status 1 and give the width message.
- For the negative padding check at 390 px, use the full window width and set the header right padding to 12 px. The walk must exit with status 1 and give the inner padding message. See musicindex ADR 0077 R-SHEET-2 item 5.

Before each commit, the main session examines screenshots at 1280 px and 390 px in Dark and Light for the applicable visual checks below.

- At 1280 px and 390 px in both themes, examine the left panel and root page with each destination current. Check the collection row and switch sheet with one and two collections. Check that "Manage Collections…" opens Settings, tab Data.
- At each width and in each theme, examine the feed and track tabs and the heading of the first release tab. Examine the release and artist heads, the editor bar and the **⋯** menus.
- At 390 px, the artist page has the **Versions** icon and the **Review** label. The editor bar omits the draft status that the head shows. The head has no **Read Again** button. Open **⋯**. It stays inside the window and shows "Refresh". At 1280 px, **Versions** shows its label.
- At 390 px with touch, open the release page menu in each theme. The menu opens inside the window. "Tracks and Sections" comes first and opens the outline. At 1280 px, the page head has **⋯**.
- At 390 px, the "no reply" notice shows **Dismiss**, then **⋯**. The podping line has no button. Open the notice menu. It stays inside the window and shows **Check Again**, then **Send the Podping Again**. At 1280 px, the podping line shows the address.
- At 390 px, open "Edit a Wallet" from the person's wallet row. Check window width, 16 px padding and access to every field with vertical scroll only. Check **Live Shows** at 390 px with a long show title. The page fits and each state is visible.
- In the start sheet, check the closed picker and its menu with one and three file hosts. Make sure that the scroll area of the sheet does not cut off the open menu. Select a host type and check the form. Do these checks at 1280 px and 390 px in each theme.
- With three connected file hosts, press Tab to move focus to the picker. Press Down, Down and Enter. The picker selects the second file host. Repeat the keyboard sequence on a different Studio menu, such as the People sort menu. Examine the selection.
- At 1280 px and 390 px in both themes, examine each Settings and person tab. Include a tab with an unsaved change. Use `$edges()` in `tools/drive-ui.mjs` to check group edges. Change the UI scale and lock time, go to a different Settings tab and select **Discard**. Repeat with **Save**.
- On Linux, scroll a page in the desktop app. No page text shows through the toolbar. See Open Points for checks that need a person.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0214 | 1 → 59, 2–3 → 140, 4 → 138, 5 → 147, 6 → 148, 7 → 149, 8 → 150, 9–10 → 151<br>Consequences → 59, 138, 140, 149, 152–154 |
| ADR 0242 | 1–2 → 19, 3 → 14, 17, 19, 21, 4–5 → 19, 6 → 21 |
| ADR 0305 | 1–53 keep their numbers. 54 → 51, 54. 55–134 keep their numbers.<br>Consequences → 11, 62, 69, 101, 103, 115, 119 and the checks |
| ADR 0317 | 1 → 33, 37, 2 → 33, 3 → 54, 4–5 → 33, 6 → 37, 54 |
| ADR 0319 | 1–2 → 135, 3 → 136, 4 → 137, 5 → 50, 54, 6 → 50, 7 → 54, 8 → 44, 9 → 39, 54, 10 → 54 |
| ADR 0329 | 1–6 → 141–146 in sequence. 7–10 → 155–158 in sequence. 11 → 147. 12 → 145, 149. 13 → 149. 14 → 153. 15 → 154, 155.<br>Consequences → 141, 147, 152, 155 |
| ADR 0337 | 1–6 replaced by [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) items 6 to 9 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 1 to 4, 7–8 → 139<br>Consequences → 139 |
