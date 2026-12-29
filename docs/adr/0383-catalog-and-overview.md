# ADR 0383: Catalog And Overview

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md), Release Lists and Catalog Rows.
- Supersedes: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md), Deep Folders, Same GUIDs, Artist Pages and a Closed Node.
- Supersedes: [ADR 0344](../archive/adr/0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md), Add a Group to an Artist Page.
- Supersedes: [ADR 0345](../archive/adr/0345-catalog-and-overview.md), Catalog and Overview.
- Supersedes: [ADR 0358](../archive/adr/0358-a-feed-of-the-collection-stores-its-other-roles.md), Other Roles in the Collection.

## Context

Overview shows the collection and gives access to drafts and notices. The Catalog tree shows the publisher feeds and their links. A publisher page shows the feeds below it and the releases it lists. Studio uses feed roles and links to calculate this structure. A change of the Catalog stays in drafts until the user reviews and writes it.

## Decision

### Releases And Publisher Feeds

1. A release is a music feed (`music`) or a playlist (`musicL`). A publisher feed links to a release with the checks of [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 5.
2. The channel `remoteItem` in the publisher feed has the medium of the release, `music` or `musicL`. The release names the page in a `remoteItem` with `medium="publisher"` in `podcast:publisher`.
3. Studio reads roles from the two kinds of channel item (item 7). A role set change can change the `rel` of these items (item 24). See [ADR 0369](0369-review-and-write.md) item 18 for an entry with no medium.
4. The playlist page keeps "Linked artist and label pages" ([ADR 0381](0381-the-start-and-the-add-pages.md) item 51) at tier `details`. Publisher pages offer collection playlists as releases.

### The Role Set Of A Feed

5. The known roles, in sequence, are `artist`, `label`, `hosting`, `curator`, `producer`, `host`, `author`, `network` and `sponsor` (musicindex ADR 0097 R-ROLE-1). The collection set also holds other roles, such as `studio` or `record label`. See item 140 for their form.
6. The collection keeps the set and its status, inferred or confirmed. It keeps the set in `feeds.publisher_roles` with the known roles first, then the other roles in alphabetical sequence. It uses the form of item 22. The schema stays the same. Earlier sets of known roles read as before.

    An earlier Studio reads only known roles. If it changes the set, that set loses other roles and the links keep their other values.
7. Studio uses `rel_set` and `rel_roles` of musicindex-lib (Stophammer ADR 0049 §6). A comma divides a comma list. White space divides a list with no comma. A value in a comma list can contain a space. Studio converts each role to lowercase before it identifies known roles and other roles.

    If the set is unconfirmed, Studio infers all known and other roles from the channel `remoteItem` entries with `medium="music"` or `medium="musicL"`.
8. When the user selects a set or Studio records it for a link change, the set becomes confirmed. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 4.
9. A collection from before [ADR 0082](../archive/adr/0082-a-publisher-feed-has-a-set-of-roles.md) keeps its recorded role as a confirmed set of one role.

### The Type Label And The Dot

10. The core supplies the type label and dot color name of each publisher feed. It uses `agreed_values_label` of musicindex-lib for the full set. This also applies to a row from Music Index (musicindex ADR 0158 R-AGREED-2 items 1 to 3). The label lists the known screen words in the sequence of item 5. It then lists the other roles in alphabetical sequence, with a capital first letter. It separates the words with " · ", as in "Label · Publisher" or "Label · Host · Studio".

    A feed with no role shows "Feed". The core supplies the screen word for each other role. The UI uses those values.
11. The dot takes the color of the first role (item 19). A set with no known role uses the muted text color of the theme. An RSS word supplies neither a style name nor a class name (musicindex ADR 0158 R-AGREED-2 item 5). The UI fills the dot if `roles_linked` is true, or if `roles_confirmed` is true and the feed has no link. Other dots are hollow, including the dot for a feed with no role.
12. The list pages, panel, page head, publisher section title and found feeds use the same type label. A row cuts a long label at the end of the line, as it does a long title.
13. The Role field offers "Artist" for `artist`, "Label" for `label`, "Publisher" for `hosting`, and "Custom" for each other set. "Custom" shows the known role check boxes, then the text field "Other roles". The user can enter one role or a comma list. The hint reads "A role that is not in the list, for example studio. Put a comma between two roles." When the user leaves the field, Studio applies its value. The core puts the value in the form of item 140.

    The new publisher feed sheet offers "Artist", "Label" and "Publisher". A change that moves a page follows items 121 to 131.

### The Screen Word Of The Role `hosting`

14. The role `hosting` shows as "Publisher" or "published by". Its `rel` stays `hosting`. The role `host` shows as "Host". See musicindex ADR 0097 R-WORD-15 and [ADR 0376](0376-shell-navigation-and-page-fit.md) for File hosts.
15. Use the role words of musicindex ADR 0102 R-WORD-4, including "Published by {name}" and "Self-published". "Publisher feed" is a technical name. A screen does not use it as the name for all feeds with roles. Code names can stay. R-WORD-4 item 8 gives the limit on tests of role words.
16. A role-free feed shows "Feed", even where musicindex ADR 0102 R-WORD-3 item 4 would give "Publisher". A technical view can show `podcast:publisher`. A set that contains only other roles still gives a role label (item 10).

### The Levels Come From A Link

17. The level roles, from highest to lowest rank, are `hosting`, `label`, `curator` and `artist` (musicindex ADR 0097 R-ROLE-8). Credit roles and other roles make no level. The first level role in item 5 gives the feed's rank.
    - For this comparison, A and B must link to the same release in the collection. Feed B goes below feed A if A's link has a level role above each level role in B's link. A link without a level role makes no level. A kept link (item 104) can also put B below A. A role set alone makes no level.
    - If two releases put each feed below the other, the feed of higher rank goes above. With equal rank, neither feed goes below the other because of these links.
    - A feed with `artist hosting` has artist rank. Its link with `hosting` to another artist's EP can put that artist below it.
18. The top headings are "Publishers", "Labels", "Curators", "Artists", "Other roles" and "No role", in sequence. "Other roles" holds feeds that have roles but no level role. "No role" holds feeds with empty sets. A change of other roles moves no page between level headings.
19. The first role is the first known role in item 5, or the first alphabetical other role if there is no known role. The core checks for this role on both sides of a link. It checks the publisher's channel `remoteItem` and the release's `podcast:publisher` link.
20. The core calculates `roles_linked` for each feed list read. The collection does not store it. When it is true, the Role section says "The feed and its releases give the same role."
21. When no link gives the first role on the two sides, `roles_linked` is false. Item 11 then gives the dot.

### The Roles Of Each Link

22. Each side writes its own `rel`. Selected roles are a subset of the feed set (musicindex ADR 0097 R-ROLE-7). Known roles come first in the sequence of item 5, then other roles in alphabetical sequence. Separate roles by a space when they contain no spaces. If one role contains a space, use ", " between roles. Give one role with a space a trailing comma, as in `record label,`.
23. A new link gets each level role of the set, subject to musicindex ADR 0097 R-ROLE-7 items 2 and 4 and item 88. A new link gets a credit role only when the user selects it for that link. The user can remove a role from one link. The sheet "Roles on {release}" shows the known roles of the page, then its other roles, with a check box for each. It offers **Cancel** and **Save**. **Save** requires one or more selected roles.

    A change applies only to that link. See [ADR 0369](0369-review-and-write.md) items 19 to 22 for Review of both sides and [ADR 0381](0381-the-start-and-the-add-pages.md) item 48 for `role_taken`. The notice shows that error's next step, as for `bad_address`.
24. A set change adds new roles to each link and removes the roles removed from the set. A role that the user removed from a link stays off that link. A new role cannot give the release a second page of that role. See [ADR 0381](0381-the-start-and-the-add-pages.md) item 48 for the exception and the fold of releases that keep their page.

    Studio applies the change to both sides in Review. Each side keeps its own values outside both the old and new sets. Studio does not copy values between sides.
25. The set holds the roles from its links and the roles that the user selects. Existing `rel` values outside the set can remain as in item 24. An Inbox claim follows [ADR 0386](0386-the-inbox-and-link-requests.md) item 5.
26. For each release, the core gives `publisher_link_roles` in the sequence of `publisher_ids` (item 46). Each role list combines the roles from the two sides. The UI uses the result without reading `rel`. Each feed rule stays in the core as in [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md).

### Overview

27. Overview is the first row in the left panel, before "Catalog". It is the start page and uses the icon of Releases. An empty collection starts on "Welcome to Studio".
28. The rules for the former Releases destination apply to Overview where this decision gives no specific rule. This includes feed checks on open. Add feeds is a page of Overview. An empty collection can import an account on Welcome or Overview. Remove from Collection opens Overview. Item 51 gives the outline.
29. Overview shows these parts in sequence.
    - The title "Overview" and **+ Add**.
    - One line of counts for the full collection. Count each page once at its first role heading. For example, "1 publisher · 1 label · 1 artist · 1 curator · 4 releases · 3 playlists". Here a release means an album, EP or single with medium `music`. Playlists count separately. Zero counts stay hidden.
    - The notices for "No artist yet", "No curator yet" and "Not written ({N})", in that sequence. The plural texts are "{n} releases have no artist yet.", "{n} playlists have no curator yet." and "{n} pages and releases are not written." For one release, use "1 release has no artist yet.", "1 playlist has no curator yet." or "1 page or release is not written." Each notice shows only when its count is positive. Each notice opens its list page (item 43). The core gives the draft state of each feed. One model counts each feed with `draft_state` equal to `new` or `changed`. The unwritten notice, its list and the Overview bar use this model (item 96).
    - The same-GUID notice, in the same style and only with a positive count (item 146).
    - The search field and segmented filters All, Releases and Playlists. All is the default. The filters have no count (musicindex ADR 0098 R-LIST-17).
    - The feed parts of items 32 to 36.
30. The search field has the placeholder "Search the collection". A tile shows if its title or the name of its artist, label or curator page contains the search text. The comparison ignores case.
31. The core gives `release_date` from the draft, or from the last file that Studio read. For an album it uses the earliest readable item `pubDate` (`pub_date_time`, musicindex R-DATE-1 item 1). For a playlist it uses channel `pubDate`. Without a readable date, the value is `null`. Studio gives a new playlist its channel `pubDate` in its first draft. Review shows the change, and the write keeps the value.
32. Overview shows releases, then playlists, then "Podcasts" ([ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 16). The release headings start with label pages that hold releases, in Catalog sequence. "Independent" follows for releases with an artist page and no label page. "No artist yet" follows for releases with neither page.
33. Each label and "Independent" has an artist heading for each applicable artist page, in Catalog sequence. A release with a label page and no artist page goes under the label's "No artist yet" heading.
34. For each album, use the first linked artist page in Catalog tree sequence. Exclude the artist page from the label choice. Use the first remaining linked label page in that sequence. Read the role sets of the pages for this placement. Only playlist placement on Overview uses `publisher_link_roles`. Each album shows once in the release part.
35. Each heading puts the newest release date first. Compare the date instants. Put undated releases last. Sort releases of the same instant and releases without dates from A to Z. Overview has no "Sort" menu, reversed sequence, view icons or letter bar.
36. The playlist part has a heading for each page that holds a playlist (item 56), in Catalog sequence. A playlist shows below each page that holds it. The "No curator yet" heading holds the playlists of item 59. Each heading uses item 35.
37. Each heading shows its name and tile count. The name of a label, artist or curator heading opens its feed. "Independent", "No artist yet" and "No curator yet" have no destination. The subheadings of item 33 are one accessible heading level below those of items 32 and 36.
38. A release or playlist tile shows its art, title and release date. The tiles fill the page width at 1280 px and 390 px, with a minimum tile width of 140 px. A tile opens its feed. A list page row shows art, title, artist or curator, type, track count, release date and draft status. A row opens its feed. These tiles and list page rows have no **⋯** menu.
39. Releases shows only releases. Playlists shows only playlists. Search shows only matching tiles. An empty heading stays hidden. If there is no match, the page says "Nothing has “{text}”."
40. The session navigation record keeps the Overview filter and search. The Overview address has no query. An earlier address with `sort`, `reversed` or `view` still opens Overview.

### The Catalog Panel

41. The panel uses "Catalog" as its heading and accessible name. Its tree shows the publisher, label, curator and artist structure. The page of a linked feed shows its releases (item 69).
42. The panel shows Overview and the Catalog tree, then "No artist yet", "No curator yet", "Other feeds" and "Podcasts" when applicable. Publisher feeds open from the tree. Show "No artist yet", "No curator yet" and "Other feeds" only when the group holds one or more feeds.

    "No artist yet" holds albums in the set of item 148. "No curator yet" holds playlists in the set of item 59. "Other feeds" holds feeds that Studio does not edit and excludes podcasts. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 16.
43. Each group row opens a list page. "No artist yet", "No curator yet" and "Other feeds" use the rows, order and search of items 38, 35 and 30, with no filters. Items 148 to 150 give the artist groups and actions. "Podcasts" opens its podcast list (see item 42).

    "Not written ({N})" lists the unwritten publisher pages first, in Catalog sequence. Each other unwritten feed follows in the sequence of item 35. The notice and the Overview bar open the list (items 29 and 96). It uses the rows of item 76, with page types such as "Elijah Lied · Artist". A row opens its page for **Review**. Item 99 gives the bar's Undo.
44. The tree holds publisher feeds. A feed with no feed above it has a top row under its heading. Top rows go A to Z in each heading.

    An artist with a feed above it also has a top "Artists" row if one or more releases have no link to any direct parent. If all its parents are labels, these releases show under "Independent" on Overview. Both rows open the same page and show its selection. Item 134 gives the scope of this rule.
45. The core feed list supplies direct children and parents as `child_ids` and `parent_ids`. B is directly below A when B is below A and no feed C is below A with B below C. More than one feed can be directly above it. For an artist, the core also supplies `top_release_ids` and `release_ids_by_parent` for the releases of item 44 and the releases it shares with each parent. The UI displays the lists. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) for the division of feed rules.
46. The core supplies `release_ids` and `publisher_ids`. A link on either side counts. A page gives the IDs of its collection releases in channel sequence, then the IDs of releases that only name it. A release lists the pages of its `podcast:publisher` in feed sequence, then pages that only list it. The Catalog reads the draft first, then the copy in the release folder, then the written copy. The first open of a page does not change the Catalog.
47. A row with direct children or a playlist link of items 56 and 57 has an expansion button before its title. Its accessible name is "Open {name}" or "Close {name}", and it gives `aria-expanded`. An open row shows the direct children by rank, then A to Z. Each depth adds 16 px. A feed below two feeds shows under both.
48. A tree row has art, dot, title and a count. It ends with **⋯**, named "More for {name}".
    - The count has words and uses the size and color of a summary line below the title. The screen reader text gives the title first, then the count line. Include the applicable state of item 49. The count's hover text repeats the line.
    - The `hosting` role counts pages below it. A different level role counts releases. A feed without a level role also counts releases. The curator count is the playlist count when curator is the first level role. With both kinds of count, put pages first, as in "1 artist · 1 album".
    - Release counts follow musicindex ADR 0085 R-WORD-9. Use albums, EPs, singles and playlists in that order, at most two kinds, then "· {n} more". Examples are "1 album · 5 singles" and "21 singles". If a release has no known kind, give the total, such as "2 releases". The core supplies each kind and track count.
    - Page counts use role words in rank sequence. Examples are "2 artists" and "1 label · 2 artists".
    - Omit zero counts. An empty row says "no pages" for `hosting`, "no playlists" for curator or "no releases" for another role.
    - "No artist yet", "No curator yet" and "Other feeds" keep their counts on the title line. Examples are "9 releases", "2 playlists" and "1 feed".
    - An artist row below a parent counts only the releases it shares with that parent. Its top row counts only the releases of item 44.
49. Row marks follow [ADR 0370](0370-changes-from-outside-and-merges.md) items 46 to 48. A tree row's marks cover its feed and its releases, even with the row open. Child rows have their own marks. The group rows of item 48 cover the feeds they hold. For the "Changes not written" pencil menu, see [ADR 0375](0375-undo-and-changed-fields.md) item 41.
50. A feed with multiple level roles has one rank, from its first level role. Subject to item 44, it has one row in each place. Its page shows the groups and add rows of its level roles, highest rank first. Its page actions use its rank (item 86).
51. Selecting a row opens the feed and sets `aria-current`. The tree keeps its open rows. A release or playlist has an outline. Its row "‹ Catalog" returns to the tree with the same rows open where the outline shows that row. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 38 and 39 for the outline and its narrow navigation. A publisher feed has no outline.
52. A feed with multiple direct parents shows a second line. Under a label it says "Also on {names}" for the other labels. With no other label it says "Also published by {names}" for the other publishers.
53. A release row on a page has an "Also on" note for linked feeds outside that page's ancestors and descendants. For example, "Also on Some Label".
54. At 760 px or less the panel is a page of the stack. A row opens its feed. The root controls return to the tree as in [ADR 0376](0376-shell-navigation-and-page-fit.md) items 14 and 39.

    A phone has no drag and drop. The menu **⋯** gives each change that a drag can make. Each function works from the keyboard. Each drag has the same moves in a menu. See [ADR 0374](0374-interface-components.md) item 5.
55. An open page row shows its linked curator playlists in item 72 order, before child page rows. Each applicable page shows the playlist. The playlist row shows art, dot, title, "Playlist" and the marks of item 49. It has no drag handle, count or menu. It opens the playlist without becoming the current tree row. These rows change only a curator row's count.

### The Playlists Of A Curator Link

56. A playlist shows below a page if their link contains `curator` in `rel`.
57. One side is sufficient. The role can be in the playlist's `podcast:publisher` link or in the publisher channel's `podcast:remoteItem`.
58. The page's role set has no effect on this placement. A curator page needs the link of item 56.
59. "No curator yet" holds playlists with no curator link. A playlist with only an artist link also goes there.

### The Art Of A Row

60. Each publisher row shows 28 px art before the title, including in the narrow panel.
61. The feed cover supplies the art when available. Without it, the row uses the different covers of its releases. Show one cover as supplied, or two or more in a 2 by 2 mosaic in the logo shape (musicindex ADR 0021 R-ART-3 item 2). With no cover, the logo shape uses the first role's color.
62. The only type dot sits at the bottom right of the art (musicindex ADR 0038 R-DOT-3). Its ring uses the panel color, or the bottom of the fill on the current row.
63. The publisher page head shows 40 px art from item 61 with its type dot (musicindex ADR 0038 R-DOT-4).

### The Feeds That Studio Does Not Edit

64. An unsupported feed page gives the type and the cause. For example, "This feed has the type “video”. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed."

    For a podcast without a writable host, it says "This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it." See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 11. For an incorrect medium, the notice of [ADR 0388](0388-feed-check.md) items 58 to 66 takes its place. With no host, that notice has no menu.
65. The hero shows the feed cover. The browser loads the cover from its HTTPS address. See [ADR 0372](0372-artwork-and-file-fields.md) for artwork reads.

### The Page Of A Publisher Feed

66. The head shows art, title, type, place in music words and **⋯** when it has items. The address opens the feed file. Its copy button copies the address. There is no second control that opens the file.

    At 760 px or less, one block holds the art, a small type and path line, and the title with **⋯**. "read-only" or "deleted from its file host" follows the type when applicable. The next line shows the music words and draft status. It wraps for long names.

    At 760 px or less, the head shows no feed address. The menu **⋯** has "Copy the Feed Address" when the feed has a public address.

    At each width, Settings has "Feed address" in the fold "Feed facts".
67. The head shows the state of the feed of that page only. It uses the text and marks of a release tile. Examples are "No edits in Studio" and "Saved, not written". Drafts of linked releases do not change the status.
68. Above 760 px, the path above the head lists the feeds above the page on one line. It uses " › " between names. Each name opens its page. A feed with no parent shows "Top level".

    Use the path of the selected tree row. From another page, use the direct parent of highest rank, then A to Z. That parent is the page above for items 90 and 103.

    At 760 px or less, use noninteractive path text in the small line of item 66. With no parent, use "top level".
69. The groups of each level role show even when empty.
    - Publisher shows "Labels and artists published here", then **+ Publish a label** and **+ Publish an artist**. That role alone gives no Releases group.
    - Label shows "Artists on this label" with **+ Sign an artist**, then Releases with **+ Link a Release**.
    - Curator shows Releases with its playlists and **+ Link a Release**.
    - Artist shows Releases with **+ Add release**.
    - A group for a different role shows only with rows and has no add row.
70. An empty group says "Nothing published here yet.", "No artists on this label yet." or "No releases on this page.", as applicable.
71. The body row **+ Add release** on an artist page is the action **+ Add a Release** in [ADR 0381](0381-the-start-and-the-add-pages.md) item 25. Items 33 and 34 of that ADR give the release form and the artist parent. If Studio cannot write the page, open the new release form at once. Otherwise open "Add releases to {artist}" with these parts in sequence.
    - The search field "Name" with the field list. It filters the collection releases and searches Music Index.
    - "Same artist name", with selected releases that Studio can write, from the set of item 148, whose author matches the page name as in item 149.
    - "In your collection", with the other such releases, initially clear. The two groups do not show when no such release exists.
    - "On Music Index", with the feeds of the type `music` and `musicL` as check boxes. A selected row stays when the search text changes. A release that the collection can write is not in this group. A release that the page lists shows "On this page" and cannot be selected.
    - **+ Make a new release**, which opens the form with that artist as the parent.
    - "The selected releases go on {artist}." With a selection from Music Index, a second line comes: "The owner of {title} must confirm this link. Until then, apps show a claim." For more than one such release, the line starts with "The owner of each release from Music Index must confirm the link."
    - **Cancel** and **Add {n} Releases** or **Add 1 Release**. The primary button is unavailable with no selection.

    A release with an artist uses the Artist field (see [ADR 0381](0381-the-start-and-the-add-pages.md) items 42 and 47).

    The add rows come last in Releases. **+ Link a Release** opens "Release" and **Add the Release** in place. It shows only when an eligible collection release exists. Put the notice for addresses with a space and its button at the top of the group. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 7. A link error shows below the group.
72. Releases is the only release list on a publisher page. The UI has no "Linked releases" section or `releases` section in `pages.js`. The list uses the sequence of item 46. It has no "Sort" menu, reversed sequence or view icons.

    Above 760 px, a movable row has a handle at the left. The drag starts there and shows an accent insertion line at the drop position (musicindex ADR 0080 R-LIST-2 and R-LIST-3 item 4.4).
73. A channel row menu offers **Move to the Top**, **Move Up**, **Move Down** and **Move to the Bottom**, in sequence. It omits moves that leave the row in place. The phone and keyboard use these moves. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 139 for menu keys. Next comes a divider when there are moves, then **Change Roles…** if the release is in the collection and Studio can write the page. This opens the sheet of item 23.

    **Remove from This Page** is last and destructive. When there are only the two actions, a divider separates them. When removal is the only action, it has no divider.

    **Remove from This Page** removes the link from the draft of the page. For a collection release, Review writes both sides. See [ADR 0369](0369-review-and-write.md) items 19 to 22. Removal of an outside entry changes no other feed.
    - A group with one channel row or a page that Studio cannot write offers no drag or moves. The removal action stays. The role action uses the conditions above.
    - A release that only names the page follows the channel rows, with "⚠ {page} does not list it yet". It has no handle. Its only menu action, **Add to the List**, puts it first in the channel (item 75).
    - A channel entry outside the collection keeps its place. The row shows a blank cover, the entry title or address, and "Not in your collection". It has the applicable handle, moves and removal action. It opens no page and has no role action. When the collection has an outgoing link for the entry ([ADR 0386](0386-the-inbox-and-link-requests.md) item 22), the row also shows "Waiting for the owner" with **Ask to Confirm…**, or "Confirmed on {date}".
74. A move can move any release entry of the channel, including an entry outside the collection. Each other channel entry keeps its position. **Move to the Top** puts the release before every other release entry. The move is one draft save with Undo and appears in that feed's diff. It stays outside the Catalog change set. See [ADR 0375](0375-undo-and-changed-fields.md) items 1 to 7 for draft Undo.
75. A new link goes first among the release entries of the publisher channel. This includes creation on an artist page, **Add the Release** and changes to a release field. The user can move it after the add. For a removed link that the user adds again, follow [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 30. For the sequence on the release, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 9.
76. A group page row shows dot, name, type and number of releases or pages, with **⋯** (item 86). A release row shows art, title, type, track count, release date and draft status. Its link roles appear in one line. A curator playlist uses the same row, handle and menu.
77. The page head's **+ Add** menu offers no Release on a publisher or label page. Publisher offers Artist and Label below itself. Label offers Artist below itself. A role of equal or higher rank is unavailable. At 760 px or less, **+ Add** goes at the end of the first group heading. With no group, it keeps its own row.
78. The page keeps no sort in the navigation record or address.

### The Add Sheet

79. **+ Sign an artist**, **+ Publish an artist** and **+ Publish a label** open the Add sheet. Its title is "Sign an artist to {label}", "Publish an artist on {publisher}" or "Publish a label on {publisher}". It starts with "Search", with the placeholder "Name".
80. The sheet has these groups in sequence.
    - "In your collection" lists writable pages of the selected role or with no role. It excludes each descendant of the sheet page, including indirect descendants. The core refuses those pages. A row shows a check box, name, type or "No role", release count and place in music words. At the start, no row is selected. Search filters the rows.
    - "On Music Index" searches for the role of the sheet. It uses "Publisher feeds on Music Index" and "Releases on Music Index". The collection group above takes the place of the group "In your collection" in [ADR 0381](0381-the-start-and-the-add-pages.md) items 63 to 68. A selection follows those items and puts the new page below the sheet page (item 104).
    - "New" gives **+ Make a new {artist or label} page**, with the typed name in quotes when present. It opens the form with the role and name, and the new page goes below the sheet page. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 24 to 27, 33 and 34.
81. A selected page with no role gives a notice. The notice is "A page with no role gets the role Artist." or "A page with no role gets the role Label."

    A selection on a label says "All releases of the selected {artists or labels} then come out on {label}." On a publisher it says "All releases of the selected {artists or labels} are then published by {publisher}." The hint is "For only some releases, use {action} in the ⋯ menu of the {artist or label}." Use "Change label…" or "Change publisher…".
82. **Sign** on a label or **Publish** on a publisher needs one or more selections. The core gives a selected role-free page the role of the sheet, with the same effect on its feed and links as the Role field. Then it applies items 88 and 89 to each selected page and all its releases, with the sheet page as the destination. The links of other roles stay.

### The Actions Of A Page Use Music Words

83. Each page change sheet asks one question that describes the result for the music. An artist is on a label or independent. A page is published by a publisher or self-published.
84. A page or release with no publisher says "Self-published" or "self-published", including in the Publisher field and publisher sheet. The place of a page uses the link roles of shared releases and the role set of a kept parent link. The core gets the place of a release from the roles of its own links. The API uses the core function `catalog_place` for the place before and after a change.

    Examples include "On Northwind Records, published by Riverside", "Independent, published by Riverside", "Independent, self-published" and "On Northwind Records, self-published". An artist on a label that also publishes it says "On {label}, published by {label}". A publisher with no publisher above it has no place line.
85. The release fields change the artist, label or publisher of one release. The release row has no actions for these changes. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 42 to 47 and 51.
86. The Catalog row menu starts with **Open**, then the page actions below. It ends with **Retire or Remove…** after a separator, as in [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 186.
    - An artist on a label has "Change label…" and "Go independent…".
    - An artist with no label has "Sign to a label…" and the publisher action.
    - A label has the publisher action.
    - The publisher action is "Change publisher…" if a publisher is above the page, or "Choose a publisher…" otherwise.
    - Publisher and curator ranks have no page actions.
87. The page action determines the sheet and its button.
    - "Sign to a label…" or "Change label…" asks "Which label releases {name}?" with **Sign** or **Change Label**.
    - "Go independent…" gives "Make {name} independent" and **Go Independent**.
    - "Change publisher…" or "Choose a publisher…" asks "Who publishes {name}?" with **Change Publisher**.

    The sheet shows "Now" with the place in music words. A sheet that chooses a page has a search and starts the list with "New", even when pages exist. Its row is "+ Make a new label page" or "+ Make a new publisher page". "Labels" or "Publishers" follows. "Publishers" starts with "Self-published".

    One row can be selected. Each page row shows a dot, name and the publisher of the label or page count of the publisher. The current page above the page of the change has "now". The new page form opens with its role. After creation, return to the sheet with the new page selected and keep the other choices. After cancellation, return with the choices as before.

    Each release has a check box. The list title is "Releases on the new label", "Releases with no label after the change" or "Releases that change publisher". For each changed part, show "After: {part}: {now} → {after}" from the core preview, with item 97 words. For example, "After: Publisher: self-published → Doerfel-Verse".

    The sheet shows "Changes {N} releases." It names the unselected releases that keep their place. For example, "{titles} keeps its label." or "{titles} keep their publisher."

    When a page selection is necessary, show "Select a label." or "Select a publisher." If the links stay the same, show "Nothing changes. Select a different one or a release." and disable the button. "Go independent…" has no pages, "New" group or page selection hint.
88. The action changes each selected release. The other releases keep their links.
    - Sign or change label removes the old label and publisher roles. It adds the selected label and the one publisher that follows it ([ADR 0381](0381-the-start-and-the-add-pages.md) items 44 and 45).
    - Go independent removes label roles, keeps publisher roles and adds no link.
    - Change or choose publisher replaces the publisher role. "Self-published" adds no publisher. The label roles stay.
    - Keep each curator link and the link to the page of the action. Retain the page's first level role and remove the roles that the action removes. On a label page, keep each artist link.
    - The new link gets only `label` or `hosting`, as named by the action (musicindex ADR 0097 R-ROLE-7 item 4). Review writes both sides as in [ADR 0369](0369-review-and-write.md).
89. The same operation changes kept links, including for pages with no release. Sign, change label, and change or choose publisher replace kept links of the selected role with the selected page. "Self-published" removes the publisher kept links. Go independent removes the label kept links.
90. The initial selection holds releases linked to the page above (item 68). In the tree, use the parent of the row whose menu opened. If no release links to that parent, select all the releases on the page.

### Each Change Waits For Review

91. A Catalog change writes no file. The changes of items 82, 88, 89, 103 and 151 and the release field changes use one open Catalog change set until Write or Discard. It includes each changed draft with outcome "changed". If a new step changes a feed that Studio already wrote from this set, the next write includes that feed again. See [ADR 0377](0377-recipients-wallets-and-splits.md) items 67 to 77 for change sets.
92. Before the first link change, the core keeps each affected draft. It also keeps each kept link that the change adds or removes. Discard restores the kept links. For draft restoration and its exceptions, see [ADR 0377](0377-recipients-wallets-and-splits.md) item 70. A page made from the sheet stays after Discard.

    After Discard of a Catalog change set, return to the open feed page if that feed still exists. Otherwise open Overview.
93. Studio stops the change if an affected feed is in another open change set. The sheet says "{name} has changes to write. Write or discard them first." for each such feed. Its button opens that change set.
94. Studio changes no draft if an affected feed is read-only. The sheet says "Studio cannot change {name}. It is read-only." for each such feed. **Add a File Host** opens File hosts and **+ Add a File Host**.
95. After a Catalog change, the sheet closes and the page keeps its position. Studio does not open Review or show a notice. See item 132 for the release-field question.
96. While a change set is open, the bar shows "{N} changes not written" with **Review**. N is the number of feeds that Review writes. For the exception for a changed draft outside the change set, see item 120. The Catalog panel has no count or Review button of its own.

    For one feed the bar shows "1 change not written". With no open change set, the bar gives the draft status of the current feed. When no change set is open, Overview shows "{N} not written" and **Review** if the count in item 29 is positive. This **Review** opens "Not written ({N})".
97. **Review** of the Catalog change set opens "Changes in the Catalog". It starts with "What changes", then "Feeds that Studio writes", **Discard** and **Write**.
    - "What changes" shows a page or release only when its place changes. A page that is only a publisher shows by name alone when the set writes it. It has no place above it.
    - Each row gives only changed parts, on separate lines. Use "Artist: {now} → {after}", "Label: {now} → {after}" or "Publisher: {now} → {after}". An absent label gives "none", and an absent publisher gives "self-published". Join multiple names with "and".
    - A page row gives its type after the title, for example "The Doerfels · Artist". See [ADR 0377](0377-recipients-wallets-and-splits.md) item 85 for a release type.
    - Releases go below their artist when the artist is in "What changes". The closed fold is "{n} releases of {artist}" or "1 release of {artist}". A release with no artist row there stays a separate row.
    - "Feeds that Studio writes" keeps every feed that the change set writes.
    - The core gives `catalog_changes` with the row type, artist page ID and changed parts with names before and after. The UI groups and formats this data. The page head and "Now" keep the music words. Only "After:" in a Catalog sheet lists the changed parts.
98. The title for a move of one page is "Move {name} to {page}". For more than one, it is "Move {N} artists to {page}" or "Move {N} labels to {page}".

    A release move has the title "Move {release} to {page}". Use the first page that the move adds. If it adds no page, use the artist page. A release can move to a written page without an existing draft. Studio starts the draft when necessary.

    People shows Catalog change sets with their titles in "Changes to write".
99. **Undo** puts back the values and the kept links that the last Catalog step changed. A change of a draft after the step stays. If the user changed the same value after the step, that value stays. In a list, **Undo** removes the entries that the step added and puts back the entries that it removed. The roles of a page link follow the same rule, and each role is one entry. **Undo** does not start a draft that went away after the step. A step of a schema before version 79 has no draft from after the step, so its **Undo** puts back the full draft. A feed whose draft the user discarded leaves the step, and **Undo** stays available for the other feeds. An **Undo** request names its change set and its step. The core refuses it when that step is not the last one, and the page says "Studio cannot undo this Catalog change, because it is not the last one. Open Review to check the changes." After a write of one feed of the change set, the Catalog has no **Undo**. This stays true when the user then removes that feed from the collection. Studio removes a Catalog change set with no feed and no step. When the Catalog has a step to undo, the bar shows **Undo** on Overview, Catalog list pages and "Review the changes". The same keyboard action applies. On a feed page, its draft Undo also holds the Catalog step. See [ADR 0375](0375-undo-and-changed-fields.md) items 3, 17 and 22. Item 133 gives the limit on Redo.
100. In Review, the core gives `no_tracks_or_payment_split` for a music release with no item and no channel `podcast:value`. "Music Index does not list {title}: it has no track and no payment split. Add a track or a split. You can write it now and add them later." **Write** stays available. Live items do not count as items for this warning. For `index_warning` in the diff, each `also_write` entry and each change-set feed row, see [ADR 0369](0369-review-and-write.md) item 24. Use the warning style of [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 138.
101. Stophammer owns the index rule in item 100. Studio puts no other Stophammer rule into Review. When Stophammer changes this rule, a subsequent decision changes item 100.

### Drag And Drop On The Desktop

102. Above 760 px an artist or label tree row has a drag handle with cursor `grab`. Put the handle after the toggle column, directly before the art. Indent the toggle, the handle and the row together. Only the handle starts the drag (musicindex ADR 0080 R-LIST-2 and R-LIST-3).

    A label can take an artist. A publisher can take an artist or a label. The source, its parent, its descendants and read-only rows cannot take the drop. A curator-ranked row cannot take the drop.

    Targets take the quiet drop mark. The target under the pointer takes the strong mark. Show "Drop here: no label and no publisher" only when the dragged page has a direct label parent or a publisher above it. The area covers the Catalog heading so the rows stay in place. Set the drag state in the next task after `dragstart` so WebKitGTK keeps the drag.
103. A drop on a row uses the label action of the dragged row's menu, or "Change publisher…" for a publisher. Use the dragged row's parent as the page above and the target as the selection. Ask for the preview. If it selects all releases and reports a change, apply at once. If some releases are outside the start selection or nothing changes, open the sheet with that target selected.

    A drop in the top area sends `leave_all` for all releases at once. It removes label and publisher links as in items 88 and 89. The keyboard and phone have the equivalent menu actions.

### A Link That Only Studio Keeps

104. A new artist or label made from a higher page can go below that page. The user can also select a page with no releases in a sheet. The page then goes below the page of the sheet. Studio keeps this link in the collection only (Stophammer ADR 0069). The core uses it for the levels of item 17.
105. A kept link goes when both pages link a shared release and the higher page's link has a level role of higher rank. It also goes when the user removes either feed from the collection. Undo of that removal restores the link. See [ADR 0375](0375-undo-and-changed-fields.md) items 11 to 14 and 17.
106. Music Index, HitIt and other apps only read the feed files. They can show the relation after the pages share a release.

### A New Feed Opens In The Tree

107. A new publisher page opens with its row selected and each ancestor row open. A new release, show or playlist opens its page. If it started on a publisher page, the Catalog return selects that page's row. A new release or playlist also shows its outline as in item 51. Earlier addresses of the group page of an owner open that owner's feed.

### The Menu And The Welcome Page

108. **+ Add** on Overview offers Release, Artist, Label, Publisher, Show and Playlist, in that sequence. The menu has no separator or **Add One You Have…**. For each form and its start role, see [ADR 0381](0381-the-start-and-the-add-pages.md) items 24 to 27, 33 and 34. A publisher form with a start role hides the Type menu.
109. The Welcome row "I publish music for other artists" opens the publisher steps of [ADR 0381](0381-the-start-and-the-add-pages.md) items 2, 4, 10, 11, 13, 29 and 56. The last step is "Your first artist or label". The core makes the page with role `hosting`. The new page offers "Add an artist" and "Add a label".
110. A new label offers "Add an artist" and "Add a release". It has no "Find an artist that is online" row.
111. Use "Publisher" wherever the UI names the role `hosting` (item 14).

### The Outline On A Narrow Window

112. Follow [ADR 0376](0376-shell-navigation-and-page-fit.md) items 50 and 54 for the narrow tab row and feed head menu. On a release the first outline action is "Tracks and Sections". On a playlist it is "Sections". "Overview" is only the name of the destination of item 27.

### The Sheet Of Use The LNURL Address

113. The core identifies the feeds with a `node` recipient of the wallet. The sheet of Use the LNURL Address lists only these feeds. If other feeds pay the address already, it says "{N} feeds pay this address already." below the list. **Review in {N} Feeds** counts only the listed feeds that the user selects. See item 154 for a closed node.

### A Folder Search Reports What It Did Not Find

114. After **Connect**, File hosts lists the read-only collection feeds that Studio did not find. The list includes only feeds on the same public address host as the folder. The heading is "{N} feeds stay read-only. Studio did not find them in this folder." For one feed use "1 feed stays read-only. Studio did not find it in this folder."

    Each row gives the title and address. **Add a File Host for Them** opens the add sheet and scrolls it into view.
115. At the file limit, the result also says "Studio stopped at 5000 files. Connect a smaller folder, for example the folder that holds your feeds."
116. A list can read a file with a maximum of 6 path parts below the root. This count includes the file name. It stops at 5000 files and excludes hidden folders. See [ADR 0365](0365-file-host-connectors.md) items 12 and 13. Items 141 to 143 give the deep folder report.

### Catalog Rank, Empty Groups, Outline And Review Status

117. The operating rank stays as in item 17. See the open point for curator rank.
118. An empty Releases group uses the text in item 70. It is still the only release list on the page (item 72).
119. The narrow outline action uses the labels in item 112. See the open point for those labels.
120. A changed draft outside the open change set keeps its own status and **Review**. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 33.

### A Role Change That Moves A Page

121. A Role field change asks one question before it applies if it moves a Catalog page. With no move, it applies at once.
122. A move occurs if the rank of the first level role changes, or if the direct parents of a publisher page change. The core includes kept links in the parent comparison.
123. A change only to credit roles or other roles moves no page and applies at once.
124. For the preview, the core compares the Catalog with the current and new role sets. It does not change the collection.
125. The preview gives the rank before and after, or no level role. For each publisher feed with changed direct parents, it gives the feed ID and the IDs of the parents it loses or gains.
126. The UI first sends `POST /feeds/{id}/role/moves` with the body of `PUT /feeds/{id}/role`. The preview writes nothing. The UI sends the PUT at once when the result has no move.
127. The question uses a Studio sheet (musicindex ADR 0085 R-CONFIRM-1).
    - For a menu value, the title is "Make {name} {a or an} {role}?", with the role in lowercase. For example, "Make TestLabel a publisher?".
    - For "Custom", the title is "Change the roles of {name}?"
    - A rank change gives "In the Catalog, {name} moves from “{old heading}” to “{new heading}”." Use the headings of item 18.
    - Each parent removed gives "{feed} is no longer below {page above}." Each new parent gives "{feed} is now below {page above}."
    - The last line is "**Undo** in the bar puts back the role."
    - The buttons are **Cancel**, then **Make {Role}** or, for "Custom", **Change Roles**.
128. The sheet reads the feed names from the feed list and formats the lines. The core supplies the comparison.
129. **Cancel** and closing the sheet make no change. The field restores the previous set.
130. The primary action sends the PUT and records one Undo step.
131. The question has an entry in `tools/sheets.json`. See [ADR 0376](0376-shell-navigation-and-page-fit.md) for the sheet fit check.

### Release Fields, Undo And The Artist Row

132. A release field change uses the Catalog change set (item 91). The field notice is open. An example is "{page} is now the artist of {title}.". See [ADR 0381](0381-the-start-and-the-add-pages.md) item 47.
133. A Catalog step has no **Redo**. See [ADR 0375](0375-undo-and-changed-fields.md) item 22.
134. The additional top row of item 44 applies only to artists. A label or curator with a publisher above it shows only below that publisher. This also applies when some of its releases do not link to the publisher.

### The Track Rows Of An Album

135. Above 760 px, each track row has a drag handle before the track number. A track row in "Tracks" shows the track number as text, then small art, title and duration. The button that opens the track and **⋯** follow. The row has no position menu.
136. Above 760 px, the drag starts only from the handle. The track list and the group Releases use the same drag code. An insertion line marks the drop position (musicindex ADR 0080 R-LIST-2 and R-LIST-3).
137. **⋯** offers **Move to the Top**, **Move Up**, **Move Down** and **Move to the Bottom**, in sequence. The menu omits moves that leave the row in place. The phone and keyboard use this menu. For "Replace the Audio File…", the separator before the moves and the live item exception, see [ADR 0371](0371-tracks-audio-files-and-dates.md) item 35.
138. The small art is the track art. If the track has no art, the row shows the release cover with the opacity of a disabled control.
139. A move is one draft save, with Undo. The core sets the numbers as in [ADR 0371](0371-tracks-audio-files-and-dates.md) item 17. The track page keeps "Position" as in [ADR 0374](0374-interface-components.md) item 63.

### Other Role Values

140. An other role is a `rel` value outside the known roles. It has no white space at either end. Replace each run of white space with one space and use lowercase (Stophammer ADR 0049 §6). A role can contain a space but no comma. A set holds each role once. A typed known role becomes a known role.

    A set of only other roles is valid. An empty set gives an error.

### Deep Folders

141. A deep folder has 6 path parts below the connector root. The local and SFTP lists record it when they do not open it. The S3, nsite and Blossom lists record it when they skip a file below it. Exclude hidden folders and their descendants. `FileList` supplies the total and a maximum of 20 relative paths in sorted sequence.
142. The search report says "Studio did not look in {N} folders, because they are too deep below the start folder:" when it finds deep folders. Put each path on its own line. Wrap long paths within the page. After 20 paths show "and {M} more" if there are more. Then show "To see the feeds in them, select **+ Add a File Host** and give the folder that holds the feeds." A new host is necessary because **Edit** cannot change the root.

    For one folder without a file limit, use "1 folder", "because it is too deep" and "in it". If the file limit stopped the list, start with "Studio did not look in {N} or more folders, because they are too deep below the start folder:".
143. The deep folder notice appears after **Connect** and **Find Other Feeds**. It stays with that search result until the user leaves or starts a different search. The new search supplies its own notice. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 73 and 74 for the position of the result.

### Feed Files With The Same GUID

144. The API groups the candidates of one search by `podcast:guid`, ignoring case. Candidates without a GUID make no group. Each group has two or more candidates. Each member shows "Same GUID" and "An app uses only one of these files." At the start, Studio selects the candidate with the first path in sorted sequence. When the user selects a different candidate, Studio clears the previous selection in that group.
145. Exclude a candidate when its path is in the collection on the same file host. Also exclude it when its GUID is in the collection on any file host. A search cannot add a second file of a GUID already in the collection. See [ADR 0365](0365-file-host-connectors.md) item 13 for candidate reads.
146. Studio keeps earlier collection feeds that share a GUID. The core groups them as in item 144 and the API supplies the groups to Overview. Empty and `pending-` GUIDs make no group. Count the feeds in all such groups.

    The notice says "{n} feed files have the same GUID as another feed file." It opens "Files with the same GUID". Studio leaves the choice of which file to keep to the user.
147. The sheet starts with "An app uses only one file of a GUID. Keep the file that apps use, and remove the other files from Studio. Studio does not delete a file from your host."

    Each group shows each feed's title, address and host with **Remove from Collection**. Use the same confirmation as on the feed page. The bar shows **Undo** when the user can restore the removal. With pending files or host operations the confirmation says "This cannot be undone." and there is no Undo. See [ADR 0375](0375-undo-and-changed-fields.md) items 11 to 14 and 17. When one feed remains, remove its group from the sheet.

### Releases With No Artist

148. The core supplies `no_artist` for an album whose credits give neither a collection artist page nor an outside artist link. The UI uses that set for the notice, list, groups and add releases sheet. The UI does not decide which feeds have an artist.
149. Only the "No artist yet" list groups by artist name. The comparison is `nameMatchKey` in `crates/api/ui/shell.js`. It gives the same key as `name_match_key` in `crates/core/src/people.rs`, which compares names for a proposal in People. Thus "A & B" and "A and B" are one group. The user sees each release before the assignment. The heading uses the author of the first release by title from A to Z and gives the count, as in "Mike Epting · 7 releases". Groups go A to Z. "No artist name" comes last and holds empty authors.

    A search hides nonmatching rows and empty groups. The count and the action of the heading use only the rows that show.
150. Each group heading has one button, **Add to an Artist Page**, which opens a `MenuControl` menu. Use the name comparison of item 149 to find the artist page with the name of the group. The same-name writable artist page comes first with "Same name as these releases". The other writable artist pages follow by name, with no duplicate. "No artist name" uses the same menu without the same-name item. Selecting a page assigns it to the shown releases that Studio can write in the Catalog change set.

    A shown release that Studio cannot write stays in the group. A line below the heading says "Studio cannot write 1 release of this group. That release stays here." For more, it says "Studio cannot write {n} releases of this group. Those releases stay here." With no release that Studio can write, the heading has no button.

    See [ADR 0381](0381-the-start-and-the-add-pages.md) items 71 and 72 for "Needs a step first" and its actions. Its empty menu line is "No artist page that Studio can write." After the page choices and any step section, a separator precedes **Make an Artist Page**. When there are no choices, the empty line takes the place of the separator.

    **Make an Artist Page** opens "Make a new artist page" with the group name. For "No artist name", the Name field starts empty. **Make the Page** creates it and assigns it to the shown releases that Studio can write.

### One Step For Many Releases

151. The group menu and the add releases sheet use `POST /feeds/{artist}/releases` with `{"releases": [ID, …]}`. The core checks each release before it changes any. It requires a writable artist page as the target. Each release must be writable and in the collection. A different linked artist on one release stops the whole step. An empty list or a repeated ID also stops the step.

    The body can also have `"music_index": [{"feed_guid": …, "feed_url": …}, …]`, with a maximum of 20 releases that the collection cannot write. For each one, the core reads the hosted feed before a draft changes. The feed must have that GUID and the type `music` or `musicL`. The title and the type come from the hosted feed. The page then gets a link with the role `artist`, and no other feed changes. This is a one-way link. A release that names a different artist page is permitted, because the link is a claim until the owner confirms it. One incorrect release stops the whole step. The error code is `music_index_release`. The sheet shows its message, which names the release or its address.

    A release with this artist stays unchanged. The answer gives `changed` and `unchanged` IDs in request sequence. It also gives `notice`, `change_set_id` and `change_set`. The notice is "{n} releases are now on {artist}. Not written yet." or "1 release is now on {artist}. Not written yet."
152. Each changed release gets the Artist field change of [ADR 0381](0381-the-start-and-the-add-pages.md) item 47. This can also set the author, the following publisher and links on both sides. The batch is one Catalog step and one Undo snapshot. **Undo** restores every changed release and its links. The API removes drafts it started if the operation fails.
153. The core place comparison includes the artist page as well as the label and publisher. Review treats an artist change as a place change (item 97).

### A Node That Is No Longer Available

154. `SHARED_NODES` marks each node open or closed. The getalby.com node `030a58b8653d32b99200a2334cfe913e51dc7d155aa0116c176657a4f1722677a3` is closed. The operator recorded that state on 2026-12-06. Lookups that day found that none of 25 accounts resolved to that node. See [ADR 0377](0377-recipients-wallets-and-splits.md) item 35 for the shared node table.

    A wallet on a closed node shows a persistent warning on its row in "Payees with no person". The warning also shows on the person page and at the top of the wallet page. "This {provider} node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments." See musicindex ADR 0026 R-NOTICE-1.

    The Use the LNURL Address sheet shows that warning and "Use **Change Address** with the new address of the artist." The address line follows [ADR 0332](0332-people.md) item 83. See the open point for a Feed check finding. If the node becomes available again, a subsequent decision changes its state in item 154.

## Rejected Options

- One role set for all links would put a friend's EP on the label when the label only publishes it.
- "Hosting" has three meanings in Studio. "Publisher" identifies the music role.
- One level at a time hides the other places of a page.
- Drag on a phone competes with scrolling. The menu gives the same changes.
- A page role alone cannot put a playlist under that page. The link identifies the curator.
- A second release section or fold gives two controls for one sequence.
- Counts on the title line cut long titles sooner.
- One artist row with an "Also on" note would disagree with the places on Overview.
- A track row without a number hides the track's position.
- Review in a notice alone loses its entry point when the notice closes.
- Opening the first draft from Overview hides the list of drafts.
- Requiring a sheet for every role edit adds a step when nothing moves.
- A notice after a role move shows the result only after the move.
- Comparing levels in the UI duplicates the core rule.
- A notice after a Catalog change covers content or moves it.
- A fold for every Review row hides each changed part. A flat list loses the artist grouping.
- A full place sentence in "After:" makes the changed part harder to identify.
- A larger search depth increases the time on slow file hosts. The notice gives the folder the user can connect.
- Two group controls can show the same page two times or hide the action that makes a page.
- An extra column for other roles needs a migration. The existing column can store the full set.
- A text variant of `PublisherRole` would change its use as a `Copy` type for known roles.
- "Backstage" also names labels and publishers on Music Index. They have their own headings in the Catalog.
- A single role with a space and no trailing comma reads as multiple roles.

## Open Points

- The rank of curator relative to label stays open in musicindex ADR 0097 open point 1.
- The operator can revise "Tracks and Sections", "Sections" and "Other roles".
- [ADR 0257](../archive/adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 8 gave a notice after a change of the field **Artist**, **Label** or **Publisher**. Item 95 and [ADR 0381](0381-the-start-and-the-add-pages.md) item 47 give none. Decide if this change needs a notice.
- Decide whether the additional top row of item 44 and the counts of item 48 also apply to labels and curators.
- Studio does not determine which file of a shared GUID apps use. Podcast Index may supply the address for a GUID.
- A Feed check finding for a feed that pays a closed node stays open.
- The orchestrator session checks whether the deployed Stophammer reader treats `record label,` as one role. The local Stophammer source reads this value as one role.
- The operator did not see a drawing of the field. Send a screenshot of the built "Other roles" field through the orchestrator session.
- Review can omit a release that moves between pages with the same title. It compares place names. See [UI findings](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- The folder match at the 5000-file limit had a time of more than 15 seconds in the check. On 2026-12-24, the match took 33.5 seconds and the reload took 15 milliseconds. The long match stays open. See [UI findings](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- The operator can revise the track count in the release list and its position.
- The operator can revise the destination after Discard of a Catalog change set. Item 92 gives the current behavior.
- The operator checks below remain open.

## How This Decision Is Checked

Existing mechanical checks

- `crates/core/tests/publisher.rs` checks inferred and confirmed roles, links of both media, direct parents and artist release IDs. It checks rejection of roles outside the set and changes to one link. It checks addition and removal of other roles on both sides and preservation of other values. It checks an inferred `studio` role, agreement of both sides, combined link roles and rank for links in both directions. It also checks kept links, their restoration, link order, the initial move selection and the first playlist date.
- In the same file, the role preview tests check changes in rank and kept parents. The no-artist test excludes an album with an outside artist link. A place test checks a change of the artist alone.
- `crates/core/src/publisher.rs` checks other-role normalization and the three `rel` forms. `crates/core/src/collection.rs` checks storage in the existing column and GUID grouping with case, spaces and placeholder GUIDs.
- `crates/core/tests/change_set.rs` checks a shared Catalog change set. It checks restoration after each Undo and restoration of the first drafts and kept links after Discard.
- The connector tests in `crates/core/src/connector/` check the depth limit and exclusion of hidden deep folders. These checks are in `local.rs`, `s3.rs`, `sftp.rs`, `nsite.rs` and `blossom.rs`. They include a file with six path parts and exclude a file with seven path parts. The local tests check the sorted limit of 20 deep paths and the full count. An S3 test checks truncation at the file limit.
- `crates/api/src/tests.rs` checks the labels and neutral dot for other roles, role route input and a preview that leaves drafts unchanged. An outside change does not cause a move for a credit role addition. The feed list tests check link IDs and roles, release dates from drafts, top releases of an artist and releases by parent. A test compares the Catalog before and after the first open of a page.
- The API tests also check GUID group IDs for candidates and collection feeds. The connector route test checks one deep folder, its relative path and the count. It checks that `truncated` is true and `file_limit_reached` is false. The folder match tests check unmatched read-only feeds and the result at the file limit.
- The Catalog route tests check refusal for a read-only feed or a feed in another open change set. They check Discard, two changes and two Undo steps, and a preview that leaves drafts unchanged. Review tests check the changed parts and artist ID. The batch tests check the no-artist set, batch refusal, unchanged IDs, one-step Undo and draft cleanup after failure. They check Review of an artist-only change.
- The API tests check `index_warning` in the diff, linked feed entries and change-set rows. They check that the warning permits a write and that an item or channel `podcast:value` prevents the warning.
- `crates/api/ui-tests/words.test.mjs` checks the publisher label from the core, the fallback "Feed" and the words "Artist", "Label" and "Publisher". `crates/api/ui-tests/podcast.test.mjs` checks the podcast type, whether Studio can edit it, the read-only text and the list page. It checks the position of Podcasts after Other feeds in the panel and after playlists on Overview.
- `crates/api/ui-tests/outsidecheck.test.mjs` checks that a tree row covers its feed and its releases. For the group keys `none` and `other`, it checks that the result is an array.
- `crates/api/ui-tests/shell.test.mjs` checks role headings, labels, dot values, "Custom" for other roles, count words and artist rows in both places. It checks open rows, the selected path and the ancestors of a new page. It checks the cover, mosaic cells, the coverless fallback, Other feeds, page groups, empty texts and place words.
- The shell tests check Overview headings, release placement, date order, curator links, filters, search and empty headings. They check the three group list pages. They check unwritten counts and list order. They check the status of a draft outside the open change set.
- The shell tests check release row actions, channel sequence, missing links and outside entries. They check that a move keeps the positions of other entries and that Undo restores the previous sequence. They check GUID sheet rows. A source check examines the call to `removeFeedFromCollection`, the removal label and the condition that closes the sheet.
- The shell tests check artist group order, search scope and menu items. They check both groups, search, the start selection, the selected count and the Add button in the add releases sheet. Source checks examine the direct form when the set is empty and how both release actions record Catalog Undo.
- `crates/api/ui-tests/movepages.test.mjs` checks writable Add sheet rows, page actions, row menu order and drop targets. It checks the questions, buttons, group "New", start selection and changed parts of the preview. It checks the count from the API and the condition for the top drop area. The Review tests check the changed place rows and folds. `crates/api/ui-tests/rolemoves.test.mjs` checks the role sheet words and the changes named by the preview.
- `crates/api/ui-tests/people.test.mjs` checks the Catalog title and move titles for one or several pages. It also checks the destination after Discard of a page move. `crates/api/ui-tests/pagestate.test.mjs` checks the destination after Discard of a Catalog change set.
- `crates/api/ui-tests/order.test.mjs` checks the four track moves, omission of moves at the ends, and the cover fallback. `crates/api/ui-tests/addfeeds.test.mjs` checks deep folder text, the folder match notice and exclusive GUID group selection. It checks the Add menu choices on an artist, label and publisher page. It checks the parent of a new page or release.
- `crates/core/src/keysend.rs` checks that only the closed shared node gives the closed flag. `crates/api/ui-tests/people.test.mjs` and `crates/api/ui-tests/recipients.test.mjs` check the warning and its provider. The recipient tests also check that Use the LNURL Address lists only feeds that change.
- `crates/api/ui-tests/pages.test.mjs` checks that the publisher page has no separate release section. `crates/api/ui-tests/undohistory.test.mjs` checks the Catalog Undo button scope and absence of Redo.
- `crates/api/ui-tests/narrow-root.test.mjs` checks the source for the menu after the name in the narrow feed head. It checks that the editor supplies the narrow menu items. `crates/api/ui-tests/feed-buttons.test.mjs` checks the outline, address and Music Index items in that menu. `crates/api/ui-tests/feedcheck.test.mjs` checks the index warning text from the core's code.

Visual and manual checks

The agent examines the screenshots first. The operator then examines the screens.

- At 1280 px and 390 px in Light and Dark, open the Catalog tree with a publisher, a label and an artist below two labels. Check the artist also under "Artists", the count lines and "No artist yet". Check the label path, page head and groups.
- At the same widths and themes, check Overview with label, artist and curator headings and tiles. Check "{N} not written", **Review** and "Not written ({N})".
- Examine "Label · Publisher" in the left panel and page head. Check the neutral dot on a row and head in both themes. Open "Custom" and examine "Other roles" at 1280 px and 390 px.
- Check the 28 px art and the dot ring on a current row and another row. Check the logo shape on a row without a cover. Check that the browser loads the hero cover from HTTPS.
- In a release binary, drag an artist onto a label. Check the drop color. Check that the page keeps its position and that no notice shows. Check the handle position and indentation. Drag a page with no label or publisher above it. Check that the top drop area stays hidden.
- Drag a release in its page list. Check the insertion line.
- Open an artist page whose Releases group has a release that does not list the page. Include a release outside the collection. Open **⋯** at 1280 px and 390 px in Light and Dark. At 1280 px, check the track art, faded cover, number, handles and insertion line. Check the track menu at 390 px.
- Check the group "New" and the "After:" lines in "Sign to a label…". After the change, check **Undo**, the count and **Review** in the bar. Examine the two Music Index groups in the Add sheet. After two changes, check the part lines, types and the artist's release fold in Review. Check that Review omits a release whose place stays the same.
- Check the Music Index warning for a music release with no track and no payment split. Check that other apps show the relation of a kept link only after the two pages share a release.
- Open the role move sheet from the Role field at 1280 px, 761 px and 390 px. Check fit on the role move sheet, page change sheet and Catalog Review at 390 px and 761 px.
- At 390 px, check the narrow artist and release heads and their **⋯** menus. Check that "Tracks and Sections" is the first item of the release head menu. Check that it opens the release outline. Check the position of **Add** on the artist page.
- After **Connect**, examine the deep folder notice with a long path at 1280 px and 390 px. Check the "Same GUID" mark and "Files with the same GUID" sheet.
- Check the "No artist yet" headings and open group menu at 1280 px and 390 px in both themes. Check that each artist group heading has one button. Check the same-name page first and **Make an Artist Page** last. Check the step section and separator. Assign a group. Use **Undo**.
- Check the start selection and the button in "Add releases to {artist}". Select a release in "On Music Index". Write the page, and check the row "Waiting for the owner" and **Ask to Confirm…** at 1280 px, 761 px and 390 px in both themes.
- Check the closed node warning on the payee row, person page and wallet page. Check the warning and action in Use the LNURL Address.

Open human checks

- With a real desktop collection, make an artist page from "No artist yet". Examine Review before **Write**. In `tj`, search "elija" from **Make an Artist Page** and select "Elijah Lied". The new artist form shows that name. See [Operator human checks](../runbooks/operator-human-checks.md), Desktop items 4 and 16.
- Open Overview and the Catalog on the server from a computer and iPhone. Check that the collection opens and its releases show. Open **Review** of one release and check that it shows no Stop. See [Operator human checks](../runbooks/operator-human-checks.md), Server items 2 and 17.
- On iPhone, open **⋯** beside the release name and select "Tracks and Sections". Check the outline. Select "Copy the Feed Address" and paste into another app. The remaining tab and Music Index link checks have the same owner. See [Operator human checks](../runbooks/operator-human-checks.md), Server items 8 and 21.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0296 | 1: 72 · 2: 72, 73 · 3: 23, 73 · 4: 73 · 5: 73, 75 · 6: 73 · 6a: 74 · 7: 71 · 8: 71 · 9: 70, 118 · 10: 48 · 11: 48 · 12: 48 · 13: 48 · 14: 48 · 15: 48 · 16: 48 · 17: 44 · 18: 48 · 19: 44 · 20: 45 · 21: 44, 134 · 22: 29, 96 · 23: 43, 96 · 24: 43, 76 · 25: 96, 120 · 26: 43, 99 · 27: 135 · 28: 135, 136 · 29: 137 · 30: 138 · 31: 139 · Open point 1: 134 and Open Points. |
| ADR 0322 | 1: 116, 141 · 2: 142 · 3: 142 · 4: 143 · 5: 144 · 6: 144 · 7: 145 · 8: 146 · 9: 29, 146 · 10: 146 · 11: 147 · 12: 147 · 13: 148 · 14: 43, 149 · 15: 149 · 16: 150 · 17: 71 · 18: 71 · 19: 71 · 20: 151 · 21: 91, 99, 152 · 22: 97, 153 · 23: 154 · 24: 154 · 25: 113, 154 · 26: 146 · 27: 154 · The open work in 26 and 27 is in Open Points. |
| ADR 0344 | 1: 150 · 2: 149, 150 · 3: 150 · 4: 150 · 5: 91, 150, 151 · 6: 150. |
| ADR 0345 | 1 to 134 retain their numbers · 5: 5, 140 · 7: 7, 22, 24 · 18: 18, 123 · 22: 22, 140 · 23: 23, 73, 88 · 29: 29, 146, 148 · 32: 32, 33, 34 · 42: 42, 148 · 43: 43, 148, 149, 150 · 44: 44, 134 · 51: 51, 112 · 66: 66, 84 · 71: 71, 148, 149, 151 · 96: 96, 120 · 97: 97, 153 · 113: 113, 154 · 116: 116, 141 · 132: 132, 91, 95 · 134: 134, 44, 48 · Open points: Open Points. |
| ADR 0358 | 1: 5, 140 · 2: 140 · 3: 140 · 4: 140 · 5: 6, 22 · 6: 7 · 7: 22 · 8: 22 · 9: 24 · 10: 24 · 11: 10, 11 · 12: 10 · 13: 10, 11, 16 · 14: 19, 20 · 15: 13 · 16: 13, 140 · 17: 13 · 18: 23 · 19: 18 · 20: 17, 18, 123 · 21: 25 · 22: 13 · Open points: Open Points. |
