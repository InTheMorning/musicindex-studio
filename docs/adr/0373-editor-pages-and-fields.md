# ADR 0373: Editor Pages And Fields

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0028](../archive/adr/0028-summary-lines-and-one-open-entry.md), Summary lines and one open entry.
- Supersedes: [ADR 0063](../archive/adr/0063-one-switch-hides-a-feed-from-apps.md), Hide from apps.
- Supersedes: [ADR 0157](../archive/adr/0157-the-page-tabs-are-a-segmented-control.md), Segmented tabs.
- Supersedes: [ADR 0197](../archive/adr/0197-the-tabs-and-the-field-rows-follow-the-editor-column.md), Tab and field fit.
- Supersedes: [ADR 0268](../archive/adr/0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md), Track support links and recommended music.
- Supersedes: [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md), Track tabs and person profile.
- Supersedes: [ADR 0306](../archive/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md), Payments and credit fields.
- Supersedes: [ADR 0309](../archive/adr/0309-a-support-link-needs-an-address.md), Required support link address.
- Supersedes: [ADR 0312](../archive/adr/0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md), Release field groups.
- Supersedes: [ADR 0313](../archive/adr/0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md), Feed section and track groups.
- Supersedes: [ADR 0314](../archive/adr/0314-each-group-is-its-own-block.md), Group blocks.
- Supersedes: [ADR 0318](../archive/adr/0318-the-shell-and-the-editor-pages.md), Shell and editor pages.

## Context

Studio shows feed, track and person values in editor pages. Tabs and section headings tell the user where to find each value.
The available space can change with the window width, the left panel and the UI scale.
The core applies the rules for feed data. The editor shows the current values and sends the user's changes.

## Decision

### Destinations And Navigation

1. [ADR 0383](0383-catalog-and-overview.md) items 27 to 44, 59, 134, 146 and 148 to 150 give the top destinations, Overview, the filters and the rules for earlier addresses. Overview fills the content area and is the start page. An Overview tile has a minimum width of 140 px. At 390 px, each full row holds two tiles.

   An empty collection opens "Welcome to Studio" ([ADR 0381](0381-the-start-and-the-add-pages.md) item 1). Studio has no placeholder page. No page shows "Select a feed".
2. The bottom group stays at the bottom of the left panel at each window height, also while the outline shows. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 14 to 32 give the group, its variants and its icons. [ADR 0386](0386-the-inbox-and-link-requests.md) item 7 gives Inbox. A server shows "Unlock Studio" when the vault is locked and "Lock Studio" when it is open. **Unlock Studio** opens the unlock sheet ([ADR 0363](0363-the-server-sign-in-and-sessions.md)).
3. The left panel shows one view at a time. An open release or playlist shows its outline. With no outline, the panel shows the Catalog tree. [ADR 0383](0383-catalog-and-overview.md) items 51 and 112 and [ADR 0376](0376-shell-navigation-and-page-fit.md) items 38 to 45 give the outline. In the wide outline, "‹ Catalog" opens the publisher page that opened the release. If the release opened from another destination, that row restores the tree with the same open rows.

   The album outline shows each track by number and title, in track sequence, then "Add tracks". The outline head shows the state mark of the open release ([ADR 0376](0376-shell-navigation-and-page-fit.md) item 40). An editor section change keeps the outline sequence (musicindex ADR 0028 R-PAGE-1). The outline head opens the first feed tab. Each track row opens its track page.
4. At 760 px or less, Studio uses one stack. It has no drawer or shell menu button. The root page "Studio" shows the destinations, in the same sequence as the wide left panel. The root page has the color of the left panel and the bar has the color of the other bars. "Studio" is below Overview in the stack and has no Back control.
5. The bar starts at the content margin with the navigation controls of musicindex ADR 0080 R-NAV-2 and R-NAV-3. Desktop uses the icons `‹ ›`. Touch uses a circular `‹` button with the accessible name "Back". At 760 px or less, each page other than the root has Back, Forward with a mouse, the home button, then the title button. The home button has the musicindex mark and the accessible name "Destinations". It follows the navigation controls with the bar space.

   The title button uses the title area. Each button adds the root page with `history.pushState`. Back returns to the page the user left, and Forward has no next page. The home button shows only at narrow width on pages other than the root. Studio shows no edge indicator. See musicindex ADR 0080 R-SHELL-2, R-TITLE-1 and R-TITLE-2.
6. At 760 px or less, the feed bar has two rows. The first row has the navigation controls, home button and title button. The second row has the draft status, "Versions" and "Review" in that sequence. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 33 and 37 give the circular `history` icon and the rule for a status that also shows in the page head. The bar keeps its other controls. The "Quieter editor bar" trial follows [ADR 0376](0376-shell-navigation-and-page-fit.md) item 37.
7. At 760 px or less, one tap on a feed opens its feed page. On a release or playlist, the outline opens from the page head menu **⋯**, as [ADR 0376](0376-shell-navigation-and-page-fit.md) items 39, 44, 50 and 54 specify.

   The stack is Overview, the feed page, the outline page and a part. Back goes down one level. The outline page has the color of the left panel. The first menu item is "Tracks and Sections" on a release and "Sections" on a playlist. A publisher feed keeps the tree page and has no outline.

### Tabs And Field Rows

8. Page tabs use musicindex ADR 0051 R-SEG-1. The tray has the `fill-soft` fill. At widths where the tray fits, each segment has the same width. An unselected segment has no fill of its own and uses the muted text color. The selected tab has the gradient, inner edge, top highlight, text color and semibold weight of R-SELECT-1. It has `aria-current="page"`.
9. A Studio control that selects one view of the same content uses the same segmented look. This includes the "Simplified" and "Detailed" views of Review and the filters of Overview. Sort menus and rows of the left panel keep their own controls. See [ADR 0383](0383-catalog-and-overview.md) items 29, 35, 146 and 148 for Overview. Studio copies `tokens/tokens.json` from `../musicindex-assets` without changes ([ADR 0374](0374-interface-components.md) item 3).
10. Each segmented control has one Tab stop, the selected segment. Left and Right move focus between segments and wrap. Home and End move focus to the first and last segments. Enter or Space selects the focused segment. The focus keys keep the current selection. The elements keep their roles and use `aria-current` or `aria-pressed` for selection.
11. Studio measures the available width in the editor column again when that width changes. It measures labels in the page font at the current UI scale. The equal segments fit when each can hold the longest label on one line with 4 px at each side.

    At a width where they cannot fit, Studio shows one select menu, subject to item 12. A segment label stays on one line. The menu and the segments show the same tabs and counts. The feed check has its own control ([ADR 0388](0388-feed-check.md) items 19 and 69).
12. At 760 px or less, feed and track tabs use one row that scrolls horizontally (musicindex ADR 0051 R-SEG-1 item 9). Each segment has the width of its label plus 12 px at each side. The row has no scroll bar. The row brings the selected tab into view when the page opens and after each selection. Keyboard focus also brings a tab into view. When the page opens or Reduce Motion is on, the row moves without animation.

    An edge with a segment out of view has a 32 px fade. A mask gives the fade. A row that fits has no fade. Person pages and Studio Settings use the select menu at that width.
13. The closed select menu has the width of its longest label, with padding and the chevron. Its left edge aligns with the page content. The open list uses the native platform list with its keyboard and screen reader behavior. At narrow width, the closed menu uses the selected look of musicindex ADR 0051 R-SELECT-1 item 6. It shows the selected label. Its chevron has the text color.
14. In each group 560 px wide or wider, a field row puts the label to the left of the value. In a narrower group, the label goes above the value. This applies to each row with a label column and a value column. A check finding puts its action below its text when its group is narrower than 560 px. The group width determines the layout.

### Sections And Summary Lines

15. A page starts with identity, then content, then payments and credits. The settings that users set one time come next, and the technical facts come last. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 61 to 70 give the tiers and their guard. `crates/api/ui/pages.js` gives the current section sequence and tier for each page. The page renders from that list.
16. A section with groups gives each group its own block. Each group heading uses the markup of a section heading and goes above the block. If the group has a hint, the hint goes between the heading and the block. A grouped section has no heading of its own. Its groups keep their field sequence and share the tier of the section. A section with a flat field list has one block below its heading.
17. Each list entry shows one summary line with its most important values. In a group narrower than 560 px, the second value goes on a line below the first value. The user opens an editable entry through its summary line. Only one entry in each list can be open at a time. If one entry is open, it closes when the user opens a different entry. An added entry starts open.
18. An editor section that the user does not change on each visit starts collapsed. The summary line tells what the section contains, for example the number of persons or a share bar. The control that the user uses most comes first in an open group.
19. These disclosures use `details`. Each `details` element is a list entry with a `name` or a section with the class `disclosure`. All entries of one list share one `name`. The browser keeps at most one entry of that list open.

### Release And Feed Fields

20. The first section of a release has tier `identity`. Its first group, "This release", has Title, Kind, Artwork, Description, Website and Explicit, in that sequence.

    The second group, "Artist and label", has the select menus Artist, Label and Publisher, in that sequence. The group hint is "Links to other pages". "Release alias" follows Artist. The alias section starts closed. If the draft's `itunes:author` differs from the artist page title, it opens with that text ([ADR 0381](0381-the-start-and-the-add-pages.md) items 42 to 45 and 51).

    The page head shows the release kind when Studio knows it. A release with no known kind has no type label ([ADR 0376](0376-shell-navigation-and-page-fit.md) item 48). On a release, the section "Tracks" follows the two groups on **Release**. It lists each track, then "Add tracks" ([ADR 0381](0381-the-start-and-the-add-pages.md) item 36). See [ADR 0381](0381-the-start-and-the-add-pages.md) items 40 and 41 for the "Kind" menu and its immediate save.
21. The first field section is flat on a playlist, on a publisher page and on an album that is not a release. That section has tier `identity`. Its field sequence is Title, the author field, Nostr profile, Artwork, Description, Website and Explicit. The author field is "Artist" on an album, "Author" on a playlist and "Name" on a publisher page.

    "Explicit" comes last in each flat field list. On a release it comes last in "This release". The flat list on a podcast has Title, Author, Artwork, Description, Website, Categories, Show type and Explicit. See [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 19 to 21.
22. The "Feed" section has tier `setup`. Its first row is "Hide from apps". On a release, "Nostr profile" precedes that row. The fold "Feed facts" follows that row on each feed page.

    On a publisher page, the fold "Feed facts" is in **Settings**. On each other feed page, it follows "Hide from apps" on the first tab. The fold starts closed ([ADR 0376](0376-shell-navigation-and-page-fit.md) item 51). The first tab has no row for Payments, Credits or Settings. Playlist tracks stay on **Tracks** ([ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 5).
23. "Nostr profile" holds the key of the feed, as [ADR 0378](0378-credits-and-nostr-keys.md) items 2 and 32 specify. The artist key belongs on the artist page and in the artist's credit. Studio does not propose the artist page key for the release feed.
24. The core models channel and item `itunes:explicit`, `itunes:owner` with `itunes:name` and `itunes:email`, and `itunes:keywords`. It also models `managingEditor`, `webMaster` and `podcast:season` with its `name`. [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 25 to 29 give the hosted position rules. A read and a write without an edit keep the same bytes.
25. For these fields, Studio writes only the values that the user sets. A feed without `itunes:explicit` keeps that state until the user sets its switch. Apple requires the tag. A new track gets no `podcast:season`. Work on the `itunes:category` editor is deferred.
26. The UI sends `true` or `false` for "Explicit". At draft save, the core compares the sent value with the draft value. It does the same for GUIDs and track numbers.

    For a changed switch value, the core starts with the draft text. It removes whitespace from the start and end. It compares the remaining text with `yes` and `no` without regard to case. For a match, it writes `yes` or `no` with the same first-letter case as the draft. Otherwise, it keeps the `true` or `false` value that the UI sent. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 15.
27. Studio keeps the typed text with spaces at the ends removed. It accepts text in `managingEditor`, `webMaster` and the owner email field even when the text is not an email address.
28. The album, playlist and publisher pages have the channel "Explicit" switch. The Settings tab opens "Feed settings". On those pages, "Language" appears only in "Feed settings". That page also holds "Keywords" and "Owner" with "Owner name" and "Owner email". "Editors" has "Managing editor" and "Webmaster". Keywords, Managing editor and Webmaster each have one text field.

    [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 92 to 94 give the conditional "Lock against import" section and **Remove the Lock**. [ADR 0372](0372-artwork-and-file-fields.md) item 60 gives "OP3 statistics".
29. In the narrow feed head, [ADR 0383](0383-catalog-and-overview.md) items 66, 68, 77 and 84 give the type, path, status, address and position of **Add**. At narrow width, only a feed page with a role has a status line in its head. Each other feed page shows the draft status in the bar, subject to item 6. A page with no menu items has no **⋯** button. The tab row holds only tabs.

    At each width, "Feed address" is the first row of "Feed facts". It shows the public address with the class `mono` and `data-fit-allow-break`. With no public address, it shows "—".

### Visibility In Apps

30. The core models channel `itunes:block` as text. It models each channel `podcast:block` with its text and `id`. A read and a write without an edit keep the same bytes. The tree preserves item block tags.
31. A feed is hidden when `itunes:block` or a `podcast:block` without an `id` says `yes`. The comparison ignores letter case and spaces at each end. A block for one platform leaves the feed's general visibility unchanged.
32. The editor gives one switch labeled "Hide from apps". Checked means hidden. The switch has no text that changes with its state. The hint says "Apps and directories do not list a hidden feed. The feed stays at its address."

    On sets `itunes:block` to `Yes` and each `podcast:block` without an `id` to `yes`. The core adds either tag if it is missing. Off sets the existing tags to `No` and `no`, respectively. Off adds no tag. Neither action removes a tag or changes a block for one platform.
33. The collapsed "Advanced" row follows the switch only when the feed has a block for one platform. It has one check box per such block to set `yes` or `no`. The UI uses the routes and `hidden` response of [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 16, 18 and 19.
34. A hidden feed's release list row shows "Hidden from apps". Review shows "This feed is hidden. Music Index and the apps do not list it." when the hidden draft has a change to write. [ADR 0369](0369-review-and-write.md) item 16 gives the Review row for a change of visibility.

### Tracks And Artwork

35. The track head and its notices stay above the tabs. Each tab shows one section. The tab sequence is Track, Credits, Lyrics, Payments and More. Track payments have their own section without a disclosure group ([ADR 0376](0376-shell-navigation-and-page-fit.md) item 53).

    Each section in `pageSequence('track')` names its tab. The same function gives tabs from sections for tracks, person pages and Studio Settings. `pageTabs` in `shell.js` gives the feed tabs.
36. The track view includes the open tab and starts on **Track**. A tab change on the same track of the same feed keeps the draft without the leave question. Back and Forward follow the same rule. The track tab with unsaved changes shows the number of changes ([ADR 0375](0375-undo-and-changed-fields.md) item 39).
37. The tab **Track** has one `identity` section. Its group "This track" has Title, Artwork, Description, Publication date and Explicit, the switch for item `itunes:explicit`. "Explicit" is last, as on a release (item 20). Its group "Files" has the audio file with its player and "Properties", then the music video (`podcast:alternateEnclosure`). The groups use the block layout in item 16.
38. "Publication date" stays on **Track**. The buttons are **Clear**, **Use the Release Date** and **Now**, in that sequence. **Use the Release Date** shows when a release date is available. It sets the exact release date without a time difference between tracks. [ADR 0371](0371-tracks-audio-files-and-dates.md) items 54 to 59 give the hint, **Open the Track**, calendar, hour and minute menus, buttons and time zone. Items 8, 9 and 11 of that ADR give duration under "Properties", editable through "Advanced".
39. The tab **More** holds the "Identity" row. "Identity" holds the experimental "Disc" fields "Disc number" and "Disc name" for `podcast:season` and its `name`. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 18 to 21.
40. The track "Credits" menu has "Use the release credits" and "Credits for this track". "Use the release credits" removes all item `podcast:person` entries after confirmation. The inherited state says "This track uses the release credits."

    "Credits for this track" shows the People control of the release. It starts with a copy of the release credits, including the Nostr keys, because item credits replace channel credits. When the release has no credits, "Credits for this track" starts with one open, empty credit. [ADR 0378](0378-credits-and-nostr-keys.md) item 15 gives the role menu.
41. The "Lyrics" section edits a list of `podcast:transcript` entries. Each has an address, a type, a language and a "Captions" check box for `rel="captions"`. The file picker and drop accept lyrics files with extensions `.srt`, `.vtt`, `.txt`, `.json` and `.html`.

    The picker uses **This Release**, **File Hosts** and **This Computer**. See [ADR 0372](0372-artwork-and-file-fields.md) items 21 and 24 to 27. Uploads go to the release folder, as image uploads do. See [ADR 0372](0372-artwork-and-file-fields.md) for file fields.
42. Each album and track edits its list of `podcast:image` entries in its Artwork sheet ([ADR 0372](0372-artwork-and-file-fields.md) items 11 and 14). Each entry has an address from the file picker, accessibility text (`alt`), purpose and dimensions. When the user selects an image, Studio reads width, height and type. Studio gives the ratio and selects a near ratio from its list, for example `16/9`. The user can change each value.
43. The artwork purpose check boxes are `artwork`, `social`, `canvas`, `banner`, `publisher`, `circular` and `poster`. Studio preserves each other purpose token in the feed.

### Payments And Support Links

44. Each UI text for the tab or page of `podcast:value` uses "Payments". The page section heading is "Payments". This includes a release, a publisher feed and a playlist. See musicindex ADR 0085 R-WORD-2. [ADR 0376](0376-shell-navigation-and-page-fit.md) item 46 gives the tabs of each feed type and their sequence.

    The page ID stays `recipients` and the route names stay the same. The ID3 frame name stays `TXXX:Podcast Value Routes`.
45. The Payments page is at most 560 px wide. A share segment and its percentage immediately show a tooltip with the name, percentage and raw share, as musicindex ADR 0080 R-VALUE-1 item 3 specifies.
46. On each feed with support links, including a podcast, "Support links" follows payments on **Payments**. The tab **Credits** of a release or publisher feed holds only "People". `pages.js` gives the section positions and maintains the tier sequence.

    Feed `fundings` changes count on **Payments**. Track `fundings` changes count on **Credits**. Changes to `podroll` and `license` count on **Settings**. See [ADR 0375](0375-undo-and-changed-fields.md) item 39.
47. A track has a second menu, "Support links", after its credits on **Credits**. Its values are "Same as the release" and "Support links of this track". The inherited state says "This track uses the release support links." A track without item `podcast:funding` inherits the release links. Track links replace the release links for that track.
48. "Support links of this track" copies the release links into the track. It shows the list and **+ Add a support link**. When the release has no support links, "Support links of this track" starts with one open, empty support link. "Same as the release" removes each item `podcast:funding`, after confirmation when the track has links. Reuse `Fundings` and `FundingSheet` with the item path. The path lets an address error mark the correct field.
49. A support link needs its `url` on the feed and on each track or live item. A missing address, an empty address or an address with only spaces gives one Stop, `no_support_address`, per link. The title is "{place} has no address", for example "Track 1 · Song · Support link has no address". The reason is "A support link needs an address. Type the address, or remove the link." The finding has the model path of the field and no repair.
50. The core refuses a write with a missing support link address. The response is HTTP 422 with code `bad_address`. The error names each place in words and gives each field path. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 2 and 3 and [ADR 0369](0369-review-and-write.md) item 41.

    An empty address field of another kind supplies no address. Its emptiness alone is no address defect. The support link field **Address** has the required mark of musicindex ADR 0111. The shared required mark applies in each Studio form with a required field. See musicindex ADR 0111 R-REQUIRED-1 to R-REQUIRED-4, R-REQUIRED-6 and musicindex ADR 0120.

### Recommended Music

51. Each editable feed has "Recommended music" on **Settings**. This section edits channel `podcast:podroll`. It follows the other feed settings and comes before "License". "Retire and remove" follows "License" as [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 185 specify. Review uses "Recommended music (podroll)". The shared term follows musicindex ADR 0087.
52. The section shows each `podcast:remoteItem` in podroll order. Each row has a position menu and **Remove**. A row has no text editor for the entry. It shows `title`, then `feedUrl` if the title is missing, then `feedGuid` if the address is missing. The row shows the type word when the medium gives one, for example "Playlist". For releases with no known track count, see musicindex ADR 0080 R-WORD-1 item 7.
53. **+ Find Music to Recommend** opens "Find music to recommend". The sheet reuses the playlist picker in whole-feed mode ([ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 5). The search uses `SearchResults` ([ADR 0381](0381-the-start-and-the-add-pages.md) item 55).

    The segments are "Search Music Index" and "My Releases". "My Releases" lists the other feeds of the collection that have a feed GUID. The sheet excludes the open feed by its ID or feed GUID. If the collection has feeds and the filter leaves none, the sheet shows "Your collection has no other feed with a feed GUID." It marks a feed already in the list "Recommended".
54. **Add** keeps the sheet open and writes `feedGuid`, `feedUrl` and `title`, with `medium` when known. A Music Index search result supplies no `medium`. Studio refuses a second podroll entry with the same `feedGuid`. Removing the last entry removes the `podcast:podroll` element.
55. The core gives the Warning `podroll_no_guid` for each entry without `feedGuid`. The title is "Recommended music: entry {n} has no feed GUID". The reason is "Apps cannot find this entry." The Warning permits a write. The link check still examines the podroll ([ADR 0388](0388-feed-check.md) items 39 and 40).
56. With a `feedUrl`, the first repair is **Find the GUID** and the second is **Remove the Entry**. Without it, **Remove the Entry** is the only repair. **Find the GUID** checks the collection first, then Music Index through `GET /v1/feeds/by-url`. It uses the GUID of the match.

    With no match it leaves the draft unchanged. It gives HTTP 409 `no_index_match`, "Studio did not find the GUID." and "Music Index has no feed at {address}." When Music Index does not answer, the error is HTTP 502 `index_unreachable`, "Music Index did not answer." The step is "Studio cannot read Music Index now. Try again."

### Credit Fields

57. A credit summary shows a small picture from "Picture address", the name and the role line. Without a picture it shows the person's initials in that place. The role line keeps "From People" when applicable ([ADR 0375](0375-undo-and-changed-fields.md) item 26). The open credit has the short labels Name, Role, Picture address, Website and Nostr. It uses the picture in the summary without a second picture.

    The field for `podcast:person` `href` is "Website" in each form, in the credit sheet and in Review. See musicindex ADR 0087.
58. A Nostr profile picture proposal shows below "Picture address". Studio shows it only when the field is empty and the profile has a picture. The proposal shows "From the Nostr profile:", a small picture, the address in the muted color and **Use**. The row "Nostr" already requests the profile through `POST /nostr/resolve`. Studio stores no profile. See [ADR 0372](0372-artwork-and-file-fields.md) items 17 and 18 for profile display.
59. For this proposal, Studio puts the Nostr profile picture into the draft only after the user selects **Use**. For the check box of a sheet, see [ADR 0378](0378-credits-and-nostr-keys.md) item 37. The selection saves the address in the draft and changes the summary picture in one Undo and Redo step. The proposal is an edit aid. The core keeps the credit rules, and the UI shows the relay result ([ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 13 and 14).

### People And Websites From Credits

60. The sheet "Check: {name}" has "Websites" below the credits. It gives one check box for each different website, in the sequence of the selected credits. Each row counts only the selected credits with that website, for example "2 credits". The core gives a credit's `href` only when it is a web address. The UI groups identical address text from the core. It applies no address rule.
61. A new website row starts selected. A change to the selected credits or to the menu "Person" recomputes the rows. A row that stays keeps its check state. The sheet omits an address that the selected person already has.

    The sheet gives no check box or website for a credit that the person already has. "More from your feeds" adds one item at a time and adds no website. The user can add that address under "Websites" on **Profile**. See [ADR 0332](0332-people.md) items 30, 40, 53 and 55.
62. **Make the Person**, **Add 1 Item** and **Add N Items** send the selected websites in list order. **Add the Items** is disabled while "Select a person" shows. The core adds only those websites in the same transaction as the other items. A conflict adds no item. An empty selection adds no website.

    For an existing person, the transaction preserves the name, picture and default payment address. **Make the Person** takes the picture from the first selected credit with a valid picture address. That picture shows its credit source, as the website does.
63. If the person has no default website, the selected website with the most selected credits becomes the default. On a tie, the first of those websites in the list wins. The current default stays when the person has a default or the selection is empty.
64. The source of a website is the first feed of the first selected credit with that address. The core records its feed GUID, title and address host. The source line is `From "{title}" on {host}`, as for a value from a linked page ([ADR 0379](0379-the-page-of-a-person.md) items 18 and 21).
65. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 93 to 96 give the person head and tab contents. The section "Profile" has tier `identity`. "Pictures", "Websites" and "Nostr keys" keep their suggestions and rows from linked pages. Each saved Nostr key has its profile, check result, copy button and **Remove**. These rows precede unsaved keys, key suggestions from linked pages and **Add a Nostr Key**. Unsaved picture, website and key changes count on **Profile**.
66. Each picture or website row has **Remove**, **Edit**, then **Make Default** or "Default". **Edit** opens the same field as the add row with the current value, **Cancel** and **Change**. The short address repair applies ([ADR 0378](0378-credits-and-nostr-keys.md) item 53).
67. An address edit keeps its list position and default mark. A changed address clears the source and profile, so the source line is "Added in Studio". The same address causes no change. An address already on a different row gives "This address is already in the list." The address edit stays pending until the user selects **Save** ([ADR 0379](0379-the-page-of-a-person.md) items 8, 9, 15, 23, 37 and 65).

## Rejected Options

- Open every list entry and add a close-all button. The user must scroll past details before reaching another entry.
- Use a second window breakpoint, shorter labels or a full-width closed tab menu. The available column and the longest label can change.
- Style the open tab list in Studio. The native list supplies the platform keyboard and screen reader behavior.
- Scroll to sections of one long track page. A separate panel for each tab keeps the page short.
- Put all the release or track groups in one block. The extra section heading repeats information and separates the heading from its fields.
- Put Artist, Label and Publisher on **Credits**. The first tab identifies the release and its artist.
- Move "Hide from apps" to the content fields or "Explicit" to "Feed". Visibility applies to the feed file and explicitness describes the content.
- Offer three visibility states or a control to add a block for any platform. One switch covers general visibility and preserves existing platform blocks.
- Remove block tags when the user shows a feed again. Keeping the tags records the value explicitly.
- Use "Support links" above the payments or put "Recommended music" and "License" first in Settings. The primary content of each tab goes first.
- Write a support link without an address or remove it during write. A link needs an address and the user selects what to remove.
- Use the artist key as the release key. The release key identifies its own feed.
- Give a credit picture a separate use button without a preview. The proposal shows the picture before the user selects it.
- Repeat the person's keys in the head or use a new source label after an address edit. The existing key group and source label cover those values.
- Add a website check box to each "More from your feeds" action. Each row already performs one action at a time.

## Open Points

- In the desktop app, decrease the width from wide to approximately 760 px. Check that the menu replaces the segments before a label breaks. Check the native list for each tab. Check that the field labels are above the values.
- In the desktop app, open a feed with a long status. Check that **Versions** and **Review** stay at the right edge. See Desktop item 16 of the [operator human checks](../runbooks/operator-human-checks.md).
- After deployment, check the Settings tab menu on the iPhone. Check the narrow bar, **Versions**, the outline menu and the tab row. See Server items 6 to 8 and 21 of the [operator human checks](../runbooks/operator-human-checks.md).
- In a narrow desktop app window, check that "Open on musicindex.org" opens the system browser. See Server item 21 of the [operator human checks](../runbooks/operator-human-checks.md).
- The operator visual check of the state mark above the track list remains open. Open a release with a change from outside. Check its Warning cloud and the state in the accessible name of the outline head. See note 14 of the [walk notes](../reviews/2026-11-15-walk-notes.md).
- At 390 px, the first track field starts near 570 px. In the open release list, the label "Add a Recipient" takes two lines. The bar text "No edits in Studio" also takes two lines. See finding 206 of the [UI findings](../reviews/2026-11-23-ui-findings.md).
- The sheet "Check: {name}" does not offer a picture for selection. Whether to offer pictures remains open ([finding 78](../reviews/2026-11-23-ui-findings.md#finding-78-a-picture-from-the-credits-says-added-in-studio)).
- The quieter editor bar trial still needs a decision after one week with real releases. See Server item 25 of the [operator human checks](../runbooks/operator-human-checks.md).
- The operator visual gate for the combined "Hide from apps" row in Review remains open. See note 10 of the [walk notes](../reviews/2026-11-15-walk-notes.md).
- The operator visual check of keyboard focus on the Review segments remains open. See note 13 of the [walk notes](../reviews/2026-11-15-walk-notes.md).
- The operator visual gate for "Kind" on the first tab remains open. See note 7 of the [walk notes](../reviews/2026-11-15-walk-notes.md).

## How This Decision Is Checked

- `crates/api/ui-tests/pages.test.mjs` checks section tiers, track and person tabs, grouped release and track fields, and the date position. It checks section order on **Payments** and **Settings**, feed and track tab counts, and group block markup. It checks that the source of `ChannelFields` contains no "Language".
- `crates/api/ui-tests/shell.test.mjs` checks tab fit and fade conditions, segment focus keys, outline destinations and earlier Overview addresses. It checks that `isTabChange` identifies a tab change on the same track and feed. It also checks panel and tile order, vault rows, the hidden flag, and Forward availability. It checks that `releasesList` has no sort, letters or view controls.
- `crates/api/ui-tests/narrow-root.test.mjs` checks the narrow stack and the placement of the tab row and menu. `rootbuttons.test.mjs` checks the bar control sequence, "Destinations", the root action and its effect on navigation history.
- `crates/api/ui-tests/feed-buttons.test.mjs` checks the exception for a repeated status, the **Versions** attributes and the narrow page menu. `quietbar.test.mjs` checks which controls the trial shows, its stored setting and the position of **Versions** in the page menu.
- `crates/api/ui-tests/destinations.test.mjs` checks six destination icons. It checks that the source of `LeftPanelFooter` and `RootPage` contains no `dot` word. `inbox.test.mjs` checks the Inbox icon. `words.test.mjs` rejects "Value Routes" in UI text. `shell.test.mjs` checks the label "Payments" on release, artist and playlist tabs.
- `crates/api/ui-tests/credits.test.mjs` checks the track credit and support link choices in the model and the values in a credit summary. It checks that a release with no support links supplies one empty track link and ends inheritance.
- `crates/api/ui-tests/people.test.mjs` checks website selection, the request bodies, person address edits, pending person changes per tab and the Nostr picture proposal. That file and `review.test.mjs` check the label "Website" for a credit.
- `crates/api/ui-tests/playlist.test.mjs` checks the values from recommendation picks, duplicate GUIDs and removal of the last entry. `searchresults.test.mjs` checks that modules with a Music Index search route reference also contain `SearchResults` markup.
- `crates/api/ui-tests/review.test.mjs` checks the recommendation label, the visibility row, and the Review segment markup and keyboard handler. `listing.test.mjs` checks which platform blocks the UI lists. `feed-rules.test.mjs` checks that `listing.js` exports no `isHidden`, `withHidden` or `withPlatformBlock`. `text-styles.test.mjs` compares CSS text sizes with the tokens.
- `crates/core/src/feed_check.rs` checks the Stop for a missing feed or track support link address and the Warning and repairs for a podroll entry with no GUID. `crates/core/tests/feed_check_repair.rs` checks the collection match, the Music Index proof and removal of the last entry.
- `crates/api/ui-tests/artwork.test.mjs` checks the purpose tokens and a near image ratio. `picker.test.mjs` checks lyrics drops. `explicit.test.mjs` checks how the switch reads explicit values.
- `crates/core/src/media.rs` checks the five lowercase lyrics extensions and the forms `.SRT`, `.VtT`, `.TXT`, `.Json` and `.HTML`. `crates/core/tests/corpus.rs` checks that a read and a write without an edit keep the same bytes.
- `crates/core/src/people.rs` checks the selected websites, their source and the default choice. `crates/core/tests/edits.rs` checks the block tags and their preservation. It checks the read and edit of the elements in item 24 and their insertion without a hosted file. It checks hosted position for channel `itunes:explicit` only. `crates/core/tests/pipeline.rs` checks the channel and track switch values at draft save.
- `crates/api/src/tests.rs` checks the listing routes, write refusal with an empty support link, Music Index GUID repair and `details` markup. It checks HTTP 409 and an unchanged draft after no GUID match. It checks HTTP 502 for a Music Index error. It checks that saving an empty track credit list keeps the channel credits. It checks the absence of the placeholder, lyrics filters and preservation of an unknown artwork purpose token.
- Walk the feed page and **Settings** in both themes. Use widths of 390, 761, 900, 1000 and 1280 px. Keep the left panel open at wide widths. At 761 px, check the tab menu width and left edge. Check that the field labels are above the values. Check the narrow tab fades and keyboard focus.
- Use the fit walk at 390 and 761 px. Include the Feed Check sheet.
- At 800 and 1280 px in both themes, examine the album tabs. Check keyboard focus. Make one screenshot with the tabs beside the musicindex.org scope control.
- Walk the hidden album in both themes and at 390 px. Check the switch, "Advanced", the release list mark and the Review notice.
- At 1280 and 390 px in Dark, check each release and track group heading above its own block. Check that no section heading precedes the first group heading. At desktop width and at 390 px, check the section sequence on album, publisher, playlist, Settings and track pages. At 1280 px, check the "Feed" row sequence on a release, artist page and playlist. Check that `$edges()` finds no content at a group edge.
- In Light and Dark, check the album "Explicit" switch and the other channel fields. Include a check at 390 px. Check the track switch, credits, two lyrics entries and "Disc". Check the album artwork after image selection.
- At 1280 and 390 px in both themes, open each tab of a track with many credits. Change the draft. Change the tab. Select Back.
- At 1280 and 390 px in both themes, check the "Websites" group in "Check: {name}". On a person page, check **Profile** with pictures, websites and keys. Then check **Credits**. Check a website row during an edit. Make a person with a selected website. Confirm that the website shows on **Profile**.
- At 1280 and 390 px in both themes, check both menus on the track tab **Credits**. Check "Support links" below payments and "Recommended music" before "License". Check an open credit and a closed credit, with and without a picture. Check the Nostr picture proposal before and after **Use**.
- In both themes, check the required support link address mark and Stop. Check the recommendation picker and the missing-GUID Warning with both repairs. Use the feed check sheet for the findings.
- Start Studio with a collection that has feeds. Check that Overview opens. Open a feed and its outline. Check the footer in short and tall windows.
- At 390 px, select Back on Overview. Check that the root page opens. Check the feed and outline stack and the page menu. See the phone checks in Open Points.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0028 | 1: 17. 2: 17, 19. 3: 17. 4: 18. 5: 18. Consequences and invariants → 17, 19. |
| ADR 0063 | 1: 30. 2: 31. 3: 32, 33. 4: 32. 5: 32, 33. 6: 34. 7: 30. Revised line → 32. Consequences and invariants → 32. |
| ADR 0157 | 1: 8. 2: 8. 3: 11, 12, 13. 4: 9. 5: 10. 6: 9. Uses → 8 to 10, 12. |
| ADR 0197 | 1: 11, 12. 2: 11. 3: 11. 4: 13. 5: 13. 6: 14. 7: 14. 8: 14. Consequences → 11, 12, 14. |
| ADR 0268 | 1: 47. 2: 47. 3: 48. 4: 48. 5: 51. 6: 52. 7: 52. 8: 53. 9: 54. 10: 53, 54. 11: 54. 12: 51. 13: 51. 14: 55. 15: 56. 16: 56. 17: 55. Consequences → 47, 51, 54. |
| ADR 0281 | 1: 35. 2: 35. 3: 8, 11, 12, 36. 4: 36. 5: 35. 6: removed. 7: 60. 8: 60. 9: 61. 10: 62. 11: 63. 12: 64. 13: 61. 14: 62, 63. 15: 65. 16: 65. 17: 65. 18: 65. 19: 65. 20: 66. 21: 67. 22: 66. Consequences → 35, 61 to 63. Item 6 only removes an obsolete sentence. |
| ADR 0306 | 1: 44. 2: 44. 3: 46. 4: 46, 51. 5: 51. 6: 47. 7: 47, 48. 8: 15, 46, 51. 9: 46. 10: 57. 11: 58. 12: 58. 13: 58, 59. 14: 59. Uses → 44, 46, 50, 57 to 59. Invariants → 44, 59. |
| ADR 0309 | 1: 49. 2: 49. 3: 50. 4: 50. Consequences → 49, 50. |
| ADR 0312 | 1: 16, 20, 22. 2: 15, 20, 22. 3: 16, 21. 4: 20. 5: 20, 22. 6: 23. 7: 23. 8: 57. 9: 57. 10: 57, 59. Consequences → 15, 20, 57. |
| ADR 0313 | 1: 22. 2: 16, 20, 22. 3: 21, 23. 4: 20, 21. 5: 15, 20, 21, 22, 23. 6: 16, 37. 7: 38. 8: 35, 37. Consequences → 20 to 22, 37. |
| ADR 0314 | 1: 16. 2: 16, 20. 3: 16, 20, 37. 4: 15, 16. 5: 16, 21. Consequences → 16, 20, 37. |
| ADR 0318 | 1: 1, 2. 2: 1. 3: 1. 4: 1. 5: 1. 6: 2, 3. 7: 3, 44. 8: 3. 9: 3, 35. 10: 5. 11: 4, 5. 12: 6. 13: 1, 2, 4. 14: 7, 29. 15: 45. 16: 24. 17: 24. 18: 25. 19: 26. 20: 27. 21: 28. 22: 20, 21, 22, 25, 28. 23: 39, 40, 41. 24: 41. 25: 42. 26: 42. 27: 43. 28: 25. 29: removed. 30: 15. 31: 15, 20, 21, 22. 32: 20, 21, 22. 33: 16, 21. 34: 28. 35: removed. 36: 22. 37: 28. 38: 35, 37, 38, 39. 39: 38. 40: 15. 41: 3. Consequences and invariants → 1 to 7, 15, 25, 26. Item 29 gives a scope exclusion. Item 35 gives only historical start values. |
