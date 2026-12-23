> Archived: superseded by [ADR 0388](../../adr/0388-feed-check.md) on 2026-12-23. ADR 0388 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0326: Feed Check

- Status: Superseded by ADR 0388
- Date: 2026-12-07
- Owner: operator
- Accepted: 2026-12-07. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0302 had three "Changed by" lines, the limit of that decision, and [ADR 0324](../../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) changes its items 58 and 62. The rule thus applies again to area 1, "Feed check and Issues", of the [ADR consolidation plan](../../plans/adr-consolidation-plan.md). This ADR makes no new decision, and it restates each live rule of ADR 0302 with the changes of ADR 0304, ADR 0309 and ADR 0316.
- Supersedes: [ADR 0302](0302-feed-check.md), Feed Check. ADR 0302 names the ADRs that it superseded, and these ADRs are in `docs/archive/adr/`.
- Changed by: [ADR 0324](../../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 12, on 2026-12-07. Items 58 and 62: the medium menu offers "Podcast (podcast)".
- Changed by: [ADR 0346](../../adr/0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) items 4 to 8, on 2026-12-15. Item 25: a write of a hidden feed sends no podping and shows no notice, except the write that hides the feed.
- Uses: [ADR 0304](../../adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) items 5 to 12 for the two date findings, [ADR 0309](../../adr/0309-a-support-link-needs-an-address.md) item 2 for `no_support_address` and [ADR 0316](0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md) items 1 to 6 for the reads at page open. Items 5, 7, 11, 18, 24, 70 and 72 restate their changes. These three ADRs stay current for their other items.
- Changes: [ADR 0217](../../adr/0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md) items 7 and 11. The menu "Type" selects the fields that show, and each type has its own address field (items 53 to 55).
- Changes: [ADR 0164](../../adr/0164-the-releases-of-a-publisher-feed-have-an-add-row.md) item 3. A new release with no track opens with the sheet "Add tracks" (items 56 and 57).
- Changes: [ADR 0019](0019-select-a-feed-from-the-host.md) item 5. A candidate with a bad or missing medium tag names the cause (item 67).
- Changes: [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) item 18. The finding of a release shows in the row "Artist page", and the finding of each other feed shows in the sheet "Feed Check" (items 48 and 73).
- Changes: [ADR 0228](0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) item 13. The tab label "Issues ({n})" is deleted (item 19).
- Changes: [ADR 0234](../../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 5. The finding shows in the sheet "Feed Check", not on the tab **Issues**, and its button closes the sheet first (items 73 and 75).
- Changes: [ADR 0249](0249-studio-strongly-discourages-a-feed-guid-change.md) item 6. The finding shows in the sheet "Feed Check", not on the tab **Issues** (item 73).
- Changes: [ADR 0271](../../adr/0271-a-page-link-in-review.md) item 8. On a release, the row "Artist page" gives the finding with one button. On each other feed, the sheet "Feed Check" gives the finding with its lines and its buttons (items 48 and 73).
- Uses: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) for Review. [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) for the feed types and the source bytes. [ADR 0012](../../adr/0012-lossless-tree-with-a-typed-model.md) for the unknown elements. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) for the feed rules in the core.
- Uses: [ADR 0023](../../adr/0023-web-addresses-and-audio-file-facts.md) item 5 for the `HEAD` request. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 28 to 55 for a bad move link and the chain reader. [ADR 0127](../../adr/0127-a-changed-feed-gets-a-new-build-date.md) for the build date. [ADR 0130](../../adr/0130-the-facts-of-an-audio-file-stay-locked.md) for a locked fact.
- Uses: [ADR 0332](../../adr/0332-people.md) items 82 and 83 for the words of the two address types. [ADR 0372](../../adr/0372-artwork-and-file-fields.md) for the artwork sheet. [ADR 0277](0277-shell-and-navigation.md) items 46 to 52 for the tabs of a page, and items 55 to 60 for the three levels. [ADR 0318](../../adr/0318-the-shell-and-the-editor-pages.md) for the shell and the tabs.
- Uses: [ADR 0037](../../adr/0037-button-roles.md) for the button roles. [ADR 0214](../../adr/0214-each-sheet-fits-the-window-and-the-walk-opens-it.md) for the fit of a sheet. [ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 59 for the plain address of a file. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) for Undo.
- Uses: these current ADRs own a part of this area. This ADR names each one at its item. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 42 to 45 (the notice after a write). [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 144 and 145 (the button of a podping line). [ADR 0244](../../adr/0244-studio-reads-the-fee-value-of-musicindex-adr-0088.md) item 2 (`unknown_fee`).
- Uses: these current ADRs also own a part of this area. [ADR 0245](../../adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) items 1 to 4 (`short_address`). [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) items 14 and 15 (`guid_changed_outside`) and item 20 (`index_guid_changed`). [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) items 17 to 19 (the page rule and its finding). [ADR 0271](../../adr/0271-a-page-link-in-review.md) items 1 and 8 (a link with no role and a read-only feed).
- Uses: these current ADRs also give a finding of this area. [ADR 0234](../../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) items 5 and 6 (a page that does not list the release, and **Write {page}…**). [ADR 0268](../../adr/0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 14 to 17 (`podroll_no_guid`).
- Uses: [ADR 0274](../../adr/0274-a-text-names-a-music-feed-a-release.md) item 6 and [ADR 0290](../../adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) items 1 to 6. Items 62 and 80 to 85 restate their changes of this area. These two ADRs stay current for their other areas.
- Source: [research request on a feed check with repairs](../../plans/research-feed-check-request.md), items F1 and F3. [Analysis of two journeys for a new independent artist](../../research/2026-11-18-user-journeys/analysis.md), theme T7 and observation O2. [Observations of the user journeys](../../research/2026-11-18-user-journeys/observations.md) O3 and O11. [The UI findings of 2026-11-23](../../reviews/2026-11-23-ui-findings.md), findings 3, 10 and 59. [UI load pilot](../../research/2026-11-29-ui-load-pilot/README.md), problem 1 and the sections "Operator Choices Of 2026-11-29" and "Operator Choices Of Step 4".
- Source: the archived ADRs keep their context, their sources, their alternatives and the operator selection of each rule.

## Context

ADR 0273 restated seven ADRs of the feed check on 2026-11-29. Then three subsequent ADRs changed it:

- ADR 0274 item 6 changed item 62. The first value of the menu "Type of this feed" is "Release (music)".
- ADR 0275 changed items 9, 18 to 24, 31, 34 and 47 to 51. The tab **Issues** is removed. One row "Feed check" and the sheet "Feed Check" show the findings, and the release list has six rows at all times.
- ADR 0290 items 1 to 6 changed the row `no_duration` of item 11. A group of these findings gets one row with **Read the Durations**.

ADR 0273 then had three "Changed by" lines, the limit of the global decision of 2026-11-14. Thus this ADR restates ADR 0273 and ADR 0275 in one document.

Item N of this ADR is item N of ADR 0273, with each change in it. A citation "ADR 0273 item N" in an earlier record thus finds its rule at item N of this ADR. Items 69 to 79 restate the rules of ADR 0275 that have no item in ADR 0273. Items 80 to 85 restate ADR 0290 items 1 to 6. The item map gives the new item of each old item.

ADR 0274 and ADR 0290 stay current, because they have items in other areas. ADR 0275 moves to the archive, because this ADR restates each of its live rules.

ADR 0275 also changed item 2 of the archived ADR 0239. ADR 0277 item 46 restates that change, so this ADR has no "Changes" line for it. ADR 0275 also changed ADR 0228 item 13, ADR 0234 item 5, ADR 0249 item 6, ADR 0256 item 18 and ADR 0271 item 8. This ADR keeps a "Changes" line for each of them, and for each "Changes" line of ADR 0273.

Three current ADRs give a finding of this area with no line that changes ADR 0273. They are ADR 0234 item 5, ADR 0249 item 6 and ADR 0268 items 14 to 17. This ADR names them in its "Uses" lines and at item 11, and it does not restate them.

## Decision

### The Check

1. The core module `feed_check` has one function. It takes a feed, its public address and the facts of its reads, and it gives a list of findings. The function sends no request. It applies to each feed that Studio opens in the editor, also a read-only feed (ADR 0299 items 15 to 27).
2. Each finding has a kind, a level, a title, a reason and the entry that it is about. It has a repair when one exists.
3. The core gathers the facts in a different step from the check. The local facts come from the draft and the collection. The network facts come from reads with `NetPolicy::Public` (items 15 and 16).
4. The check changes no feed. A repair changes the draft only when the user selects its button. Each repair goes through the draft and the diff (ADR 0007), and the user reviews it before the write. A read and a write with no edit keep the bytes of the source (ADR 0325).
5. These conditions give no finding, because the research shows that they are not defects:
    - A split sum other than 100. `split` is "The number of shares".
    - A media type other than `audio/mpeg`.
    - A track with no image.
    - An absent optional element, such as `podcast:locked`. A missing `pubDate` of an item is not an absent optional element (ADR 0304 item 5).
6. The findings of item 11 give no finding for a GUID that differs between the local feed and the index. Such a difference needs a lookup of a feed by URL in Stophammer, as condition 5 of ADR 0299 item 36 does. Items 24 to 38 give what Music Index holds.

### The Levels

7. The levels are **Stop**, **Warning**, **Notice** and **Question**.
    - A stop finding is a condition that makes Review refuse the write. The core gives the level Stop to `no_artist_page` and to `no_publisher_page`. ADR 0245 item 1 gives it to `short_address`, and ADR 0309 item 2 gives it to `no_support_address`.
    - A new finding that stops the write must get the level Stop.
    - A notice has a repair or a button that opens the field.
    - A question needs a value from the user, and it has no repair.
8. Only a finding with the level Stop stops a write, and Review stops it (item 7). A finding with a different level never stops a write. The check itself stops no write. One condition has one level. When ADR 0299 items 36 to 39 refuse a write for a link, the check gives no finding for that link. Review shows the refusal.
9. The sheet "Feed Check" (item 72) shows each stop finding first. Each warning comes next, and then each notice and each question. The mark of a stop finding is "Stops the write". The level label of a stop finding and of a warning uses the error color of the theme. The tab label of ADR 0273 is deleted (item 19), and item 20 gives the count.
10. The text and the repair of a stop finding do not change. **Link a Page** stays its button (ADR 0256 item 19). The stop in Review does not change (ADR 0271). On a read-only feed, ADR 0271 item 8 gives the page findings the level Notice.

### The Findings Of A Feed

11. These findings apply to each feed. A new finding kind needs a decision record that changes this item. Items 27, 30, 40 and 42 give more kinds, and the current ADRs in the "Uses" lines give the others. These are ADR 0234 item 5, ADR 0244 item 2, ADR 0245 item 1, ADR 0249 items 6 and 11, ADR 0256 item 18, ADR 0268 item 14, ADR 0304 items 6 and 9 (`no_pub_date` and `date_not_read`) and ADR 0309 item 2 (`no_support_address`).

| Kind | Level | Condition | Repair |
|---|---|---|---|
| `no_self_link` | Notice | The feed has a public address and no self link. | **Add the Link** (item 12) |
| `self_link_differs` | Notice | The self link differs from the public address, and the draft does not change it. | **Use the Public Address** (item 12) |
| `self_link_spelling` | Notice | The self link or the tag differs from the public address only in its spelling (item 14). | **Use the Public Address** (item 12). The repair keeps the tag, because ADR 0299 item 64 gives a moved feed a tag that names its own address. |
| `http_file` | Notice | An enclosure or an image has an `http` address, and the `https` address gives the same file (item 16). | **Use the https Address** |
| `no_file_size` | Notice | An enclosure has no `length`, or `length` is 0. | **Read the Size** (item 17) |
| `wrong_file_size` | Notice | The host gives a `Content-Length` that differs from `length`. | **Read the Size** (item 17) |
| `no_duration` | Notice | A track has no `itunes:duration`. | **Open the Track**. The track page shows the notice of ADR 0130 item 3. A group of these findings also gets one row with **Read the Durations** (items 80 to 85). |
| `move_not_confirmed` | Notice | The tag names a URL, and the body at that URL names a third URL (item 15). | None. The finding gives each URL of the chain. |
| `no_language` | Question | The feed has no `language`. | **Select a Language** opens the field. |

### The Self Link

12. **Add the Link** and **Use the Public Address** first read the public address. **Use the Public Address** sets each link of its finding to the exact text of the public address. The repair changes the draft only when the body there is an RSS feed with the `podcast:guid` of the draft. Otherwise the repair changes nothing and gives the reason. A wrong self link can move a record in Stophammer, so Studio does not write a link that it did not confirm.
13. A new feed with a public address gets a self link when `pipeline::new_feed` makes it. The link has the exact text of the public address. A feed with a placeholder GUID keeps the rule of ADR 0122 item 8. A copy keeps the rule of `copy_feed`.
14. The self link has the exact spelling of the public address. The core compares two URLs as exact text (ADR 0299 item 29). Two URLs differ only in spelling when they are equal after these changes: lowercase the scheme and the host, remove the default port, and give an empty path the path `/`.

### The Reads

15. `move_not_confirmed` reads the URL of the tag with the chain reader of ADR 0299 items 28 to 36, with its limit of 10 hops. The finding shows when the chain has an end at a URL that is not the URL of the tag.
16. `http_file` reads the `https` address of the file. The two addresses give the same file when the two `Content-Length` values are equal and the first 64 KiB of each are equal. When a server does not answer a range request, the check gives no finding for that file.
17. **Read the Size** sends the `HEAD` request of ADR 0023 item 5, and it puts `Content-Length` into `length`. The value goes into the draft as a locked fact (ADR 0130).
18. The local findings come again at each change of the draft. The reads run one time when the page opens, and they start after the first answer of the local check (ADR 0316 item 1). They run again when the user selects **Check Again** (item 72). A save of the draft does not run them again. A failed read gives no finding. The sheet shows its address as a row "Not read" (item 73).

### No Tab Issues

19. The page of each feed that the editor opens has no tab **Issues**. The tab label "Issues ({n})" is deleted. The other tabs and their sequence do not change (ADR 0277 item 46).
20. The count of the findings is the count of the local findings and of the last reads in this session of Studio. The API keeps the last read facts of each feed in memory until the feed changes or Studio stops. An address that a read did not reach does not count. The row "Feed check" shows this count (item 70). On a release page, item 51 gives the count.
21. The lead text "Studio does not change the feed until you select a button. Each change goes to the draft, and you review it before the write." is deleted. The sheet "Feed Check" shows each finding as one row with its level, its title, its reason and its buttons (item 73). A read-only feed has no button (item 22).
22. A read-only feed shows its findings with no button. A connected app can wait for a draft: a granted change stops while the feed has a draft with changes ([ADR 0364](../../adr/0364-connected-apps-and-grants.md) item 49). When the feed has a grant, the sheet "Feed Check" says this above the rows (item 73).
23. When the sheet "Feed Check" has no row, it shows "Studio found no problem in this feed." Its footer has **Check Again** (item 74).

### What Music Index Holds

24. The reads of item 18 also send `GET /v1/feeds/{guid}` and `GET /v1/feeds/{guid}/copies` to the Music Index API of Studio. For the check, they go out only when the page opens and when the user selects **Check Again** (item 18). A failed read gives a row "Not read" (item 73) with the address of the request.
25. After a write with a podping, the feed page shows a notice with the state of the podping. For that notice, Studio also sends `GET /v1/feeds/{guid}` at intervals, until Music Index has read the write. A limit stops the requests, and **Check Again** on the notice starts them again. A write with a move shows only the notice of ADR 0184. ADR 0228 items 8 to 10 give the **Dismiss** button, the time that the notice stays and its height. ADR 0228 item 9 and ADR 0299 items 144 and 145 give the button of a podping line.
26. The facts of the index stay in memory with the other facts of item 20. A feed with no `podcast:guid` gives no request.
27. The finding `index_address_differs` has the level Notice. It shows when the `feed_url` of the index is not the public address of the feed.
28. A difference of spelling only (item 14) gives no finding. When the index does not hold the feed, the check gives no finding, and the line of item 34 says "Music Index does not hold this feed yet." For a draft that is hidden from apps, the line says "Music Index does not hold this feed.", because Music Index does not take a hidden feed. An answer 404 with `superseded_by` gives the finding `index_guid_changed` of ADR 0249 item 11 in place of this line.
29. The button of the finding is **Show the Ways**. Its sheet gives two ways: an HTTP 301 redirect at the old host, and a request to the operator of the index. This finding changes no feed, so a read-only feed shows the button too. Studio puts no pointer file at the address of the index.
30. The finding `copy_other_recipients` has the level Warning. It shows for each copy with `open` and `differs_recipients`. Its title is "A copy pays other people", and its reason gives the URL of the copy.
31. No finding gives a mark outside the rows of items 48 and 69 and the sheet of item 72. The left panel, Overview and the other two apps of the suite need no change. The warning mark of a recipient row (item 52) stays.
32. The button **Show What to Do** opens a sheet. The sheet says that only the operator of Music Index can remove the copy. It gives a report with the GUID, the public address of the feed and the URL of the copy, and the button **Copy the Report**. Studio sends no report.
33. This button changes no feed, so a read-only feed shows it too. **Show What to Do** and **Show the Ways** are the two exceptions to item 22.
34. A line under the rows of the sheet "Feed Check" says "Music Index has not read your last write yet." when the `last_build_date` of the index is earlier than the `lastBuildDate` of the last write of Studio (ADR 0127). The line is not a finding, and the count does not change.
35. A copy with the same recipients, a closed copy and a pending GUID change give no finding.
36. The reads of items 24 to 38 send no request to the index outside items 24 and 25.
37. No finding of items 24 to 38 stops a write.
38. Studio does not resolve a copy and does not change a GUID in the index. Under Stophammer ADR 0106, the index changes a GUID in place when the feed declares a new GUID at the same URL. Stophammer ADR 0052, ADR 0058 and ADR 0106 own the rules of the index. This ADR cites them and does not restate them as rules of Studio.

### The Link With An Old GUID

39. A `podcast:remoteItem` in a draft of the collection has an old GUID when these conditions are true:
    - Its `feedGuid` names no feed of the collection.
    - Its `feedUrl` names a feed of the collection, with the spelling rule of item 14.
    - That feed has a different `podcast:guid`.

    The check finds such a link with no request.
40. The finding `link_guid_old` has the level Warning. Its title is "A link to {title} has an old GUID". Its reason gives the old GUID and the GUID of the feed. Its button is **Use the GUID of {title}**. The repair sets the `feedGuid` of each such link of the draft that names that feed. The repair changes only the draft of this feed.
41. Before a change of the Catalog (ADR 0345 items 82 and 88) sets the roles, the move corrects each link of item 39 in the drafts that it changes. Thus the match of ADR 0327 item 12 then finds the release, and the release gets its role.

### The Findings Of A Release

42. The core gives these five finding kinds. Each one has the level Notice. ADR 0244 item 2 adds `unknown_fee` with the level Warning. ADR 0245 items 1 to 4 add `short_address` with the level Stop.

    | Kind | Condition | Title | Reason | Button |
    |---|---|---|---|---|
    | `no_tracks` | A release has no track and no live item. | "No tracks" | "Listeners have nothing to play." | **Add Tracks** |
    | `no_cover` | A release has no feed image. | "No cover image" | "Apps show a blank square in place of the cover." | **Add a Cover** |
    | `no_audio_file` | A track has no enclosure. One finding for each track. | "{track} has no audio file" | "Listeners cannot play this track." | **Open the Track** |
    | `no_recipient` | A release has no payment recipient in the feed value block and in no track value block. | "No payment recipient" | "Listeners cannot pay you." | **Add a Recipient** |
    | `wrong_address_type` | A recipient address matches the format of the other type (item 53). One finding for each address. | "{name} has the wrong address type" | "{address} is an LNURL address. The type is Node address." Or the same text with the two types in the other order. | **Use LNURL Address** or **Use Node Address** |

43. "A release" is a feed with `podcast:medium` `music`. `no_tracks`, `no_cover` and `no_recipient` apply only to a release. `no_audio_file` and `wrong_address_type` apply to each feed that the editor opens.
44. **Add Tracks**, **Add a Cover**, **Open the Track** and **Add a Recipient** open a field or a sheet. They send no request and change no draft. **Add Tracks** opens the step that adds tracks to the release. **Add a Cover** opens the artwork sheet of the feed. **Add a Recipient** opens the payment page of the feed with the form "Add a Recipient" open. Item 75 closes the sheet "Feed Check" first.
45. **Use LNURL Address** and **Use Node Address** are repairs (item 4). The repair changes the type of each recipient in the draft that has that address and the other type. It does this in the feed value block and in each track value block. It changes no address, no split and no name. The user then sees the change in Review.
46. A recipient address that matches no format gives no finding. Only the form refuses it (item 53).

### The Release List

47. The page of a release shows its list under its header and above its tabs at all times. Operator choice, 2026-12-22 ([finding 206](../../reviews/2026-11-23-ui-findings.md)): at 760 px or less, the list is one line with a mark, the title of the list and a chevron. When the row "Feed check" has **Show**, the line also shows "Feed check: " and the text of that row, in the muted color. Technical choice of the main session: this part moves to a second line when the two parts do not fit in one line. The line opens and closes the six rows in place, and it starts closed. The mark is the worst mark of the six rows: "×" when a row has that mark, else "–" when a row has that mark, else "✓".
48. The list has six rows in this sequence: "Tracks", "Cover image", "Audio file of each track", "Payment recipient", "Artist page" and "Feed check". The first five rows show these marks and buttons:
    - A row with no finding shows a check mark.
    - A row with a finding shows a cross and the button of item 42.
    - When more than one track has no audio file, the row reads "{n} tracks have no audio file", and **Open the Track** opens the first one.
    - While the draft has the finding `no_tracks`, the row "Audio file of each track" shows the mark "–" and has no button.
    - The row "Artist page" has a button when the draft has the finding `no_artist_page`. When that finding has a link with no role (ADR 0271 item 8), the button is **Make It the Artist Link**. Else it is **Link a Page**. The lines of ADR 0271 item 8 do not show in the row. The refusal panel of Review gives them before a write (ADR 0271 items 1 to 6).

    The title counts the first five rows with the mark "×": "This release needs {n} things" or "This release needs 1 thing". With no such row, the title is "This release has each thing it needs." The row "Feed check" does not count in the title.
49. The list gets its rows from the findings of the check of the draft. The UI calculates no feed condition. The mark "–" of item 48 reads only the finding `no_tracks`. The rows change with each change of the draft, as the local findings do (item 18).
50. **Link a Page** in the list and in the sheet "Feed Check" do the same action through one function.
51. The row "Feed check" of a release has the conditions of item 70. Its count and its sheet give only the findings that the first five rows do not give. A finding of `no_tracks`, `no_cover`, `no_audio_file`, `no_recipient` or `no_artist_page` shows only in its row.

### The Address Type

52. A recipient row on the payment page has a warning mark when its address has a `wrong_address_type` finding.
53. Each form with the menu "Type" of an address shows the fields of the selected type only:

    | Type | Fields |
    |---|---|
    | "LNURL Address" | "LNURL address" |
    | "Node Address" | "Node address", "Custom key" (optional), "Account" (optional) |

    Each field has its own hint and its own format check. A node address is 66 hexadecimal characters. An LNURL address has the form that `keysend::lookup_url` accepts. The labels of the two optional fields tell that they are optional.
54. Each field keeps its text when the user changes the menu. The save uses the fields of the selected type only. When the text of a field matches the other type, the field tells the reason. It then has the button **Use LNURL Address** or **Use Node Address**. The button moves the text to the field of the other type and changes the menu.
55. The menu "Type" and the panel of ADR 0217 items 7 and 8 stay. The words of ADR 0332 items 82 and 83 stay.

### A New Release Opens Add Tracks

56. **Make the Release** can make a release with no track and no live item. Then the page of the release opens, and the sheet "Add tracks" opens on it. A release made from a different feed with tracks opens with no sheet. A playlist opens with no sheet.
57. A close of the sheet keeps the release page open, with its list. The sheet does not open again by itself.

### The Type Of A Feed

58. The core gives a feed a **medium problem** when its channel has no `podcast:medium` value that Studio edits. These values are `music`, `musicL` and `publisher`, in uppercase or lowercase letters. One of these conditions must also apply:
    - **Misspelled tag**: a child of the channel in the `podcast` namespace has a local name that is not `medium`. Its distance to `medium` is 1 or 2 edits, in uppercase or lowercase letters. An example is `podcast:meduim`.
    - **Other namespace**: a child of the channel has the local name `medium` in a namespace that is not `podcast`, or in no namespace.
    - **Misspelled value**: `podcast:medium` has a value that is not a known medium, and its distance to `music`, `musicL` or `publisher` is 1 or 2 edits. An example is `msuic`.
    - **No tag**: the channel has no `podcast:medium` and no element of the three conditions above. Also, one or more items have an `enclosure` with an `audio/` type.
59. A medium problem gives its condition and the full tag as it is in the file, for example `<podcast:meduim>music</podcast:meduim>`. It gives the line number when the core can find it. It also gives the suggested medium: the value of the bad tag when that value is a medium of item 62, else no value.
60. A feed with `podcast:medium` `podcast`, or with a different known medium, has no medium problem. ADR 0345 item 64 stays for that feed.
61. The page of a feed with a medium problem shows a notice. The notice replaces the text of ADR 0345 item 64:
    - The title is "Studio does not know the type of this feed".
    - For a misspelled tag, an other namespace or a misspelled value: "Line {n} has {tag}. Studio reads only `<podcast:medium>`." With no line number, the text starts with "This feed has {tag}.".
    - For no tag: "This feed has no `<podcast:medium>` tag."
62. The notice has the select menu "Type of this feed", with the values "Release (music)", "Playlist (musicL)" and "Artist or label page (publisher)". The menu starts on the suggested medium of item 59. With no suggested medium, it starts on "Select a type".
63. The primary button **Review the Change** is disabled until the menu has a type. It makes a repair of item 4 through the draft of the feed, and then opens Review. The API gives one route for this repair. The route refuses a feed with no medium problem.
64. The repair removes each element of item 58 that caused the problem and writes `<podcast:medium>` with the selected value.
    - For a misspelled tag or an other namespace, the new tag goes in the position of the bad element.
    - For a misspelled value, only the value changes.
    - For no tag, the core puts the tag in the position where its writer puts a new `podcast:medium`.

    The repair changes no other element.
65. Review shows the change as each other change of a draft. The user writes it with the write button of Review, or discards it. After the write, Studio reads the feed again. The feed then has its type. Studio shows it in Overview and in the left panel as each feed of that type (ADR 0345 items 28 and 42), and opens it in the editor.
66. A feed with a medium problem and no file host shows the notice of item 61 with no menu. The notice ends with "Connect the folder that holds this file in File hosts to correct it."
67. A candidate of ADR 0019 item 4 also gives the medium problem of item 58. The row of the list of found feeds then shows the cause after the type:
    - "misspelled tag {tag}" for a misspelled tag, an other namespace or a misspelled value.
    - "no medium tag" for no tag.

    The user can add the feed. The page of item 61 then offers the correction.

### A Link With No Role

68. A link with no role is a `podcast:remoteItem` in `podcast:publisher` with `medium="publisher"` and no `rel` attribute. It is not an artist link. ADR 0256 item 17 does not change. ADR 0271 items 1 and 8 give the repair of such a link, its panel in Review and the level on a read-only feed.

### The Row Feed Check

69. The page of each feed that the editor opens, other than a release, shows one row "Feed check" under its header and above its tabs. These are a publisher feed of each role (an artist, a label, a publisher or a curator) and a playlist. The row shows at all times. Operator choice, 2026-12-22 ([finding 206](../../reviews/2026-11-23-ui-findings.md)): at 760 px or less, the row is one line above the tabs, with no box. When the row has **Show** (item 70), the full line is the button and ends with "›". With no finding, the line reads "✓ Feed check" in the muted color.
70. The row has these conditions (ADR 0316 items 2 and 3):
    - While the reads run: the mark "–" and the text "Checking…". The row has no button.
    - With no finding and no address that a read did not reach: the mark "✓" and the text "No problem". The row has no button.
    - With one finding or more: the mark "×" and the text "1 finding" or "{n} findings". The row has the button **Show**.
    - With no finding, and one address or more that a read did not reach: the mark "–" and the text "1 address not read" or "{n} addresses not read". The row has the button **Show**.
    - When the check fails: the mark "–" and the text "Not checked". The row has the button **Show**, and the sheet shows the error and **Check Again**.
71. The row has the same height in each condition, also with no button. A change of the count moves no section.

### The Sheet Feed Check

72. **Show** opens the sheet "Feed Check: {title}". The sheet shows the result of the reads of items 18 and 24, which run when the page opens (item 18). **Check Again** in the sheet runs them again. The line of the index (item 34) gives no button in the row. It shows in the sheet when the sheet opens for a different row (ADR 0316 item 5).
73. The sheet shows these parts in this sequence:
    - The text of a read-only feed or of a show grant (item 22).
    - The findings, in the sequence of item 9, with the level, the title, the reason and the buttons of each finding.
    - Each address that a read did not reach, as one row with the level label "Not read". The reason of the row is "Studio could not read this address." These rows come after the findings. The sheet has no section "Not read".
    - The line of the index (item 34), under the rows.
    - With no row: "Studio found no problem in this feed." Before the first answer: "Studio is reading the addresses of this feed."
74. The footer of the sheet has **Close** and **Check Again**. During a read, **Check Again** shows "Checking…" and is disabled.
75. A repair keeps the sheet open, and the rows change with the answer. A button that opens a field, a tab or a sheet of the page closes the sheet first: **Open the Track**, **Add Tracks**, **Add a Cover**, **Add a Recipient**, **Link a Page** and **Select a Language**. **Write {page}…** of ADR 0234 item 5 closes the sheet, and then opens the page and Review.
76. **Show What to Do** and **Show the Ways** open their sheets in place of the sheet "Feed Check". The texts of items 29, 32 and 33 do not change.
77. The sheet of item 76 has the button **‹ Feed Check** at the left of its footer. It opens the sheet "Feed Check" again. **Close** closes the two sheets.
78. Each sheet of items 72 and 76 fits the window at 390 px and at 761 px, and it is in `tools/sheets.json` (ADR 0214).

### The Height Of The Release List

79. Each row of the list of item 48 has the same height, also with no button. The list keeps its height in each condition. At 760 px or less, this applies to the open list of item 47.

### Read The Durations

80. The feed check of a release or a playlist can have one or more findings `no_duration`. Then its sheet shows one row above them, with the button **Read the Durations**. The row says "{n} tracks have no duration", or "1 track has no duration". Each finding keeps its own row and its button **Open the Track**.
81. **Read the Durations** reads the duration of each of these tracks from its audio file in the browser. The browser loads only the metadata of the file. It uses the plain address of the enclosure, with no OP3 prefix (ADR 0076 item 3).
82. Studio puts each duration that it read into the draft, in one edit. One **Undo** removes them all (ADR 0227). Review shows them before the write.
83. A track whose file does not load, or that gives no finite duration, keeps its finding. After the read, the row says "Studio read {n} durations." and, when a file failed, "{m} files did not load."
84. A read file gives the duration in whole seconds, as the editor does after a new audio file. The core writes the value of `itunes:duration` (ADR 0065). The UI gives only the number of seconds.
85. Studio reads only after the button. It reads no file when the sheet opens.

## Alternatives Considered

- Keep ADR 0273 current and add a fourth "Changed by" line. Not chosen: the global decision of 2026-11-14 permits three.
- Restate the rules of ADR 0228 items 8 to 10, ADR 0234 item 5, ADR 0244 item 2, ADR 0245 items 1 to 4, ADR 0249 items 6 and 11, ADR 0268 items 14 to 17 and ADR 0271 items 1 and 8 here. Not chosen: those ADRs are current and own their rules. This ADR names each one at its item.
- Restate ADR 0274 and ADR 0290 in full. Not chosen: they have items in other areas. Items 62 and 80 to 85 restate their changes of this area.

The archived ADRs give the alternatives of each original decision. ADR 0275 gives the alternatives of the row and the sheet, and ADR 0290 gives the alternatives of finding 59.

## Consequences

- An agent reads one ADR for the feed check, the row "Feed check", the sheet "Feed Check", the release list, the address type and the type of a feed.
- A new finding kind or a new level changes this ADR.
- `pageTabs` in `crates/api/ui/shell.js` gives no tab `check`. A route to the page `check` opens the first tab of the page with the sheet "Feed Check" open.
- `CheckPage` in `crates/api/ui/editor.js` is the body of the sheet. `releaseChecklist` in `crates/api/ui/feedcheck.js` gives the six rows at all times.
- The feed check of the White Triangles feed shows one button for five tracks.
- The code comments, the test names and the failure messages in `crates/` that name an archived ADR of this area stay. The item maps resolve them. A subsequent task changes them to the items of this ADR.

## How This Decision Is Checked

Mechanical. The tests of the archived ADRs and of the changing ADRs enforce these items, and this ADR adds no test. The checks of ADR 0304, ADR 0309 and ADR 0316 examine the changes of items 5, 7, 11, 18, 24, 70 and 72. A test name or a failure message can name an archived ADR, and the item map gives the new item.

- Core tests in `crates/core/src/feed_check.rs` examine items 5, 7, 8, 11, 14, 42, 43 and 68. Examples are `a_feed_with_no_condition_gives_no_finding`, `the_spelling_rule_has_three_changes`, `a_refused_link_gives_no_finding`, `a_split_sum_other_than_100_gives_no_finding`, `release_findings_apply_only_to_music_releases`, `old_link_check_requires_an_unknown_guid_and_accepts_url_spelling`, `page_findings_follow_adr_0213_for_releases_playlists_shows_and_publishers` and `a_publisher_link_with_no_role_gets_its_title_and_artist_repair`.
- Core tests in `crates/core/tests/feed_check_repair.rs` examine the repairs of items 12, 17, 40 and 45. Examples are `add_the_link_with_a_body_that_has_another_guid_changes_no_draft_and_gives_the_reason`, `read_the_size_sets_the_length_of_the_enclosure`, `use_the_guid_of_repairs_channel_and_podroll_links_only`, `address_type_repair_changes_matching_feed_and_track_recipients_only` and `a_stale_revision_and_a_wrong_proof_change_nothing`.
- Core tests in `crates/core/src/feed_reads.rs` examine the reads of items 15, 16, 24, 26 and 28. Examples are `the_chain_of_the_tag_ends_at_a_third_address`, `a_server_that_gives_no_range_answer_gives_no_fact_and_a_failed_read_is_unreadable`, `the_index_reads_give_the_two_index_findings_and_a_404_gives_held_false`, `a_feed_with_no_guid_sends_no_request_to_the_index` and `a_superseded_index_answer_gives_the_guid_change_finding`.
- `crates/core/tests/corpus.rs` `the_check_of_each_corpus_feed_changes_no_byte` examines item 4: the check changes no byte of each corpus feed. `crates/core/tests/placeholder_guid.rs` `a_new_feed_has_a_self_link_with_the_exact_public_address` examines item 13.
- Core tests in `crates/core/src/medium_problem.rs` and `crates/core/tests/pipeline.rs` `correct_medium_repairs_each_problem_through_the_draft` examine items 58 to 60 and 64.
- API tests in `crates/api/src/tests.rs` examine items 41 and 63: `gather_corrects_an_old_guid_before_linking_the_release_and_discard_restores_it` and `a_feed_with_a_bad_medium_shows_a_cause_and_the_draft_repair`.
- UI tests in `crates/api/ui-tests/feedcheck.test.mjs` examine items 9, 20 to 23, 32, 33, 40, 48 to 52, 68, 70 and 73. Examples are "stop findings come first and stop the write", "warning rows come first and the count includes them", "a read-only feed gives rows with no button", "read-only index findings keep their two sheet actions", "the release checklist uses the five finding kinds and their existing actions", "the release list shows at all times with six rows (ADR 0275 items 15 to 18)", "the artist page row gives one button from the repair (ADR 0275 item 16)" and "the feed check row and count follow ADR 0275".
- In `crates/api/ui-tests/feedcheck.test.mjs`, "the texts of the page follow items 19 to 21" proves the texts of a read-only feed, of a grant, of no row and of a read. It proves that a "Not read" row is a row of the sheet and that the sheet has no lead text (items 21 to 23 and 73). For a read, it proves only that the model gives a text, not the words of that text. "each address that a read did not reach gives a notice" proves the level label "Not read" and the reason of item 73. No test examines the sequence of the parts of item 73.
- `crates/api/ui-tests/shell.test.mjs` "page tabs give no check tab" and "the page of a feed gives the tabs of its type" prove that `pageTabs` gives no tab **Issues** for a release, an artist page and a playlist (item 19).
- UI tests in `crates/api/ui-tests/outsidecheck.test.mjs` examine item 25. `crates/api/ui-tests/new-release-flow.test.mjs` "only a new release opens Add tracks" and "a copy that has its tracks does not open Add tracks" examine item 56. `crates/api/ui-tests/recipients.test.mjs` "the correction of a type moves the text to the field of the other type (ADR 0219 item 12)" examines item 54.
- UI tests in `crates/api/ui-tests/shell.test.mjs` examine items 61, 62 (the start value of the menu), 66 and 67. `crates/api/ui-tests/words.test.mjs` "the medium repair menu names the value publisher" finds the value "Artist or label page (publisher)" of item 62 in `app.js`.
- `crates/api/ui-tests/feedcheck.test.mjs` "durationRow gives singular and plural rows and the read result" examines the texts of items 80 and 83. "withDurations sets matching item values and leaves other model data unchanged" proves that the model gets the duration of each matching track and keeps its other values (item 82). No test proves one **Undo** for all the durations, the plain address of item 81 or item 85.
- The commit checks pass.

An API test in `crates/api/src/tests/feed_check.rs` makes a read-only feed with a page finding, and it proves the level Notice of that finding. `crates/api/src/feed_check.rs` holds that logic, and ADR 0271 item 8 owns the rule.

Visual (the agent session with screenshots). CI has no browser, so these checks need a screenshot:

- The row and the list at 1280 px and at 390 px, in each condition of item 70. The height of the row is the same in each condition (items 71 and 79).
- The sheet "Feed Check" and the sheet of **Show What to Do**, with the sheet check of `tools/drive-ui.mjs` at 390 px and at 761 px (item 78).
- `$edges()` on each changed page, and `$load()` on the release page and on an artist page.
- The sheet with the row of **Read the Durations** at 1280 px and 390 px, and the fit check at 390 px and 761 px (items 80 to 85).

Tasks 109, 110, 177 to 179, 190, 237, 241, 247, 264 and 275 gave the visual checks of these items.

Human, by the operator. The review files and the [operator human checks](../../runbooks/operator-human-checks.md) give the state of each gate:

- The human gate of the archived ADR 0174 stays open until it runs. In the AppImage, a repair of a real feed goes to Review, and the write puts it on a real file host.
- The human gate of the archived ADR 0175 stays open until it runs. In the AppImage, the check of a real feed shows what Music Index holds, and **Copy the Report** puts the report on the clipboard. **Copy the Report** is in the sheet of item 76.

## Item Map

### The Items Of ADR 0302

Item N of this ADR is item N of ADR 0302. The archived [ADR 0302](0302-feed-check.md) has the map for the ADRs that it replaced. The sections after this one keep that map, and "this ADR" in them names ADR 0302, with the same item numbers as this ADR.

| Earlier item | New item |
| --- | --- |
| ADR 0302 items 1 to 85 | 1 to 85, each with the same number. The rows below give the items with a change |
| ADR 0302 item 5 | 5 (changed: ADR 0304 item 5, a missing item `pubDate`) |
| ADR 0302 item 7 | 7 (changed: ADR 0309 item 2, the level Stop of `no_support_address`) |
| ADR 0302 item 11 | 11 (changed: ADR 0304 items 6 and 9 and ADR 0309 item 2, three finding kinds) |
| ADR 0302 item 18 | 18 (changed: ADR 0316 item 1, the reads run when the page opens) |
| ADR 0302 item 24 | 24 (changed: ADR 0316 item 1) |
| ADR 0302 item 70 | 70 (changed: ADR 0316 items 2 and 3, the conditions of the row) |
| ADR 0302 item 72 | 72 (changed: ADR 0316 items 1 and 5) |

### The Items Of ADR 0273, ADR 0275 And The Changes After Them

| Old item | New item |
| --- | --- |
| ADR 0273 items 1 to 8 | 1 to 8 |
| ADR 0273 item 9 | 9 (changed: ADR 0275 items 1 and 8, the sheet and no tab label) |
| ADR 0273 items 10 to 17 | 10 to 17 |
| ADR 0273 item 11, the row `no_duration` | 11 (changed: ADR 0290 items 1 to 6, which items 80 to 85 restate) |
| ADR 0273 item 18 | 18 (changed: ADR 0275 items 7 and 8, the sheet and the rows "Not read") |
| ADR 0273 item 19 | 19 (changed: ADR 0275 item 1, no tab **Issues**) |
| ADR 0273 item 20 | 20 (changed: ADR 0275 item 6, the count of the row) |
| ADR 0273 item 21 | 21 (changed: ADR 0275 items 8 and 9, no lead text) |
| ADR 0273 items 22 and 23 | 22 and 23 (changed: ADR 0275 items 8 and 10, the sheet) |
| ADR 0273 item 24 | 24 (changed: ADR 0275 items 7 and 8, the sheet) |
| ADR 0273 items 25 to 30 | 25 to 30 |
| ADR 0273 item 31 | 31 (changed: ADR 0275 item 2, the marks) |
| ADR 0273 items 32 and 33 | 32 and 33 |
| ADR 0273 item 34 | 34 (changed: ADR 0275 item 8, the line in the sheet) |
| ADR 0273 items 35 to 46 | 35 to 46 |
| ADR 0273 item 47 | 47 (changed: ADR 0275 item 15, the list at all times) |
| ADR 0273 item 48 | 48 (changed: ADR 0275 items 16 and 18, six rows and the title) |
| ADR 0273 item 49 | 49 (changed: ADR 0275 item 20, the mark "–") |
| ADR 0273 item 50 | 50 (changed: ADR 0275 item 21, the list and the sheet) |
| ADR 0273 item 51 | 51 (changed: ADR 0275 item 17, the row "Feed check" of a release) |
| ADR 0273 items 52 to 61 | 52 to 61 |
| ADR 0273 item 62 | 62 (changed: ADR 0274 item 6, "Release (music)") |
| ADR 0273 items 63 to 68 | 63 to 68 |
| ADR 0274 item 6 | 62 |
| ADR 0275 item 1 | 19 |
| ADR 0275 item 2 | 31 |
| ADR 0275 items 3 to 5 | 69 to 71 |
| ADR 0275 item 6 | 20 |
| ADR 0275 item 7 | 72, 18 and 24 |
| ADR 0275 item 8 | 73, 9, 18, 21 to 24 and 34 |
| ADR 0275 item 9 | 21 |
| ADR 0275 item 10 | 74 and 23 |
| ADR 0275 items 11 to 14 | 75 to 78 |
| ADR 0275 item 15 | 47 |
| ADR 0275 item 16 | 48 |
| ADR 0275 item 17 | 51 |
| ADR 0275 item 18 | 48 |
| ADR 0275 item 19 | 79 |
| ADR 0275 item 20 | 49 |
| ADR 0275 item 21 | 50 |
| ADR 0290 items 1 to 6 | 80 to 85 |

### The Items Of The ADRs That ADR 0273 Superseded

ADR 0273 superseded seven ADRs. This table keeps the map of ADR 0273 for them. Each item maps to the item of this ADR with the same number as in ADR 0273.

| Old item | New item |
| --- | --- |
| ADR 0174 item 1 | 1 |
| ADR 0174 item 2 | 2 |
| ADR 0174 item 3 | 7 (changed: ADR 0175 item 6, ADR 0224 item 1 and ADR 0245 item 1) |
| ADR 0174 item 4 | 3 |
| ADR 0174 item 5 | 8 (changed: ADR 0224 item 1, the level Stop) |
| ADR 0174 item 6 | 4 |
| ADR 0174 item 7 | 11 (changed: ADR 0219 item 1, ADR 0244 item 2, ADR 0245 item 1, ADR 0247 item 8, ADR 0249 item 11 and ADR 0256 item 18 add kinds) |
| ADR 0174 item 8 | 5 |
| ADR 0174 item 9 | 6 (changed: ADR 0175 gives what Music Index holds) |
| ADR 0174 items 10 to 12 | 12 to 14 |
| ADR 0174 items 13 to 16 | 15 to 18 |
| ADR 0174 item 17 | 19 (changed: ADR 0228 item 13, the tab label; ADR 0239, the tabs; ADR 0275 item 1, no tab) |
| ADR 0174 items 18 and 19 | 20 and 21 |
| ADR 0174 item 20 | 22 (changed: ADR 0175 item 9; the grant rule of ADR 0054 item 16 is now ADR 0364 item 49) |
| ADR 0174 item 21 | 23 |
| ADR 0175 item 1 | 24 and 25 (changed: ADR 0228 items 8 to 10 and ADR 0229 items 4 and 5, named at item 25) |
| ADR 0175 item 2 | 26 |
| ADR 0175 item 3 | 27 |
| ADR 0175 item 4 | 28 (changed: ADR 0249 item 11) |
| ADR 0175 item 5 | 29 |
| ADR 0175 item 6 | 30 and 7 |
| ADR 0175 item 7 | 9 and 31 (changed: ADR 0224 item 2, the order of Stop) |
| ADR 0175 items 8 to 11 | 32 to 35 |
| ADR 0175 Invariants | 36 to 38 (changed: ADR 0248 item 5) |
| ADR 0219 item 1 | 42 (changed: ADR 0244 item 2 and ADR 0245 items 1 to 4) |
| ADR 0219 items 2 to 5 | 43 to 46 |
| ADR 0219 item 6 | 47 (changed: ADR 0224 item 5) |
| ADR 0219 item 7 | 48 (changed: ADR 0224 item 4) |
| ADR 0219 item 8 | 49 |
| ADR 0219 item 9 | 51 (changed: ADR 0228 item 13, the tab label) |
| ADR 0219 items 10 to 13 | 52 to 55 |
| ADR 0224 item 1 and the Consequences | 7 |
| ADR 0224 item 2 | 9 |
| ADR 0224 item 3 | 10 (changed: ADR 0271 item 8, the level on a read-only feed) |
| ADR 0224 item 4 | 48 |
| ADR 0224 item 5 | 47 |
| ADR 0224 item 6 | 50 |
| ADR 0224 items 7 and 8 | 56 and 57 |
| ADR 0247 items 1 to 6, 10 and 11 | None: deleted by ADR 0248 item 1 |
| ADR 0247 items 7 to 9 | 39 to 41 |
| ADR 0250 items 1 to 7 | 58 to 64 |
| ADR 0250 item 8 | 65 (changed: ADR 0263 item 2, Overview) |
| ADR 0250 items 9 and 10 | 66 and 67 |
| ADR 0252 item 1 | 68 |
| ADR 0252 items 2 to 4 and 6 | [ADR 0271](../../adr/0271-a-page-link-in-review.md) item 8 (changed: ADR 0256 item 18, the text "publisher page") |
| ADR 0252 item 5 | [ADR 0271](../../adr/0271-a-page-link-in-review.md) item 1 |
