# ADR 0381: The Start And The Add Pages

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0020](../archive/adr/0020-first-run-asks-one-question.md), The First Run Asks One Question.
- Supersedes: [ADR 0032](../archive/adr/0032-new-releases-formats-paths-and-new-feeds.md), New Releases: Formats, File Paths And New Feeds.
- Supersedes: [ADR 0072](../archive/adr/0072-add-a-feed-opens-from-releases.md), Add A Feed Opens From Releases.
- Supersedes: [ADR 0122](../archive/adr/0122-a-new-user-starts-with-a-default-file-host.md), A New User Starts With A Default File Host.
- Supersedes: [ADR 0164](../archive/adr/0164-the-releases-of-a-publisher-feed-have-an-add-row.md), The Releases Of A Publisher Feed Have An Add Row.
- Supersedes: [ADR 0212](../archive/adr/0212-the-add-pages.md), The Add Pages.
- Supersedes: [ADR 0220](../archive/adr/0220-a-release-page-links-its-page-on-music-index.md), A Release Page Links Its Page On Music Index.
- Supersedes: [ADR 0256](../archive/adr/0256-a-release-starts-on-the-page-of-its-artist.md), A Release Starts On The Page Of Its Artist.
- Supersedes: [ADR 0257](../archive/adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md), A Release Has One Artist, One Label And One Publisher In Its Fields.
- Supersedes: [ADR 0261](../archive/adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md), One Add Menu, The Parent Of A New Release, And The Check After rc.29.
- Supersedes: [ADR 0297](../archive/adr/0297-find-on-music-index-in-an-add-form.md), Find On Music Index In An Add Form.
- Supersedes: [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md), A Page Search Has Three Groups, And A Found Release Says What It Gives.
- Supersedes: [ADR 0338](../archive/adr/0338-the-welcome-page-and-the-first-steps.md), The Welcome Page And The First Steps.
- Supersedes: [ADR 0350](../archive/adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md), One Found List In The Card, And A Feed That Needs A Step In The Page Search And The Menu.

## Context

Studio helps an artist, a label or a publisher start a collection, add published work and make drafts. The start sheet connects a file host before it makes the first page. Add forms can import an existing feed, copy a feed or use it to start a publisher page. The release form also selects the artist page that lists the release.

## Decision

### Welcome And The Start Sheet

1. An empty collection opens "Welcome to Studio". A collection with one feed or more opens Overview. See [ADR 0383](0383-catalog-and-overview.md) item 27 and [ADR 0385](0385-collections-and-account-transfer.md) item 18.
2. Welcome says "Studio publishes your music so that every music app can play it. What do you want to start with?" Welcome has two groups of large rows. Each row has an icon, a title, one line and `›`.
   - "I make music" is primary. Its text is "Start with your artist page. Your releases go on it."
   - "I run a label" has "Start with your label page. Your artists and releases go on it."
   - "I publish music for other artists" has "Start with your publisher page. The artists and labels that you publish go on it."
   - "I make a podcast" has "Start with your podcast page. Your episodes go on it." It opens the Podcast form.
   - The second group has "My music is online already" and "Find your artist or releases, and bring them into Studio." It opens "Add from Music Index" and uses items 13 to 16. The search also has the folder and backup import rows of item 56. The folder row requires a connected file host.
3. Below the groups, "Moving from a different computer or server? Import an Account" opens account import where the shell permits it. "Moving from MSP 2.0? Import the Backups" opens MSP 2.0 import. See [ADR 0385](0385-collections-and-account-transfer.md) items 32 to 37.
4. Each start sheet shows its step line at the top.
   - Musician, "Your artist page". The steps are "Your name" and "Where it lives".
   - Label, "Your label page". The steps are "Label name", "Where it lives" and "Your first artist".
   - Publisher, "Your publisher page". The steps are "Your name", "Where it lives" and "Your first artist or label".
5. Step 1 asks for "Artist name", "Label name" or "Your name". The musician hint is "A band is one artist. Add the members later, in People."
6. The row "Picture (optional)" accepts one image. For **Choose a Picture…**, the drop text, the preview and **Remove**, see [ADR 0372](0372-artwork-and-file-fields.md) item 37. An incorrect file type or a selection of two or more files gives an error below the row.

   **Continue** needs no picture. **Back** from step 2 keeps the selection. The sheet keeps the file and uses a `data:` address for its preview. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) for the page policy.
7. Step 2, "Where it lives", is required with or without a connected file host. It says "Studio does not keep your music. It puts your {artist page, label page or publisher page} and your songs on a file host that you choose. You can move them later."
8. One picker, "File host", shows "Your file hosts" when a file host is connected, then "Add a new one". The first connected file host is the default. With none, the desktop starts with "Upload it yourself". The server starts with "Try it here (temporary)".

   On the desktop, the default folder is `~/musicindex/pages`, alongside the default library folder. Studio makes the default folder when the user continues. A public address is optional. For types, forms and the folder layout default, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 3 to 7 and 32. For menu controls and keys, see [ADR 0376](0376-shell-navigation-and-page-fit.md) item 139.
9. A new type opens its form below the closed picker. An existing file host leaves only the step buttons below the picker. Step 2 has no separate type rows, "Folder layout" field or button to connect. Its primary button connects a new file host and continues. A connection error stays in step 2.

   The musician button is **Make the Page**. The label and publisher button is **Next**.
10. The label step "Your first artist" asks "Which artist releases music on {label name}?" It has "Artist name" and "Their page goes on the same file host. Add more artists later."

    The publisher step "Your first artist or label" asks "Who do you publish first?" "This is" has "An artist" and "A label". The choice sets "Artist name" or "Label name". The hint is "Their page goes on the same file host. Add more later."

    Each step has **Back**, **Skip for Now** and **Make the Pages**. **Make the Pages** stays off while the name field is empty.
11. **Make the Pages** sends two calls to `POST /api/v1/feeds/new`. The first call makes the parent draft. The second makes the child draft below it on the same file host. **Skip for Now** makes only the parent draft. See [ADR 0383](0383-catalog-and-overview.md) items 109 and 110 for the child page.

    Each draft has a path from its name and the role `artist`, `label` or `hosting`. The calls do not write feed files to the file host.
   - If the user selected a picture, Studio uploads it to the first page's release folder after that page exists. Studio sets the channel `image` in the draft, then makes the second page. The second page gets no picture. Studio removes an uploaded file of the wrong kind and stops the picture step with `wrong_kind`.
   - If the picture or second page fails, the first page stays. The sheet gives the error and **Try Again**. A retry uses the current child name and role and repeats only incomplete steps. After the first page exists, **Back** is disabled. The child fields remain editable. **Skip for Now** can omit the child, but still completes the picture.
12. Studio opens the first page. The toolbar shows the draft status and **Review**. A large first-step row appears at the top of the new page. An artist with no release sees "Add your first release", with "Drop the songs in. Studio reads their names and order, and makes the release page." **Add a Release** starts a release for this artist in "Add tracks". The start sheet does not make the first release. For the label and publisher first-step rows, see [ADR 0383](0383-catalog-and-overview.md) items 109 and 110.

    The first steps use artist page, label page, publisher page, release and file host. They do not use the word "feed". File details and settings can use "feed". Review controls the first write of the pages, the release and their linked drafts. See [ADR 0369](0369-review-and-write.md) items 1 to 4 and 19 to 22.

### Add From Music Index On Welcome

13. "Addresses" accepts one feed address per line. "Or search Music Index by name" lets the user select results by GUID. **Find Them** sends the selected GUIDs and addresses together to `POST /api/v1/discover`. The search field list follows musicindex ADR 0118 R-QUERY-7 items 4 and 7.

    The accepted search design has two groups. The first group is "Which of these is you?" Each artist or label row shows its name, role and release count. Selecting a row brings the page and its releases.

    "Releases with no artist page" groups releases by artist name. Each group has **Select All**. The subsequent list keeps the full selection. See Open Points.
14. The core uses HTTP to read the supplied feeds and to query Music Index. It reads the channel `podcast:remoteItem` entries of a publisher feed. From another supplied feed, it reads the publisher named by `podcast:publisher` and that publisher's releases. If a remote item has no `feedUrl`, Music Index supplies it by `feedGuid`. Discovery follows no link from a release that it found through a link. It stops at 100 feeds and says "Studio stopped at 100 feeds. Add the others in a second search."
15. The result shows one list in groups by host name. Each feed eligible to add starts selected. The user can clear a selection before **Add {N} to Studio**. Studio marks feeds already in the collection and does not add them again. After the add, Studio opens the feed. If the user added several feeds, Studio opens the first one.
16. The core keeps the known service list. It marks `wavlake.com` as Wavlake, `feeds.fountain.fm` as Fountain and `serve.podhome.fm` as Podhome. It marks `musicsideproject.com` and `msp.podtards.com` as MSP 2.0. The core ignores a leading `www.`.

    Studio can only read those feeds until a connector for the service supports writes. A new list entry needs no ADR. Write support for a known service needs its connector decision. If a host name is absent from the list, Studio offers a connection to the server or folder. The user can keep the feeds read-only.
17. The desktop creates the vault when it first needs to store a secret. A read-only feed or a local folder needs no secret. For desktop unlock at start, see [ADR 0362](0362-vault-and-keys.md) items 33 to 35. The vault on the server opens during sign-in as [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 19 specifies.

### Hosts Without A Public Address

18. A new feed on a host with no public address gets its own GUID of the form `pending-` plus a random UUID. A site that renames files uses the random UUID rule of [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 9. Feed facts shows the placeholder GUID with this explanation. "Studio cannot make the GUID yet. A GUID comes from the public address of the feed, and this file host has none. Studio sets the GUID when the feed gets a public address." A placeholder feed can be written. With no public address, Studio sends no announcement (`AnnounceSkip::NoAddress`).
19. The core replaces the placeholder GUID in the draft when a move gives the feed a public address. When a file host gets its first public address, the core replaces each placeholder GUID on that host. The real GUID is the UUIDv5 of the public address. A move to a site that renames files uses [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 9.

    In the same operation, the core updates each `feedGuid` and `feedUrl` that names the placeholder in the collection. The update includes links from feeds with a real GUID. The core opens a draft from a written file if needed. The user reviews and writes the changed drafts. See [ADR 0368](0368-feed-types-and-feed-identity.md) items 5 and 6 for identity after this replacement.

    On a site that renames files, the link needs two conditions for `feedUrl`. Studio must know the address, and the site must keep it when the user replaces the file. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 28.
20. Without a public address, the planned file address is `pending:` followed by the host path, for example `pending:my-album/01 Song.mp3`. Import and write are available with a placeholder address.

    A placeholder has no OP3 prefix. The core gets the OP3 switch value from the enclosures. See [ADR 0372](0372-artwork-and-file-fields.md) item 60. The OP3 switch stays off while the enclosure has a placeholder address. The user can turn it on after the move.

    For a site that renames files, the user uploads the files. Studio puts the checked or accepted file addresses into the draft. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 7, 8 and 20 to 24.
21. The track page shows the placeholder address with this explanation. "Studio cannot make the address of this file yet. The address comes from the public address of the feed, and this file host has none. Studio sets the address when the feed gets a public address." The player uses the library copy. When the feed gets a public address, the core replaces the placeholders in its draft with the planned addresses.
22. The server can have one `temporary` area per account in its user folder. It is server-only. It says "Kept for 7 days. Pick a real file host to keep your pages." Its files expire 7 days after its last write if the user has not kept the area. The feeds and their drafts stay in the collection. A feed of an expired area shows "The temporary area has expired. Move this feed to a real file host." A move replaces placeholders as in items 19 and 21. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 61 to 68 and 73 for the final address, keeping the area and expiry exceptions.
23. Studio uses ordinary drafts for feeds with placeholder GUIDs. It has no "Practice" badge, **Publish for Real**, `practice_page` error or `POST /practice/publish`.

### Add Controls And New Drafts

24. Overview is the first destination in the left panel. General Add starts from Overview. Its **+ Add** menu offers Release, Artist, Label, Publisher, Show, Playlist and Podcast in that sequence. It has no separator or **Add One You Have…**.

    Release opens the release form. Artist, Label and Publisher start the publisher form with that role. Show, Playlist and Podcast open their respective forms. For placement, ranked menus and navigation after creation, see [ADR 0383](0383-catalog-and-overview.md) items 27 to 29, 77, 107 and 108.
25. Only an artist page offers the Release action among the ranked pages. It supplies that artist as the parent. An artist page with a file host and no first-step row shows **+ Add release** last in Releases.

    The row opens "Add releases to {artist}" if Studio can write the artist page. **+ Make a new release** opens the form for that artist. If Studio cannot write the page, the row opens the form directly. See [ADR 0383](0383-catalog-and-overview.md) items 69 to 72 and 148 to 151.

    The UI uses one function to give the add action with its text and start value. The function gives no action when none applies. Earlier group page addresses of an owner open that owner's feed. See [ADR 0383](0383-catalog-and-overview.md) item 107.
26. A label's first-step row "Add a release" offers the writable artist pages in the collection. Selecting a page starts its release form. With no eligible artist page, it opens the artist page form. A label or publisher page has no row to make a release in Releases.
27. One form makes each new feed. Where "Type" shows, it offers Artist or label, Show, Playlist and Podcast. The entry to the form sets its start type. A publisher form with a start role omits "Type".

    The publisher fields are "Name" and "Role". The Show fields are "Show title" and "Artist name". The Playlist fields are "Playlist name" and "Author".
28. With no connected file host, the sheet shows "Connect a file host to add this feed." and **Connect a File Host** in place of the creation form. When the form shows "File host", it uses the connected-host picker of [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 3. "File host" is required for a new draft. The selector shows for a podcast or when there is more than one connected file host.
29. "Feed file" is a closed row. Its summary is the suggested path, and its field is "Path". The suggestion lowercases the title and removes accents. Each run outside `a` to `z` and `0` to `9` becomes one hyphen. It removes end hyphens and adds `.xml`.

    If no usable character remains, the path is empty. The UI tries `-2`, `-3` and subsequent suffixes before `.xml` to avoid paths already in the collection on that host.
30. After the user edits the path, a title change does not change it. The core refuses a path with an existing file or one assigned to another feed on that host. The form opens the row. HTTP 409 `file_exists` gives "A file exists at this path already." at the field. The suggestion is a UI edit aid. A UI model module gives the suggested path, and a Node test examines it. The core owns validation under [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md).
31. Action labels and sheet or page titles name the object, such as release or publisher page. A button label, menu value, sheet title or page title that starts an action does not use "feed". Text about the file can say "feed file". One UI function gives the sheet title from the type and role.

    Page titles are "Make a new artist page", "Make a new label page" and "Make a new publisher page". The publisher form with no role has the title "Make a new artist or label page". Other titles are "Make a new show", "Make a new playlist" and "Make a new podcast". The corresponding submit buttons are **Make the Page**, **Make the Show**, **Make the Playlist** and **Make the Podcast**. The feed address in a page head opens the file as [ADR 0383](0383-catalog-and-overview.md) item 66 specifies.
32. `POST /api/v1/feeds/new` can make a release. It receives the host, path, title, artist name, kind and parent ID. The core starts a new release with `podcast:medium` set to `music` and `language` set to `en`. Studio sets identity by items 18 and 19 or by [ADR 0368](0368-feed-types-and-feed-identity.md) items 5 and 6.

    Studio makes the new feed as a draft with no hosted file. The user changes the other fields in the editor. The first Review gives the diff of the full draft. The first write needs a free path. See [ADR 0369](0369-review-and-write.md) items 1 to 4 and [ADR 0365](0365-file-host-connectors.md) items 19 to 21. For authorized show writes, see [ADR 0364](0364-connected-apps-and-grants.md) items 47 and 48.

### New Releases And Tracks

33. The release title is "New release for {parent}". Without a parent, the title is "New release". The first row is a card with the artwork, name and type of the parent and **Change…**. With no parent, it says "No artist page" and "A release needs an artist page." It gives **Select…**. Both buttons list only writable artist pages. The form needs a parent.

    A press on the unavailable submit button marks each empty required field. An empty title gets "Add a title." A missing artist card gets a red edge and "Select an artist page." Its button gets `aria-invalid="true"`. Studio puts the focus on the first missing control. Selecting an artist page clears the card error.

    The form has no "* Required" legend. The validation follows musicindex ADR 0111 R-REQUIRED-6 and musicindex ADR 0120 R-REQUIRED-8.
34. The find row follows the card. It is **Find a Release to Copy**, with the summary "Fill the form from a release." The fields follow in this sequence: "Title", "Kind", "Artist name", "File host" and "Feed file". "Artist name" starts with the parent name and supplies the artist name that podcast apps show. The release form has no "Type" or "Start from", and the make route takes no `from` field.
35. The new release links to the selected artist in both drafts. It also gets the first label link and the first publisher link in `podcast:publisher` of that artist's newest other release. Each inherited link keeps its roles. It gets only the artist link when there is no other release. The form offers no label or publisher fields.

    Before adding each link, Studio starts a draft of the linked page if necessary. See [ADR 0384](0384-library-and-file-operations.md) item 106. A link failure keeps the artist page open and shows the error below Releases. The new release stays in the collection and is available in "Release". Review writes the changed drafts. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 6 to 8 and [ADR 0369](0369-review-and-write.md) items 19 to 22.
36. **Make the Release** opens the new release page. For automatic opening and closing of "Add tracks", see [ADR 0388](0388-feed-check.md) items 56 and 57.

    The outline and the Tracks section each give one "Add tracks" row. It opens "Add tracks" with **+ Choose Music and Image Files** first. When no file is selected, **The Audio Is Already Online** opens "Add a track from an address". It has "Title", "Audio file address" and **Choose Files from This Computer**. The "Properties" row and `/api/v1/media/facts` follow [ADR 0371](0371-tracks-audio-files-and-dates.md) items 4 and 9 to 11.
37. Import accepts MP3, M4A (AAC), FLAC, Ogg (Vorbis and Opus) and WAV audio. Art accepts JPEG, PNG, WebP and GIF. GIF gives "Apple Podcasts asks for JPEG or PNG art. Other apps show this GIF image." The core reads tags with `lofty` and converts WAV to FLAC with `hound` and `flacenc`. All three libraries use Rust. For lossless output and encoding, see [ADR 0371](0371-tracks-audio-files-and-dates.md) items 30 to 32. For placement, file names and upload order, see [ADR 0384](0384-library-and-file-operations.md) items 15, 20, 31, 108 and 120 to 123.
    For a draft reference that requires an upload, see [ADR 0384](0384-library-and-file-operations.md) items 22 and 23. For host operations in the diff ID, see [ADR 0365](0365-file-host-connectors.md) item 16.
38. Studio has no workspace cache for hosted images. The browser loads hosted images directly. For the core image reader, including the 10 MiB limit and `image/` media type, see [ADR 0372](0372-artwork-and-file-fields.md) item 55.

    For an image Studio holds, the UI reads the bytes with API authorization and uses a `data:` address. See items 46 to 53 of that ADR.
39. Studio keeps a release's Album, EP or Single kind in the collection. The feed file omits it, so another app does not get the selected kind from the feed. A kept kind takes precedence.

    Without one, one track gives Single and every other count, including zero, gives Album. The count never gives EP. A playlist and a publisher feed have no kind. A music release with live items and no track uses the zero-track rule. The core uses musicindex-lib and musicindex ADR 0080 R-WORD-1.
40. "Kind" offers "From the tracks", "Album", "EP" and "Single". The default is "From the tracks". Its label includes the kind from the current tracks even when a different kind is selected, for example "From the tracks (Single)". With no tracks it says "From the tracks (no tracks yet)". The form hint is "Studio shows this kind. The feed file has no tag for it."
41. "Kind" is in "This release" on the first tab. It saves at once, outside the draft, with "Saves at once. The feed file has no tag for the kind." Settings has no "Kind" menu. Studio hides "Kind" on playlists, publisher feeds and feeds with live shows only.

    The tile, list row, feed head and left panel show the kind. A release with no known kind has no type label. See [ADR 0373](0373-editor-pages-and-fields.md) items 20 and 21 for the groups.

### A Release And Its Pages

42. The release fields **Artist**, **Label** and **Publisher** are in "Artist and label", after "This release". See [ADR 0373](0373-editor-pages-and-fields.md) item 20 for the group. **Artist** lists writable artist pages, then "New Artist Page…". With no artist page, it shows "Select an artist page". The menu has no empty choice. Its hint is "For two artists, write both names in Release alias."
43. "Release alias" is a closed field below **Artist**. When the draft's `itunes:author` differs from the artist page title, the section opens with that text in the alias field. An empty alias writes the artist page title to `itunes:author`. A filled alias writes that text and keeps the release on the artist page. Its hint is "Apps show \"{text}\" as the artist. The release stays on the artist page above." A later rename of the artist page does not change the written author text by itself.
44. **Label** lists writable label pages, then "Independent (no label)" and "New Label Page…". **Publisher** lists writable publisher pages, then "Self-published" and "New Publisher Page…". Each "New … Page…" opens the form with that role and selects the new page after creation.
45. The publisher that follows is the publisher directly above the label. With no label, it is the publisher of the artist's newest other independent release, or the publisher directly above the artist. If several pages qualify, Studio uses the first from A to Z. With none, it uses "Self-published".

    A publisher that follows has no hint. A different selection shows "You selected the publisher." and gives **Follow the Label Again** or **Follow the Artist Page Again**. Each Follow button sets **Publisher** to the value that follows. Changing **Artist** or **Label** updates **Publisher** only if it followed before the change.
46. A release can link to one `artist` page, one `label` page and one `hosting` page. A link with `curator` is separate. When two fields name one page, Studio keeps one link and puts both roles in its `rel`. See musicindex ADR 0097 R-ROLE-7 item 4. Until a coordination protocol lets Studios request a listing from each other, additional artists go in the alias, for example "Elm Street Duo feat. Mara Quinn".
47. A field change removes the link of its role first, then adds the selected link in the open Catalog change set. Studio keeps the page in position and shows no notice. See [ADR 0383](0383-catalog-and-overview.md) items 88, 91, 95, 99 and 132. Review writes both sides. See [ADR 0369](0369-review-and-write.md) items 19 to 22. The release fields supply the change. The release row menu has no "Artist and label…". Studio has no sheet "Artist and label of {title}".
48. The core refuses any link that would give a release a second page of one of the three level roles. The code is `role_taken`. The text is "{release} already has the {artist, label or publisher} page {page}. Change it in the fields of the release." This applies to each route that links a page to a release. A field or Catalog action that removes the old link first can replace it. A change to a page's role set skips the added role on a conflicting release link and keeps its other roles. The page shows "{N} releases keep their {role} page." with the names in a fold.
49. For an older or external file with several pages of one role, the field shows the first in file order. It gives "Also linked in the file: {names}." and **Remove the Others**. The button removes that role from the other links in one Catalog change. Studio permits a write with those links present.

    Studio writes `podcast:publisher` in the order publisher, label, artist. The user cannot reorder it. This gives the publisher first to an app that reads one entry. Stophammer takes the first publisher entry. MSP 2.0 keeps only one link if it rewrites the block. See musicindex ADR 0097 R-ROLE-7 item 5.
50. Catalog changes use the actions of [ADR 0383](0383-catalog-and-overview.md) items 83 to 88. An artist with releases at two labels changes one selection of releases at a time with "Change label…". "Sign to a label…" and "Change label…" add the selected label and its one following publisher. The Catalog has no "Also on another label…" action.

    The Add sheet hint is "For only some releases, use {action} in the ⋯ menu of the {artist or label}." Use "Change label…" or "Change publisher…". See [ADR 0383](0383-catalog-and-overview.md) item 81.
51. A release needs an artist link. A playlist or a music feed with live shows and no track needs one or more artist, label or publisher pages. Studio leaves existing unlinked feeds in the collection.

    "Link to an artist or label page" and "Linked artist and label pages" apply to playlists, shows and people. Releases use the fields in item 42. After a completed delete, Studio hides "Link to an artist or label page" and **Link to This Page**. It keeps the linked page rows. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 125 and 126.
52. The core checks the draft without a network read. A release with no artist page gets `no_artist_page`, "This release has no artist page."

    If a playlist or a music feed with only live shows has no publisher page, it gets `no_publisher_page`. Its text is "This feed has no artist, label or publisher page." The reason is "Studio cannot write it before the link."

    See [ADR 0369](0369-review-and-write.md) item 34. The Notice on a read-only feed has no action. See [ADR 0388](0388-feed-check.md) items 48, 51 and 73 for the row or sheet.

    **Link a Page** focuses **Artist** on the first release tab. For a playlist or show, it opens "Linked artist and label pages".
53. Review and the write route refuse a write without the required link. A delete and a write of a feed hidden from apps can proceed. A change set or a write with a show grant can also proceed. See [ADR 0369](0369-review-and-write.md) items 29 to 34 for the disabled write, "Link an artist page first." and "Link a page first."

    For a release, its menu uses the pages from **Artist** and **Link and Continue** sets **Artist**. "New artist page…" starts from the release's `itunes:author`. A playlist or show with no eligible page uses **Make an Artist Page…**. Each entry uses the artist form, including its find flow. Studio opens Review again after the link.
54. Collection removal cleans links from page drafts under [ADR 0369](0369-review-and-write.md) items 50 to 52. This includes the artist remote item and a label link made for an unwritten release. When removal has an undo record, **Undo** restores the release and the affected drafts. Removal with pending files or pending host operations has no Undo. The confirmation says "This cannot be undone." See [ADR 0375](0375-undo-and-changed-fields.md) items 12 to 19.

### Find In An Add Form

55. Each Add form except Podcast starts with its Find row. In the release form, the row follows the parent card. The `search` icon precedes the row text. See [ADR 0374](0374-interface-components.md) item 37.

    The find sheet uses a button and title that name its action. The embedded Add sheet uses the same results without a second title. Each Music Index search sheet uses `SearchResults` for rows with covers and artist names. The core supplies the kind, track count, host, role and writable state. The UI groups and displays the rows under [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md).

   | Form | Button | Sheet title |
   | --- | --- | --- |
   | Release | Find a Release to Copy | Find a release to copy |
   | Artist | Find an Artist Page | Find an artist page |
   | Label | Find a Label Page | Find a label page |
   | Publisher | Find a Publisher Page | Find a publisher page |
   | Publisher type without a role | Find an Artist or Label Page | Find an artist or label page |
   | Show | Find a Show to Copy | Find a show to copy |
   | Playlist | Find a Playlist to Copy | Find a playlist to copy |

56. The field "Name or feed address" gets focus when the sheet opens. A feed address reads and adds that feed with **Add This Address**. Below the results, **Add from a File Host Folder…** opens the folder import when there is a connected file host. **Add from MSP 2.0 Backups…** opens MSP 2.0 import. These are the entry points within the find sheet. The separate Add page is absent.
57. The Release form shows releases and artist results. Show and Playlist show their own kinds. Each form with a Find row can show a result that Music Index gives without a kind. In the Release form, an artist row opens that artist's releases with **‹ Results**. On those releases, the same add and copy actions apply.

    The group title is "Releases". A release result shows its kind and artist, for example "Single · Ann Walker". With no stated kind or track count, it shows only the artist. See [ADR 0384](0384-library-and-file-operations.md) item 99.
58. A result on a connected file host shows "Yours". Selecting it adds the existing feed and preserves its identity and files with `POST /api/v1/feeds/import`. A result in the collection shows "In Studio" and opens the feed. When both marks apply, they show as "Yours · In Studio". After an import, Studio opens the added feed. For navigation after creation and the return to Catalog, see [ADR 0383](0383-catalog-and-overview.md) item 107.

    A page form handles publisher results as in items 63 and 64. For a release, show or playlist in a page form, item 65 also applies to results with "Yours" or "In Studio".

### Copy A Different Feed

59. Studio reads a different feed before it fills the form. It requests the preview with `GET /api/v1/feeds/copy-preview?url=…`. The preview says "Copies {n} tracks and {m} payment recipients from {title}." It uses the singular for one, and it omits a part with the count zero. For a publisher feed, it says "Copies {n} linked feeds from {title}." With no part, it says "Copies the description and the artwork from {title}."

    The source title and author fill the form. The draft keeps the title and author that the user submits. It gets the source description, artwork, website and channel recipients.

    It also gets each item's title, enclosure, duration, artwork, description and recipients. A copy of a publisher feed also gets its remote items.

    For Show and Playlist, the add and copy rules apply to each result. A release keeps the selected parent. The source author fills "Artist name". If the source author differs from the parent name, the form says "The payments go to the recipients of {title}. Examine them on the tab Payments before the write." Studio sends the source address in `copy_from` to `POST /api/v1/feeds/new`. Review shows each copied value.
60. The copy gets new item GUIDs. When a file host that keeps names gives a public address, the copy gets its own self link and a new `podcast:guid` from that address. The placeholder rule applies to that host without a public address. A site that renames files uses a random UUIDv4. The core sets the self link on the next upload only when it knows the address and "This site keeps the address when I replace a file" is on. Otherwise, it omits the self link and any `itunes:new-feed-url` that names the feed itself. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 9 and 10. For source host values, fees, OP3, check boxes and recipient splits, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 179 to 182.

    The copy preview gives the count of recipients outside the source-host group. If that count is zero and the user selects all grouped recipients for omission, the hint appears below the group. It says "The release then has no payment recipient. Add your address on the tab Payments after the make." The hint does not stop creation. The release checklist still asks for a recipient.
61. The copy can bring files to its own file host as [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 176 to 178 specify. An audio file gets `{nn}-{title}.{ext}`. `{nn}` is the track position with two digits. The lower-case track title uses one hyphen for each run of characters outside letters and digits.

    The channel image gets `cover.{ext}`. Other images get `image-{n}.{ext}` in feed order. The source address gives the extension, or the media type supplies it. Repeated names use `-2`, `-3` and subsequent suffixes before the extension. **Move This Release…** can copy files later.
62. When the feed file cannot be read, Music Index supplies the release title, artist name, description, artwork address and website. The form selects the kind from the track count when Music Index supplies it. The core puts the available description, artwork and website in the first draft for Review. The form says "Studio could not read the feed file of {title}. No tracks and no payment recipients are copied." If the read from `copy_from` fails during creation, the API still creates the draft and returns `copy_failed: true`. Item 69 gives the fallback in a page form.

### Find A Publisher Page Or Start One From A Release

63. The Artist, Label and Publisher forms show three groups in order: "In your collection", "Publisher feeds on Music Index" and "Releases on Music Index". Only groups with rows show. The first group matches text in the titles of collection publisher feeds with the form role or no role. This includes pages without a file host.

    A usable page shows title and type and opens on selection. A page without a role or a file host shows its state, for example "No role · No file host". It gives **Make It a {Role} Page…**, for example **Make It an Artist Page…**.
64. The second group shows publisher results from Music Index. A result for a feed in the collection has `in_studio_id` and does not show in this group. A result with a different GUID can show as a different feed. Each row gives the title and role words, for example "Nathan Abbott · Label". "Yours" follows item 58. Other publisher results say "Makes a new {role} page from it" and follow the copy rules, with the form role for the new page.
65. The third group shows the release kind and artist first, for example "Album · Nathan Abbott", then the title. With no stated kind or track count, the row has no type label. With no artist or type, the title takes the first line, with no second line. The type label follows musicindex ADR 0080 R-WORD-1. A row uses neither "Feed" nor "Release" as its type label.

    In an Artist, Label or Publisher form, a selected release, show or playlist starts a new page of the form role. It starts the step in item 66. Studio does not import, open or copy the selected feed, even when it shows "Yours" or "In Studio".
66. The release step starts with **‹ Results**. It shows no import rows. Studio reads the selected feed file before it looks for named pages and gets the start values. Studio looks for pages in `podcast:publisher` and from Music Index `publisher_feed_guid`. The Music Index page counts as an artist page if its title equals the artist name. The step considers pages with the form role or no role.
   - With a named page, it says "{release} names this publisher feed. Use it as the {role} page, or make a new {role} page." Its card shows the artwork, title, roles and host. Selecting the card acts as a result for that page in items 63 and 64.
   - When the named page is in the collection and has no role or no file host, the card also shows each missing part. Selecting the card opens the step in item 71.
   - **Make a New {Role} Page** shows when a start name is available. The named page can supply its title. For an artist without a named page, the release can supply the artist name.
67. If there is no start name, the step says "{release} names no publisher feed and no {role}. Go back and select a different result, or type the name." **Type the Name** opens the form with the link and puts the focus on "Name". The applicable hint and required mark appear next to "Name". See musicindex ADR 0111 R-REQUIRED-6. The Label hint is "{title} does not name its label. Type the name." The Publisher hint is "Type the name of the person who hosts {title}." The role code `hosting` uses publisher in all page form text.
68. A new page from a release gets no picture, description or tracks. An artist page starts with the artist name, `link` as the website and the channel recipients. The artist name comes from `itunes:author`. A label or publisher gets no website or recipients. Without a named page, it needs a name from the user.

    The role `hosting` identifies the person who hosts the feeds of other artists and labels. A hosting service can supply `itunes:owner`. That field gives no start value.

    The user can edit the values before creation. The form says "Takes the {role} of {title}. Links {title} to this page." When it takes recipients, it gives the Payments notice of item 59. Review shows each copied value.
69. The new page links the found feed. When the feed is in the collection and Studio can write it, Studio links both drafts. Otherwise, the new page gets a `podcast:remoteItem` with the found feed's GUID, address, title and medium.

    If Studio cannot read the feed, Music Index provides the artist name for the Artist form. It provides no start value for Label or Publisher. The form says "Studio could not read the feed file of {title}. Only the name is copied." The link still applies if Music Index provides the GUID and address. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 6 to 8.
70. The Add sheet of a page has its own "In your collection" group. "On Music Index" uses the publisher and release groups and steps above. A new page goes below the page of the sheet. See [ADR 0383](0383-catalog-and-overview.md) items 79, 80 and 104.
71. **Make It a {Role} Page…** opens "Make {title} a {role} page". The sheet lists each missing part. With no role, it says "Studio gives this feed the role {role}." With no file host, it offers connected file hosts and ends with **Connect the File Host of This File**. The file host actions follow [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 20 and 21.

    **Make It a {Role} Page** adds the missing role and file host as draft changes and makes the row usable. The role set follows [ADR 0383](0383-catalog-and-overview.md) item 13. The user writes the draft through Review.
72. In **Add to an Artist Page**, "Needs a step first" follows the writable artist pages. It lists unusable publisher feeds with the artist role or no role. Each item shows the title, missing state and `›`. It opens the step in item 71. A separator and **Make an Artist Page** follow the page choices.

    **Make It an Artist Page** assigns the artist to each release that the group shows. The change goes into the open Catalog change set. With no page choice, "No artist page that Studio can write." replaces the separator above **Make an Artist Page**. See [ADR 0383](0383-catalog-and-overview.md) items 91 and 149 to 151.

### Found Feeds On A File Host Card

73. After **Connect**, the new host card holds one found list below its other rows. The heading is "Studio also found these feeds in this folder". It gives the found rows and **Add {N} to Studio**. The deep-folder notice goes above it.

    Studio scrolls the card into view when the found list appears. The page top keeps the other connect notices and has no found list. See [ADR 0383](0383-catalog-and-overview.md) items 114 and 115.
74. **Find Other Feeds** reads the folder again and replaces that card's list. The notice belongs to the most recent result. Each card has at most one found list. See [ADR 0365](0365-file-host-connectors.md) item 14 and [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 40 for the menu conditions.

    For the deep-folder notice, same-GUID selection and exclusion of feeds already in the collection, see [ADR 0383](0383-catalog-and-overview.md) items 141 to 145. For unreadable folders and the report of skipped folders, see [ADR 0365](0365-file-host-connectors.md) item 15.

### The Release Link To Music Index

75. The release head shows "Open on musicindex.org" below the feed address when Music Index holds the feed. The link uses `https://musicindex.org/#feed={podcast:guid}`, as on the People page, and opens in the system browser. When Music Index does not hold the feed, the head says "Not in the index yet". See musicindex ADR 0085 R-LINK-1 and [ADR 0383](0383-catalog-and-overview.md) item 66.

    At 760 px or less, the head has no feed address. The last group in **⋯** shows the Music Index link or a disabled text item. When "Copy the Feed Address" is available, the Music Index item follows it. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 54.
76. `GET /api/v1/feeds/{id}/outside?index=true` supplies `held`. `true` gives the link and `false` gives the text. `null` means Studio did not ask the index, the read failed or the index has a replacement GUID. At wide width, it leaves the line empty to keep the page in place.

    A feed with no GUID, a feed hidden from apps or a deleted feed gets no link or text. A feed without a `podcast:guid` or public address has no reserved line. A hidden or deleted feed also has no reserved line. Studio sends no request for the link alone. With outside checks off in Settings, the link and text do not show. See [ADR 0388](0388-feed-check.md) items 24 and 25.

### Checks And File Operations At The Page

77. Selecting a left-panel row marked "Not checked" opens it and starts the check of its unchecked feeds. While the check runs, the row has a spinner and "Checking". At completion, it shows the current mark or no mark for current feeds. A selection with another mark or no mark starts no check. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 46 to 49 for the marks and their scope.
78. For the saved `files_connector_id` during a media move and the old files of media present at the destination, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 78 to 81. A plan with no old copy creates no hold, even when the request has `delete_later`.
79. Opening **Delete from File Host…** clears any error from the previous attempt. The third row of "What do you want to do?" is "Delete the feed", with "The feed stops working in each app." It appears only when the retire state gives `removal_done: true`.

    The final sheet is "Delete the Feed". Its first point is "✓ Music Index does not hold this feed". **Delete the Feed File** is the Review button for one feed-file deletion. For the refusal and the deleted-feed notice with **Put the File Back**, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 98 to 100, 106, 113, 118, 123, 124 and 127.
80. A completed delete suppresses **Use This File Host** and gives `host_for_address` as false. The deletion and startup make no remote file records for the deleted feed. **Put the File Back** restores its path and the usual remote records. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 19 and [ADR 0384](0384-library-and-file-operations.md) items 14 to 17.

## Rejected Options

- Ask the user which hosting situation applies. Discovery can obtain it from feed addresses.
- Make the vault the first step. Reading feeds needs no secret.
- Make practice pages or use one shared placeholder. The pages need individual GUIDs so that links work.
- Use a loopback address for a public GUID. Two users can get the same GUID.
- Keep an Add destination or a second add control. The action belongs to the collection it changes.
- Use tags to make and write a release in one action. The draft needs a selected artist, a path and Review.
- Select the release kind only from the track count. A single can have several versions.
- Use a tree of hosting, label and artist menus in the release form. The artist link is required, and the other two links are optional.
- Permit several artist or label pages for one release. A second catalog needs coordination between Studios.
- Keep a second sheet for changing Artist, Label and Publisher. The release fields give one place for the change.
- Keep only a finding for a missing required page. Review must also stop the write.
- Use two actions on each result or keep a separate Add One You Have page. The add form supplies one entry to these flows.
- Preserve copied item GUIDs. Music Index can mix entries with the same GUID.
- Change all source-host values without a choice, or ask for a new payment address in the copy form. The preview gives selection and the checklist handles missing recipients.
- Copy media only from a later action, or use the file names from the source host. The copy offers to bring files and names them from their use.
- Show only pages, or only the named-page card after a release. A release can supply the values for a new page.
- Keep the found list at the top of File hosts. That position separates the list from its file host.
- Combine a collection result and an index result by title. Equal titles can identify different feeds.
- Send the user from an unusable artist page to Catalog. The menu keeps the release group while the user supplies the missing parts.
- Always show the Music Index link, or add it as a second control in the write result. A new feed can still have no page in the index.

## Open Points

- The first-step rows can offer another artist or label after step 3 makes the first child. The rows remain as [ADR 0383](0383-catalog-and-overview.md) items 109 and 110 give them.
- The operator can review the step 2 button names. The mockups give **Next** and **Connect and Continue**. Item 9 gives the accepted names.
- Implement the Welcome search design in item 13. The page search finds a page by its title. For a page with a different title, follow `podcast:publisher` from the release. Examine whether the release search result supplies its page. See [finding 205](../reviews/2026-11-23-ui-findings.md#finding-205-the-found-list-of-add-from-music-index-has-no-way-to-select-all-rows).
- Decide whether a release field change needs an exception to the notice rule of [ADR 0383](0383-catalog-and-overview.md) item 95.
- The operator can review whether only a write sets `files_connector_id`. That choice would require `host_operations` to read the pending value for "Media files only". See [ADR 0382](0382-feed-moves-retirement-and-copies.md) Open Points.
- The rank of curator remains open in musicindex ADR 0097. It has no effect on the current publisher, label and artist sequence.
- Start a new desktop and server collection. Move the new pages to a real file host, and check the addresses and links. On the server, also start as a label, connect a file host, supply the first artist and write both pages through Review.
- On the server, select **I make music**. Keep "Try it here (temporary)". Make the artist page. Connect a file host and move the page to it. Check that the hosted feed has a real GUID. Add a release from the artist page. Check that Review writes both feeds and that the release links to the artist page.
- Make an artist page with a picture on desktop and server. Write it through Review. Check that the hosted feed gives the picture address on the file host. Open the picture.
- In the desktop app, make an EP from its artist page. Check the tile and its place below the artist. Change the title of an unlinked release and check the refusal and page link in Review.
- On a desktop candidate, copy a release from Music Index. Examine its tracks and payment recipients in Review.
- In `tj`, use **Make an Artist Page** on a "No artist yet" group. Search for "elija", select "Elijah Lied" and check the new artist form and its name.
- Delete a test release that is not hidden with **Delete from File Host…**. Then use **Put the File Back**.
- On an iPhone, open "Open on musicindex.org" from a held release's **⋯** menu. Check that it opens in a new tab. Select "Copy the Feed Address" from the same menu. Paste the address into a different app. In a narrow desktop window, check that the link opens in the system browser.
- On an iPhone, touch the empty search field in "Add from Music Index". Check that the keyboard opens and no list appears. Type "art". Check that only "artist:" shows and that it does not cover the title.
- See the [operator human checks](../runbooks/operator-human-checks.md) for the current device and collection checks.

## How This Decision Is Checked

- `crates/api/ui-tests/welcome.test.mjs` checks the Welcome state, step names, picker groups and defaults, and the requests and retries for pages and a picture.
- `crates/api/ui-tests/welcome.test.mjs` checks placeholder and expiry texts. It checks that the first steps omit "feed" and that only an artist page offers the release action.
- `crates/core/src/discover.rs` checks link following, GUID resolution and truncation at `MAX_DISCOVERED_FEEDS`. The constant is 100.
- `crates/core/tests/placeholder_guid.rs` checks distinct placeholders, the write without an announcement, and replacement of placeholder GUIDs and track addresses.
- `crates/api/ui-tests/media.test.mjs` checks playback of a placeholder address from a held file.
- `crates/api/src/tests.rs` checks one temporary area in the user folder, expiry after seven days and retention of drafts.
- `crates/api/src/tests.rs` checks a path conflict, a kind change without a draft edit, a second artist link refusal and copy results. It checks the artist and publisher drafts from a found release and the absence of a hold when no old copy exists.
- `crates/api/src/tests.rs` checks the kept kind, inherited links and the write exception for an open change set.
- `crates/api/src/tests.rs` checks removal of written and unwritten releases, cleanup of page drafts and restoration by Undo.
- `crates/api/src/tests.rs` checks `held` for a held feed, an absent feed, a replaced GUID, a failed read and a request without `index=true`.
- `crates/api/src/tests.rs` checks restoration of the media host after discard and retention of the new host after a write. It checks the old copies of a file that already exists on the target host.
- `crates/api/ui-tests/addfeeds.test.mjs` checks Add entries, action wording, file name suggestions and search groups. It checks the found-release step and the missing-role or file-host sheet model. It checks the fields, the release field order, the required parent and the absence of "Start from". It checks the UI source for the artist releases route, the copy preview and `copy_from`.
- `crates/api/ui-tests/new-release-flow.test.mjs` checks when a new release or a copy opens "Add tracks".
- `crates/core/src/feed.rs` checks the kind from the track count and the priority of a kept kind.
- `crates/core/src/feed_check.rs` checks the required page links of releases, playlists and shows.
- `crates/core/tests/publisher.rs` checks duplicate-role refusal, label replacement and Undo. It checks combined roles, alias values and the publisher link order.
- `crates/api/ui-tests/movepages.test.mjs` checks the release menus, the publisher that follows, Follow buttons, extra-link hints and alias state.
- `crates/core/tests/pipeline.rs` checks OP3 replacement, omission of selected source-host values and the address of the remaining recipient.
- `crates/api/ui-tests/copyvalues.test.mjs` checks the copy text, the media option, source host values and the missing-recipient hint.
- `crates/api/ui-tests/outsidecheck.test.mjs` checks the Music Index link or text by `held` value and feed state. It checks the reserved line and the absence of **Use This File Host** after deletion.
- `crates/api/ui-tests/feeddelete.test.mjs` checks dismissal of the previous error and the text of the first point of the final delete sheet.
- `crates/api/ui-tests/searchresults.test.mjs` checks for `SearchResults` in each search module. `crates/api/ui-tests/words.test.mjs` checks publisher wording in the page form.
- `crates/api/ui-tests/hostcard.test.mjs` checks the found list placement model.
- `crates/api/ui-tests/shell.test.mjs` checks the missing-step menu section and the empty-menu line. It checks one `add-tracks` action and the absence of `add-track` and `import` in the outline. It checks Album, EP, Single and the absence of a label for an unknown kind.
- Use `tools/drive-ui.mjs` and screenshots in both themes at 1280 px and 390 px. Check the start sheet with a picture, without one and with a picture error. Check the open and closed picker with zero and two connected hosts. Select "Upload it yourself" in step 2. Check the open and closed picker. Check each step 3 form and the new page.
- On the desktop, make an artist page and an album in the default folder. Write both feeds. Move both feeds to a file host with a public address. On the server, use the temporary area. Check both themes at 1100 px and at 390 px with touch. Check the default hosts, first write and placeholder replacement at those widths.
- At 1280 px and 390 px, check the Add menu and release form with and without a parent. Use `$edges()` for the add screens.
- Use 1280 px in Dark and 390 px in Light. Check the last Releases row and the initial artist name. Make the release. Check that its page opens and the artist page lists it. Change the type and role. Check the sheet title after each change.
- Use 1280 px in Light and 390 px in Dark. Check the release form from an artist page. Check Kind on the first tab and one tile of each kind. Check the finding and Review refusal. Run the fit checks.
- At 1280 px and 390 px, open the release tab and its alias field. Change **Label** with **Publisher** following. Use **Undo**. Check the missing title and missing artist card in both themes.
- At 1280 px and 390 px, check the Music Index link and text. Examine the left-panel status during a check.
- Use 1100 px and 390 px for the find sheets. Check the results, "Yours" mark, import rows and payment warning. Check the artist's releases with **‹ Results**.
- Use 1280 px and 390 px for the copy form. Check the copy options, source values, OP3 line and missing-recipient hint. Check the fit at 390 px and 761 px. The operator examines the flow after the agent check.
- In both themes at 1280 px and 390 px, check the Label search groups, named card and no-name step. After **Type the Name**, check the focus and hint beside "Name". Check the Label sheet fit at 390 px and 761 px.
- Use 1280 px in both themes and 390 px. After **Connect**, check that the card has one found list and one deep-folder notice. In `tj`, search for "elija" in "Find an artist page". Check Elijah Lied in the first group, "In your collection". Check three feeds under "Needs a step first". Check the role line and file host dropdown in "Make Elijah Lied an artist page".
- Open Points gives the human checks for this ADR. The iPhone track-add check is in [ADR 0371](0371-tracks-audio-files-and-dates.md) Open Points.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0020 | 1: 1, 2, 3, 13. 2: 1, 2. 3: 14. 4: 14. 5: 14. 6: 14. 7: 15. 8: 16. 9: 16. 10: 16. 11: 15. 12: 15. 13: 17. 14: 17. 15: 17. Invariants: 14. Consequences: 16, 17. |
| ADR 0032 | 1: 37. 2: 37. 3: 37. 4: 37. 5: 37. 6: 28, 32, 34. 7: 18, 19, 32. 8: 18, 20, 30. 9: 32. 10: 37. 11: 37. 12: 37. 13: 38. 14: 38. Invariants: 32, 37 and the write and grant owners. Consequences: 37. |
| ADR 0072 | 1: 24. 2: 24. 3: 1, 2. 4: 55, 56. 5: removed with the separate Add page. 6: 15, 58. Invariants: 24. The Add page stack is removed. |
| ADR 0122 | 1: 7. 2: 8. 3: 8, 22. 4: 8, 9. 5: 18. 6: 18. 7: 18. 8: 19. 9: 22. 10: 22. 11: 23. 12: 20. 13: 20. 14: 21. 15: 21. Consequences and non-goals: 7 to 9, 18 to 23. Human check: Open Points. |
| ADR 0164 | 1: 25. 2: 25, 34. 3: 12, 35, 36. 4: 35. 5: 35. 6: 25. 7: 31, 33. Consequences: 25, 31, 35. |
| ADR 0212 | 1: 24, 55, 56. 2: removed with the separate Add page. 3: 56. 4: 28, 56. 5: 1, 12, 24. 6: 27. 7: 27, 34. 8: 34, 55. 9: 28. 10: 29. 11: 29, 30. 12: 30. 13: 30. 14: 25, 31, 33. 15: 36. 16: 36. 17: 36. 18: 36. Invariants: 24, 27, 36, 56. |
| ADR 0220 | 1: 75. 2: 76. 3: 75, 76. 4: 75. 5: 76. Consequences: 75, 76. |
| ADR 0256 | 1: 12, 24, 25. 2: 24, 26, 56. 3: 27. 4: 25, 26. 5: 26. 6: 28, 29, 30, 33, 34, 55. 7: 35. 8: 35. 9: 42, 47. 10: 39. 11: 39. 12: 40. 13: 41. 14: 41. 15: 39. 16: 40, 41. 17: 51. 18: 52. 19: 52, 53. 20: 52. 21: 53. 22: 53. 23: 52. 24: 51. 25: 32. 26: 34. 27: 1, 2, 12. Consequences: 26, 39, 41, 53. Human check: Open Points. |
| ADR 0257 | 1: 42, 51. 2: 42. 3: 43. 4: 44. 5: 44, 45. 6: 44. 7: 46. 8: 47. 9: 46. 10: 48. 10a: 48. 11: 49. 12: 49. 13: 46. 14: 50. 15: 45, 50. 16: 42, 47. 16a: 35. 17: 42, 47. 18: 52. 19: 53. 20: 51. Non-goals: 43, 46, 51. Open points: 49 and Open Points. |
| ADR 0261 | 1: 24. 2: 24, 25, 26. 3: 24, 27, 33, 34. 5: 25. 6: 31. 7: 31. 8: 33. 9: 33. 10: 33. 11: 34, 55, 56, 57. 12: 34. 13: 34. 14: 62. 15: 59, 62. 17: 77. 18: 77. 19: 77. 20: 78. 21: 78. 22: 78. 23: 78. 24: 79. 25: 79. 26: 79. 27: 79. 28: 80. 29: 80. 30: 80. 31: 78. 33: 35, 51, 52, 53. Consequences: 24, 33, 78, 80. Open point and human check: Open Points. |
| ADR 0297 | 1: 24, 56. 2: 55, 57, 63, 64, 65. 3: 56. 4: 56. 5: 28. 6: 58, 64. 7: 58, 63, 64. 8: 59. 9: 59, 60. 10: 34, 59. 11: 60, 61. 12: 59. 13: 57. 14: 62, 69. 15: 54. 16: 58, 65, 68, 69. 17: 66, 67. 18: 64. 19: 67, 68. 20: 59, 67, 68. 21: 69. 22: 69. 23: 53, 66, 67, 68, 69. 24: 57, 58, 59, 60, 61. 25: 63, 64. Consequences: 55, 56, 59 to 61, 65, 67 to 69. Human check: Open Points. |
| ADR 0298 | 1: 55, 63, 64, 65. 2: 63. 3: 64. 4: 63, 64. 5: 65. 6: 65, 66. 7: 66. 8: 66. 9: 66. 10: 66, 68. 11: 67. 12: 67. 13: 31, 55, 67. 14: 70. 15: 70. 16: 55. 17: 55. Invariants: 55, 63, 66. Consequences: 55, 63 to 67. |
| ADR 0338 | 1: 1. 2: 2, 13, 56. 3: 3. 4: 4. 5: 5, 6, 11. 6: 7. 7: 8. 8: 8. 9: 9. 10: 9. 11: 10. 12: 10. 13: 10, 11. 14: 11, 29. 15: 12. 16: 12, 35, 36. 17: 12, 31. 18: 1, 2, 13, 14, 15, 16, 17. Consequences and non-goals: 4, 8 to 12. Open points and human check: Open Points. |
| ADR 0350 | 1: 73. 2: 73. 3: 73. 4: 74. 5: 63. 6: 63. 7: 63. 8: 63. 9: 71. 10: 71. 11: 64. 12: 72. 13: 72. 14: 71, 72. 15: 72. Consequences: 63, 71 to 74. |
