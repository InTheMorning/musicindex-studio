> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0297: Find On Music Index In An Add Form

- Status: Superseded by ADR 0381
- Date: 2026-12-03
- Owner: operator
- Accepted: 2026-12-03. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `d6836ee`). ADR 0233 had three "Changed by" lines, and ADR 0298 changes ADR 0233 and ADR 0238. Thus the rule applies to a part of area 5, "Add and release fields", of the ADR consolidation plan. This ADR makes no new decision, and it restates each live rule of the ADRs that it supersedes, with their changes.
- Supersedes: [ADR 0233](0233-each-add-form-finds-on-music-index-and-copies-the-found-feed.md), Each Add Form Finds On Music Index And Copies The Found Feed.
- Supersedes: [ADR 0238](0238-a-found-release-gives-the-page-of-each-role.md), A Found Release Gives The Page Of Each Role.
- Supersedes: [ADR 0292](0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md) items 1 to 7, A Copy Names A Missing Recipient, Brought Files Get Track Names, And The Sheet Line Names The Change. Items 9 and 11 restate them. ADR 0345 items 87 and 97 restate its items 8 to 10.
- Changed by: [ADR 0298](0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 1 to 14, on 2026-12-03. Items 2, 17, 18 and 20: a page form shows three groups, and a found release opens a step with a line, a card and one button. Item 25: the Publisher form shows publisher feeds.
- Changes: [ADR 0212](0212-the-add-pages.md) item 1. The page with the rows "By address or name", "From a file host folder" and "From MSP 2.0 backups" goes. Its three ways to add are in the sheet "Find on Music Index" (items 1 and 3 to 6).
- Uses: [ADR 0375](../../adr/0375-undo-and-changed-fields.md), the undo of a remove. [ADR 0384](../../adr/0384-library-and-file-operations.md) items 26, 103 and 106, the download into the release folder and the link of a new release to its artist page. [ADR 0261](0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) items 9 to 15, the parent card, the row "Find on Music Index" and the values of Music Index after a failed read.
- Uses: [ADR 0383](../../adr/0383-catalog-and-overview.md) item 108 for the values of the menu **＋ Add**, and item 14 for the screen word "Publisher" of the role `hosting`. [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 6 to 8 for the two sides of a link. [ADR 0369](../../adr/0369-review-and-write.md) item 50 for the label of the remove of a release that was never written. [ADR 0369](../../adr/0369-review-and-write.md) items 31 and 32 for the form that makes an artist page from Review.
- Uses: [ADR 0369](../../adr/0369-review-and-write.md) item 52, [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) items 176 to 182. Items 9, 11 and 15 restate their changes of the copy and of the remove. These two ADRs stay current for their other areas.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the rules that the core applies, and for no feed rule in the UI. [ADR 0372](../../adr/0372-artwork-and-file-fields.md) for the OP3 prefix. [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) item 9 for the GUID of a copy on a `manual` file host.
- Source: the archived ADRs keep their context, their sources, their alternatives and the operator selection of each rule. The source of ADR 0233 is the desktop check of rc.30 (`docs/reviews/2026-11-20-rc29-human-check.md`, findings 1, 2, 4 and 5). The source of ADR 0238 is the import of 2026-11-21, which made a release in the Artist form.

## Context

ADR 0233 gave the row "Find on Music Index" in each add form, and the copy of a found feed, on 2026-11-20. Then three subsequent ADRs changed it:

- ADR 0234 item 11 changed item 15. The remove of a written release also clears a link that only the draft of a page has.
- ADR 0238 changed items 6 to 9 for the Artist, Label and Hosting forms. In these forms, a found release gives a new page of the role of the form.
- ADR 0291 items 1 to 11 changed items 9 and 11. A copy can bring its files to the file host of the release. The form names the values that point to the host of the source.

ADR 0233 then had three "Changed by" lines, the limit of the global decision of 2026-11-14. ADR 0298 changes ADR 0233 and ADR 0238 again. Thus this ADR restates ADR 0233 and ADR 0238 in one document, and ADR 0298 changes this ADR.

Items 1 to 15 of this ADR are items 1 to 15 of ADR 0233, with each change in them. A citation "ADR 0233 item N" in an earlier record thus finds its rule at item N of this ADR. Items 16 to 24 restate ADR 0238 items 1 to 9. A citation "ADR 0238 item N" finds its rule at item N + 15 of this ADR.

ADR 0234 and ADR 0291 stay current, because they have items in other areas. Item 15 restates ADR 0234 item 11. Items 9 and 11 restate ADR 0291 items 1 to 11. ADR 0292 items 1 to 7 changed ADR 0291 item 2 and added a hint line to the copy form. Items 9 and 11 also restate these changes.

Three subsequent ADRs changed a rule of ADR 0233 or ADR 0238 with no "Changed by" line:

- ADR 0240 item 1 added a role value to the menu **＋ Add** on 2026-11-21. ADR 0254 item 44 gave it the name Publisher. ADR 0345 item 108 now holds the values of the menu, and item 1 restates them.
- ADR 0285 item 3 gives the label **Discard the Release…** to the remove of a release that was never written. Item 15 uses that label.
- ADR 0251 item 13 removed the button **Make an Artist Page…** from the refusal panel of a release. ADR 0238 item 8 named that button. Item 23 names the current entries of ADR 0271 item 6.

ADR 0238 named the form of the role `hosting` "Hosting". ADR 0345 item 14 gives the screen word "Publisher" to that role. This ADR names it the Publisher form, and the role code stays `hosting`.

This ADR keeps the "Changes" line of ADR 0233 that names a current ADR, ADR 0212. ADR 0233 also changed ADR 0230 and ADR 0232, which are archived. ADR 0261 and ADR 0345 hold their live rules now. The "Changes" line of ADR 0238 named ADR 0233 items 6 to 9. Items 6 to 9 now name items 16 to 24 for a page form.

## Decision

### Find On Music Index In Each Form

1. The menu **＋ Add** has the values of ADR 0345 item 108, in this sequence: Release, Artist, Label, Publisher, Show, Playlist. It has no separator and no **Add One You Have…**. The page **Add One You Have** goes.
2. Each form starts with a find row, after the parent card of a release (ADR 0261 item 11). The rows are **Find a Release to Copy**, **Find an Artist Page**, **Find a Label Page**, **Find a Publisher Page**, **Find an Artist or Label Page**, **Find a Show to Copy** and **Find a Playlist to Copy**. The search shows only results of the kind of the form:
   - Releases and artists for Release.
   - Artists for Artist, and labels for Label.
   - Shows for Show, and playlists for Playlist.
   - A result that Music Index gives with no kind shows in each form.

   Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
3. Below the results, the sheet has the rows **Add from a File Host Folder…** and **Add from MSP 2.0 Backups…**. They open the flows of ADR 0212 item 1. The folder row shows only when a file host is connected.
4. A feed address in the search field reads that feed, as "By address or name" did.
5. A form that needs a file host and has none shows the step to connect one, as the page **Add One You Have** did.

### A Found Feed That Is Yours

6. A result whose feed address is on a connected file host shows the mark "Yours". A selection adds that same feed to Studio, with its identity and its file, as "By address or name" did (`POST /api/v1/feeds/import`). It makes no copy. In a page form, items 16 to 24 apply to a found feed in place of this item.
7. A result that is in the collection already shows "In Studio". A selection opens it. In a page form, items 16 to 24 apply to a found feed in place of this item.

### A Copy Of A Different Feed

8. A selection of a different result reads the feed file of the found feed. The form then shows the line "Copies {n} tracks and {m} payment recipients from {title}." In a page form, items 16 to 24 apply to a found feed in place of items 8 and 9.
9. The new feed gets each value of the found feed: the title, the author, the description, the artwork, the website and the value recipients of the feed. It also gets each item with its title, enclosure, duration, artwork, description and value recipients. A publisher feed also gets the remote items of the found feed. These rules apply to the values that point to the host of the source:
   - The core finds each value of the found feed that points to the host of the source (ADR 0291 item 7):
     - An OP3 prefix with the GUID of the source feed (ADR 0076).
     - A website whose host name is the host name of the source feed address.
     - A recipient that has the same address and the same `customKey` in each track, with a different `customValue` in each track. A host that holds one account for each track gives this pattern. An account of the artist has one `customValue` in each track, and it is not in this group.
   - The copy always puts the GUID of the new feed in each OP3 prefix. The form shows the line "Play counter: OP3 counts the plays of the new release." (ADR 0291 item 8).
   - The form shows the group "{n} values point to {host}" with one checkbox for each website and each recipient of the group. Each checkbox says "Leave out …" and is selected at the start. `{host}` is the host name of the source feed address, with no `www.` (ADR 0291 item 9).
   - The UI sends the selection only. The core leaves out each selected value when it makes the feed (ADR 0065). The splits of the other recipients do not change (ADR 0291 item 10).
   - A value that the user keeps shows in Review as each other copied value (ADR 0291 item 11).
   - The selection can leave no payment recipient in the channel and in each track. Then the form shows one hint line below the group: "The release then has no payment recipient. Add your address on the tab Payments after the make." (ADR 0292 item 1).
   - The copy preview gives the number of recipients that are not in the group. The UI shows the hint line when that number is 0 and each recipient of the group is selected (ADR 0292 item 2).
   - The hint line does not stop the make. The release checklist asks for a recipient after the make, as before (ADR 0292 item 3).
10. The parent of the form stays the parent of the new release (ADR 0261 item 9). The artist name of the found feed fills "Artist name".
11. The new feed gets its own identity: a new `podcast:guid` from its address, its own self link and a new guid for each item. On a `manual` file host, ADR 0293 item 6 gives the `podcast:guid` of a copy. A copy can bring its files to the file host of the release:
    - The form of a copy shows the checkbox "Bring the {n} audio files and the cover to my file host". It shows when the found feed has one or more enclosures or images and the new release has a file host. The checkbox is selected at the start. The line below names the file host. When each enclosure gives a `length`, the line also gives the total size (ADR 0291 item 1).
    - With the checkbox, Studio downloads each file into the release folder of the library after the make (ADR 0291 item 2). ADR 0287 item 26 does the same for an added feed.
    - An audio file that a copy brings gets the name `{nn}-{title}.{ext}`. `{nn}` is the position of its track with two digits. `{title}` is the title of the track in lower case, with each run of other characters than letters and digits replaced by one `-` (ADR 0292 item 4).
    - The image of the channel gets the name `cover.{ext}`. Each other image gets `image-{n}.{ext}`, in the sequence of the feed (ADR 0292 item 5).
    - `{ext}` is the extension of the source address. With no extension, the media type gives it (ADR 0292 item 6). When two names are the same, the second name gets `-2`, the third `-3`, and so on (ADR 0292 item 7).
    - When the downloads end, Studio adds to the draft the file operations that put each downloaded file on the file host of the release. It changes each address in the draft, as a move of a release does. The first write puts the files on the file host before it writes the feed. Review shows each new address (ADR 0291 item 3).
    - A file that does not download keeps the address of the source. The Files page of the release names it, and the user can drop the file (ADR 0291 item 4).
    - Studio deletes nothing on the source host. The source feed keeps its files (ADR 0291 item 5).
    - Without the checkbox, the copy keeps each address of the source (ADR 0291 item 6). **Move This Release…** can copy the files later.
12. When the author of the found feed is not the name of the parent, the form shows: "The payments go to the recipients of {title}. Examine them on **Value Routes** before the write." Review shows each copied value before the first write.
13. In the form of a release, a selection of an artist row shows the releases of that artist on Music Index, with the back row **‹ Results**. A selection of one of these releases follows items 6 to 12.
14. When Studio cannot read the feed file, the form fills the values that Music Index gives, as ADR 0261 items 14 and 15 give. It says: "Studio could not read the feed file of {title}. No tracks and no payment recipients are copied." In a page form, item 22 applies in place of this item.

### The Remove Of A Release Clears The Links Of Its Make

15. The remove of a release from the collection also removes the changes that its make put in the drafts of other feeds:
    - For a release that was never written, the remove takes out these changes. The remove of such a release has the label **Discard the Release…** (ADR 0285 item 3).
      - The remote item in the draft of its artist page (ADR 0287 item 106).
      - Its link to the label page.
    - For a written release, **Remove from Collection** removes its remote item from the draft of each page whose written file does not name the release. A link that the written file of the page has stays in the draft, because only a write of the page can remove it (ADR 0234 item 11).
    - When such a draft then has no change except the build date, the draft goes. **Undo** gives back the release and these changes (ADR 0227).

### A Found Feed In A Page Form

In items 16 to 24, a page form is the Artist, Label or Publisher form. The Publisher form makes a page with the role `hosting`. A found feed is a feed result of the search that is not a publisher feed: a release, a show or a playlist. `{role}` in a text names the role with its screen word (ADR 0345 item 14).

16. In a page form, a selected found feed makes a new page of the role of the form. The page gets the values of that feed. Studio does not import, open or copy the found feed, also when the result shows "Yours" or "In Studio".
17. Studio reads the feed file of the found feed, as item 8 does. The found feed can name pages in `podcast:publisher`, and Music Index can give a page for it (`publisher_feed_guid`). The page of Music Index is an artist page when its title is the artist of the feed. Each page with the role of the form, or with no role, shows first in a list with the back row **‹ Results**. A selection of that page follows items 6 to 12. The last row is "Make a new {role} page from {title}".
18. A result that is a publisher feed keeps items 6 to 12. The new page gets the role of the form.
19. The new page gets these start values from the found feed. The user can edit each value before the make.

    | Form | Name | Website | Payment recipients |
    | --- | --- | --- | --- |
    | Artist | The artist name (`itunes:author`) | `link` | The recipients of the channel |
    | Label | Empty | None | None |
    | Publisher | Empty | None | None |

    The role `hosting` is a person who hosts the feeds of other artists and labels, not a hosting service. `itunes:owner` is frequently the hosting service, for example "Wavlake", so it gives no start value. A feed does not name its label. The new page gets no picture, no description and no tracks.
20. The form shows the line "Takes the {role} of {title}. Links {title} to this page." With payment recipients, it also shows "The payments go to the recipients of {title}. Examine them on **Value Routes** before the write." When the name is empty, the Label form shows "{title} does not name its label. Type the name." The Publisher form shows "Type the name of the person who hosts {title}." Review shows each copied value before the first write.
21. The new page links the found feed. When the found feed is in the collection, Studio links the two drafts (ADR 0327 items 6 to 8). For a found feed that is not in the collection, the new page gets a `podcast:remoteItem` of that feed. It has the GUID, the address, the title and the medium of the feed.
22. When Studio cannot read the feed file, the start values come from Music Index. The Artist form gets the artist name. The other forms get no value. The form says: "Studio could not read the feed file of {title}. Only the name is copied." When Music Index gives the GUID and the address of the feed, item 21 applies.
23. The form that makes an artist page from the refusal panel of Review follows items 16 to 22. ADR 0271 item 6 gives the two entries to that form: the choice "New artist page…" for a release, and the button **Make an Artist Page…** for a playlist and a show feed.
24. The Show and Playlist forms keep items 6 to 12 for each result.

## Open Points

This consolidation found no conflict between the restated records. It found one rule that no record gives:

25. No record gives the kind of the results of the form Publisher. ADR 0295 item 108 added that form after ADR 0233, and item 2 lists no kind for it. The code shows publisher feeds. A subsequent decision gives the kind.

## Alternatives Considered

The archived ADRs give the alternatives of each rule. These are the important alternatives:

- Two actions on each result, **Add to Studio** and **Use as a Start**. Not chosen by the operator (ADR 0233).
- Keep the start values only (ADR 0230 items 14 to 16). Not chosen by the operator (ADR 0233).
- Keep **Add One You Have…** in the menu. Not chosen by the operator (ADR 0233).
- Move the three ways to add to the page **File hosts**. Not chosen by the operator (ADR 0233).
- Copy the item guids of the found feed. Not chosen: two feeds with the same item guids can mix in Music Index (ADR 0233).
- A copy brings no file, and a button on the Files page of the release brings them later. Not selected by the operator (ADR 0291, finding 45).
- A copy changes each value of the source host with no question, or Review shows only a note. Not selected by the operator (ADR 0291, finding 46).
- An address field in the copy form when no recipient is left. Not selected by the operator (ADR 0292, finding 61).
- A brought file keeps the name of the source host. Not selected by the operator (ADR 0292).

## Consequences

- One sheet adds each kind of feed: a feed that is yours, a copy of a different feed, a folder and a backup.
- A copy of a release of a different artist sends payments to that artist until the user changes the value recipients. Item 12 warns about this. Item 9 leaves out the recipients of the source host that the user selects.
- Without the checkbox of item 11, a copied release plays its audio from the addresses of the found feed until a move. With the checkbox, the first write puts the files on the file host of the release, and Review shows the new addresses.
- A copy of a Wavlake release pays the address of the artist only, when the user keeps the two selected checkboxes of item 9. When the Wavlake node is the only recipient, the form shows the hint line of item 9.
- The brought files of a copy have the names of their tracks, for example `01-all-apology.mp3`, and the cover is `cover.jpg`.
- A release with no artist, label or publisher page on Music Index can start each of these pages in one selection.
- A found feed in a page form does not do the same thing as in the Release form. The line of item 20 tells the user before the make.
- A feed does not name its label or the person who hosts it. The Label and Publisher forms ask for the name, and keep the link of item 21.
- The code comments, the test names and the test messages in `crates/` that name ADR 0233 and ADR 0238 stay. The item map resolves them. A subsequent task changes them to the items of this ADR.

## How This Decision Is Checked

Mechanical. Each test below exists. Its name or its message can name an archived ADR, and the item map gives the new item.

- `crates/api/ui-tests/addfeeds.test.mjs`:
  - "the add menu of Releases has the values of ADR 0240 item 1 in their sequence" (item 1). The menu of the top page gives the six values in their sequence. The three role values open the publisher form with their roles.
  - "the search sheet gives the two import rows and hides the folder row without a host" (item 3).
  - "each add form shows the role rows of its kind and each row with no role" (item 2). It examines the forms of a release, an artist, a label, a show and a playlist. It does not examine the Publisher form.
  - "an artist row of a release form opens the releases of that artist" (item 13). It examines only which rows are artist rows.
  - "found-feed marks and copy values use the route fields" (items 6 and 7). It gives the marks "Yours" and "In Studio", and the two together.
  - "the add sheet uses the Music Index routes and removes the old row message" (items 8 and 13). It is a source test of `app.js`. It finds the route of the releases of an artist, the copy preview and the field `copy_from`. It finds no text "Select a release. This row is not a release." and no page `add-feed`.
  - "a found release gives the artist form the artist, the website and the recipients", "a found release gives the label form no value and asks for the name" and "a found release gives the hosting form no value and asks for the host" (items 19 and 20).
  - "the page of Music Index is an artist page when its title is the artist" and "the page list keeps the pages of the role and the pages with no role" (item 17).
  - "an unread feed gives only the artist name to the artist form" (item 22).
- `crates/api/ui-tests/copyvalues.test.mjs`: "ADR 0291 items 7 and 9", "ADR 0291 item 8" and "ADR 0292 items 1 and 2" (item 9). They give the labels of the checkboxes, the OP3 line and the hint line. "ADR 0291 item 9 and ADR 0297 item 8" gives the singular for one value, one track and one recipient (items 8 and 9). "ADR 0291 item 1" gives the label and the line of the checkbox of item 11.
- `crates/core/tests/pipeline.rs`: `a_copy_replaces_op3_and_leaves_out_source_host_values` (item 9). A feed in the Wavlake pattern gives the website and the recipient of the source host, with its track count. A recipient with one `customValue` in each track is not in the group. A feed with one track gives no recipient in the group of the source host. The copy has the new GUID in each OP3 prefix. It has no selected website and no selected recipient, and it keeps the other recipient.
- `crates/api/src/tests.rs`:
  - `a_new_feed_copies_items_and_reports_a_failed_copy_without_refusing_the_make` (items 8, 9, 11 and 14). The preview gives the number of tracks and recipients and the author. The copy has the description, the artwork, the website, the items with their artwork and enclosures, and the recipients of an item. It has a new `podcast:guid` and new item guids. A copied release gets no remote item, and a copied publisher feed gets the remote item of the source. An address that Studio cannot read still makes the feed, and the answer gives `copy_failed`.
  - `a_new_release_with_found_values_has_them_in_its_first_draft` (item 14). The description, the artwork address and the website of the request are in the first draft.
  - `the_copy_preview_of_an_address_on_a_connected_host_is_yours` and `the_musicindex_search_marks_connected_and_collected_feeds` (items 6 and 7). The search gives `yours` and `in_studio_id`. The copy preview of an address on a connected file host gives `yours`.
  - `the_copy_preview_counts_recipients_outside_the_source_host_group` (item 9). The preview gives the number of recipients that are not in the group.
  - `a_copy_brings_files_to_its_file_host_before_the_first_write` (item 11). The preview gives the number of audio files and images, the total size and the file host. After the downloads, the draft has the addresses of the file host. A file that did not download keeps its source address. The write puts the two files on the file host with the names `01-track.mp3` and `cover.jpg`.
  - `copy_asset_names_follow_track_titles_and_media_extensions` (item 11). It gives the track name, the extension from the media type, the suffix `-2` and the name `cover.jpg`.
  - `removing_an_unwritten_release_removes_its_artist_link_and_undo_restores_both` (item 15). The remove of a release that was never written removes its remote item from the draft of its artist page, and that draft goes. **Undo** gives back both.
  - `removing_a_written_release_cleans_only_unlisted_page_drafts_and_undo_restores_them` (item 15). The remove of a written release clears its remote item from the draft of a page whose written file does not name it. The link of a page whose written file has it stays. **Undo** gives back both.
  - `an_artist_page_from_a_found_release_has_a_remote_item_and_the_recipients` (items 17, 19 and 21). The preview gives the GUID and the pages of the found feed. The new artist page has the website and the recipients of the found feed, no items and no picture. Its remote item has the GUID, the address, the title and the medium of the found feed.
  - `a_hosting_page_from_a_found_release_has_no_recipients_website_or_items` (items 19 and 21).
  - `a_found_feed_with_the_medium_music_is_refused` (item 16). The request has no medium. The route refuses the found feed for that new feed, and the test examines no request with the medium `music`.

No test examines items 4, 5, 10 and 24. No test examines the label link of item 15, or the entries of item 23. These parts of the items also have no test:

- Item 2 for the Publisher form, and item 13 for the list of releases and the back row.
- Items 12 and 14 for the texts of the form, which `app.js` gives.
- Item 9 for the splits of the other recipients. The core test examines the address of the kept recipient, not its split.
- Item 11 for the names `image-{n}` and for no delete on the source host.
- Item 16 for "Yours" and "In Studio" in a page form, and items 17 and 18 for the selection of a page and the last row.
- Item 20 for the line of the payments.
- Items 21 and 22 for the link of two drafts, and for the remote item after a failed read.

Visual (the agent session with screenshots, then the operator):

- The sheet of each form with results, at 1100 px and 390 px. The sheet shows the mark "Yours", the rows of item 3 and the warning of item 12.
- The releases of an artist row with **‹ Results**, at 1100 px and 390 px.
- The copy form at 1280 px and 390 px. It shows the checkbox of item 11, and the group, the OP3 line and the hint line of item 9.
- The fit check of the copy form at 390 px and 761 px.

ADR 0238 named no check for items 16 to 24.

Human check: a desktop check of a candidate copies a release of Music Index and examines its tracks and payment recipients in Review.

## Item Map

The map gives the item of this ADR for each item of ADR 0233 and ADR 0238. It also gives the item of each restated item of ADR 0234, ADR 0291 and ADR 0292. Last, it gives the item of each earlier item that ADR 0233 changed. "Changed" names the subsequent ADR that gave a change to the item.

| Archived item | New item |
| --- | --- |
| ADR 0233 item 1 | 1 (changed: ADR 0240 item 1, ADR 0254 item 44 and ADR 0295 item 108, the value Publisher) |
| ADR 0233 item 2 | 2 (the Publisher form of ADR 0345 item 108 shows the results of its kind) |
| ADR 0233 items 3 to 5 | 3 to 5 |
| ADR 0233 items 6 and 7 | 6 and 7 (changed: ADR 0238 item 1, items 16 to 24 in a page form) |
| ADR 0233 item 8 | 8 (changed: ADR 0238 items 2 to 7, items 16 to 24 in a page form) |
| ADR 0233 item 9 | 9 (changed: ADR 0238 items 2 to 7 in a page form. ADR 0291 items 7 to 11 and ADR 0292 items 1 to 3, the values of the source host) |
| ADR 0233 item 10 | 10 |
| ADR 0233 item 11 | 11 (changed: ADR 0291 items 1 to 6 and ADR 0292 items 4 to 7, a copy brings its files) |
| ADR 0233 items 12 and 13 | 12 and 13 |
| ADR 0233 item 14 | 14 (the values of ADR 0230 items 14 and 15 are in ADR 0261 items 14 and 15. In a page form, item 22) |
| ADR 0233 item 15 | 15 (changed: ADR 0234 item 11, a written release. ADR 0285 item 3, the label of the remove) |
| ADR 0238 item 1 | 16 |
| ADR 0238 items 2 to 7 | 17 to 22 (the Hosting form is the Publisher form, ADR 0345 item 14) |
| ADR 0238 item 8 | 23 (changed: ADR 0251 item 13 and ADR 0271 item 6, the entries of the form) |
| ADR 0238 item 9 | 24 |
| ADR 0234 item 11 | 15. ADR 0234 stays current and owns its item 11. |
| ADR 0291 items 1 to 6 | 11. ADR 0291 stays current and owns these items. |
| ADR 0291 items 7 to 11 | 9. ADR 0291 stays current and owns these items. |
| ADR 0292 items 1 to 3 | 9 |
| ADR 0292 items 4 to 7 | 11 |
| ADR 0230 item 1 | 1. ADR 0261 item 1 restates the menu of ADR 0230. |
| ADR 0230 item 4 | 3 and 4 |
| ADR 0230 item 11 | 2 and 13. ADR 0261 item 11 restates the row. |
| ADR 0230 items 14 to 16 | 8 to 12 and 14. ADR 0261 items 14 and 15 restate the values after a failed read. |
| ADR 0212 item 1 | 3 to 6. ADR 0212 stays current and has a "Changed by" line for this ADR. |
| ADR 0232 item 8 | None. The page **Add One You Have** is no longer a start of a new feed (item 1). |
