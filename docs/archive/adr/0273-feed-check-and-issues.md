> Archived: superseded by [ADR 0302](../../adr/0302-feed-check.md) on 2026-12-04. ADR 0302 restates each live rule of this ADR, with the same item numbers. Its item map gives the new item of each item.

# ADR 0273: Feed Check And Issues

- Status: Superseded by ADR 0302
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes, with each change from a subsequent ADR.
- Supersedes: [ADR 0174](0174-a-feed-check-gives-findings-and-repairs-through-the-draft.md), A Feed Check Gives Findings And Repairs Through The Draft.
- Supersedes: [ADR 0175](0175-the-check-shows-what-music-index-holds.md), The Check Shows What Music Index Holds.
- Supersedes: [ADR 0219](0219-a-release-checklist-and-a-check-of-the-address-type.md), A Release Checklist, And A Check Of The Address Type.
- Supersedes: [ADR 0224](0224-a-finding-that-stops-the-write-and-a-new-release-opens-add-tracks.md), A Finding That Stops The Write, And A New Release Opens Add Tracks.
- Supersedes: [ADR 0247](0247-studio-restores-a-changed-feed-guid-and-corrects-a-link-with-an-old-guid.md) items 7 to 9, The Link With An Old GUID. ADR 0248 item 1 deleted the other items.
- Supersedes: [ADR 0250](0250-studio-corrects-the-type-of-a-feed-with-a-bad-or-missing-medium-tag.md), Studio Corrects The Type Of A Feed With A Bad Or Missing Medium Tag.
- Supersedes: [ADR 0252](0252-a-publisher-link-with-no-role-gets-a-repair.md), A Publisher Link With No Role Gets A Repair. [ADR 0271](../../adr/0271-a-page-link-in-review.md) items 1 and 8 restate its items 2 to 6.
- Changed by: [ADR 0274](../../adr/0274-a-text-names-a-music-feed-a-release.md) item 6, on 2026-11-29. Item 62: the first value of the menu is "Release (music)".
- Changed by: [ADR 0275](0275-a-page-has-one-feed-check-row-and-the-findings-open-in-a-sheet.md) items 1 to 21, on 2026-11-29. The tab **Issues** is removed. Items 19 to 23, 31 and 51: the row "Feed check" and the sheet "Feed Check" show the findings. Items 18 and 24: the reads run when the sheet opens. Items 47, 48 and 50: the release list has six rows at all times.
- Changed by: [ADR 0290](../../adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) items 1 to 6, on 2026-12-02. The findings `no_duration` get one row with **Read the Durations**.
- Changes: [ADR 0217](../../adr/0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md) items 7 and 11. The menu "Type" selects the fields that show, and each type has its own address field (items 53 to 55).
- Changes: [ADR 0164](../../adr/0164-the-releases-of-a-publisher-feed-have-an-add-row.md) item 3. A new release with no track opens with the sheet "Add tracks" (items 56 and 57).
- Changes: [ADR 0019](../../adr/0019-select-a-feed-from-the-host.md) item 5. A candidate with a bad or missing medium tag names the cause (item 67).
- Uses: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) for Review. [ADR 0008](../../adr/0008-feed-types-and-feed-identity.md) for the feed types and the source bytes. [ADR 0012](../../adr/0012-lossless-tree-with-a-typed-model.md) for the unknown elements. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) for the feed rules in the core.
- Uses: [ADR 0023](../../adr/0023-web-addresses-and-audio-file-facts.md) item 5 for the `HEAD` request. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 28 to 55 for a bad move link and the chain reader. [ADR 0127](../../adr/0127-a-changed-feed-gets-a-new-build-date.md) for the build date. [ADR 0130](../../adr/0130-the-facts-of-an-audio-file-stay-locked.md) for a locked fact.
- Uses: [ADR 0138](../../adr/0138-the-names-of-a-wallet-address-and-the-correction-of-a-wrong-key.md) for the words of the two address types. [ADR 0070](../../adr/0070-a-cover-opens-the-artwork-sheet.md) for the artwork sheet. [ADR 0277](../../adr/0277-shell-and-navigation.md) items 46 to 52 for the tabs of a page.
- Uses: these current ADRs own a part of this area. This ADR names each one at its item. [ADR 0228](../../adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) items 8 to 10 (the notice after a write). [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 144 and 145 (the button of a podping line). [ADR 0244](../../adr/0244-studio-reads-the-fee-value-of-musicindex-adr-0088.md) item 2 (`unknown_fee`).
- Uses: these current ADRs also own a part of this area. [ADR 0245](../../adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) items 1 to 4 (`short_address`). [ADR 0249](../../adr/0249-studio-strongly-discourages-a-feed-guid-change.md) item 11 (`index_guid_changed`). [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) items 17 to 19 (the page rule and its finding). [ADR 0271](../../adr/0271-a-page-link-in-review.md) items 1 and 8 (a link with no role and a read-only feed).
- Source: [research request on a feed check with repairs](../../plans/research-feed-check-request.md), items F1 and F3. [Analysis of two journeys for a new independent artist](../../research/2026-11-18-user-journeys/analysis.md), theme T7 and observation O2. [Observations of the user journeys](../../research/2026-11-18-user-journeys/observations.md) O3 and O11. [The UI findings of 2026-11-23](../../reviews/2026-11-23-ui-findings.md), findings 3 and 10.

## Context

Seven ADRs gave the feed check, its findings, its levels, the tab **Issues**, the release checklist and two repairs of a feed. Subsequent ADRs changed four of them. ADR 0174 had three "Changed by" lines, and ADR 0175 and ADR 0219 also had three. A new change to one of them needs a fourth line. The global decision of 2026-11-14 permits three.

This ADR restates each live rule of the seven ADRs in one place, with each change from a subsequent ADR. The item map gives the new item of each old item. The seven ADRs move to `docs/archive/adr/`.

ADR 0250 changed ADR 0090 item 1. ADR 0090 is archived, and ADR 0295 item 64 restates its live rule with that change. Items 60 and 61 of this ADR give the text for a feed with a medium problem.

## Decision

### The Check

1. The core module `feed_check` has one function. It takes a feed, its public address and the facts of its reads, and it gives a list of findings. The function sends no request. It applies to each feed that Studio opens in the editor, also a read-only feed (ADR 0299 items 15 to 27).
2. Each finding has a kind, a level, a title, a reason and the entry that it is about. It has a repair when one exists.
3. The core gathers the facts in a different step from the check. The local facts come from the draft and the collection. The network facts come from reads with `NetPolicy::Public` (items 15 and 16).
4. The check changes no feed. A repair changes the draft only when the user selects its button. Each repair goes through the draft and the diff (ADR 0007), and the user reviews it before the write. A read and a write with no edit keep the bytes of the source (ADR 0008).
5. These conditions give no finding, because the research shows that they are not defects:
    - A split sum other than 100. `split` is "The number of shares".
    - A media type other than `audio/mpeg`.
    - A track with no image.
    - An absent optional element, such as `podcast:locked`.
6. The findings of item 11 give no finding for a GUID that differs between the local feed and the index. Such a difference needs a lookup of a feed by URL in Stophammer, as condition 5 of ADR 0299 item 36 does. Items 24 to 38 give what Music Index holds.

### The Levels

7. The levels are **Stop**, **Warning**, **Notice** and **Question**.
    - A stop finding is a condition that makes Review refuse the write. The core gives the level Stop to `no_artist_page` and to `no_publisher_page`. ADR 0245 item 1 gives it to `short_address`.
    - A new finding that stops the write must get the level Stop.
    - A notice has a repair or a button that opens the field.
    - A question needs a value from the user, and it has no repair.
8. Only a finding with the level Stop stops a write, and Review stops it (item 7). A finding with a different level never stops a write. The check itself stops no write. One condition has one level. When ADR 0299 items 36 to 39 refuse a write for a link, the check gives no finding for that link, and Review shows the refusal.
9. The tab **Issues** shows each stop finding first. Each warning comes next, and then each notice and each question. The mark of a stop finding is "Stops the write". The level label of a stop finding and of a warning uses the error color of the theme. The tab count includes each stop finding and each warning.
10. The text and the repair of a stop finding do not change. **Link a Page** stays its button (ADR 0256 item 19). The stop in Review does not change (ADR 0271). On a read-only feed, ADR 0271 item 8 gives the page findings the level Notice.

### The Findings Of A Feed

11. These findings apply to each feed. A new finding kind needs a decision record that changes this item. Items 27, 30, 40 and 42 give more kinds, and the current ADRs in the "Uses" lines give the others.

| Kind | Level | Condition | Repair |
|---|---|---|---|
| `no_self_link` | Notice | The feed has a public address and no self link. | **Add the Link** (item 12) |
| `self_link_differs` | Notice | The self link differs from the public address, and the draft does not change it. | **Use the Public Address** (item 12) |
| `self_link_spelling` | Notice | The self link or the tag differs from the public address only in its spelling (item 14). | **Use the Public Address** (item 12). The repair keeps the tag, because ADR 0299 item 64 gives a moved feed a tag that names its own address. |
| `http_file` | Notice | An enclosure or an image has an `http` address, and the `https` address gives the same file (item 16). | **Use the https Address** |
| `no_file_size` | Notice | An enclosure has no `length`, or `length` is 0. | **Read the Size** (item 17) |
| `wrong_file_size` | Notice | The host gives a `Content-Length` that differs from `length`. | **Read the Size** (item 17) |
| `no_duration` | Notice | A track has no `itunes:duration`. | **Open the Track**. The track page shows the notice of ADR 0130 item 3. |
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
18. The local findings come again at each change of the draft. The reads run when the user opens the check, and when the user selects **Check Again**. A failed read gives no finding and a notice: "Studio could not read this address."

### The Tab Issues

19. The page of an album, an artist, a label or a playlist has the tab **Issues** before **Settings** (archived [ADR 0239](0239-the-panel-holds-the-content-and-the-page-has-tabs.md) item 2. ADR 0275 item 1 removes this tab). The tab label is "Issues ({n})", for example "Issues (3)". With no finding, the label is "Issues". The crumb of the page and the select menu of the tabs use the same name (archived ADR 0239 item 6).
20. The count of the tab is the count of the local findings and of the last reads in this session of Studio. The API keeps the last read facts of each feed in memory until the feed changes or Studio stops.
21. The page has this text first: "Studio does not change the feed until you select a button. Each change goes to the draft, and you review it before the write." Then each finding is one row with its level, its title, its reason and one button. A read-only feed has no button (item 22), so its page does not show this text.
22. A read-only feed shows its findings with no button. A connected app or a show grant can wait for a draft: a granted change stops while the feed has a draft with changes (ADR 0255 item 51). When the feed has a grant, the page says this above the rows.
23. A page with no finding shows "Studio found no problem in this feed." and **Check Again**.

### What Music Index Holds

24. The reads of item 18 also send `GET /v1/feeds/{guid}` and `GET /v1/feeds/{guid}/copies` to the Music Index API of Studio. For the check, they go out only when the user opens the check and when the user selects **Check Again**. A failed read gives the line of item 18 with the address of the request.
25. After a write with a podping, the feed page shows a notice with the state of the podping. For that notice, Studio also sends `GET /v1/feeds/{guid}` at intervals, until Music Index has read the write. A limit stops the requests, and **Check Again** on the notice starts them again. A write with a move shows only the notice of ADR 0184. ADR 0228 items 8 to 10 give the **Dismiss** button, the time that the notice stays and its height. ADR 0228 item 9 and ADR 0299 items 144 and 145 give the button of a podping line.
26. The facts of the index stay in memory with the other facts of item 20. A feed with no `podcast:guid` gives no request.
27. The finding `index_address_differs` has the level Notice. It shows when the `feed_url` of the index is not the public address of the feed.
28. A difference of spelling only (item 14) gives no finding. When the index does not hold the feed, the check gives no finding, and the line of item 34 says "Music Index does not hold this feed yet." For a draft that is hidden from apps, the line says "Music Index does not hold this feed.", because Music Index does not take a hidden feed. An answer 404 with `superseded_by` gives the finding `index_guid_changed` of ADR 0249 item 11 in place of this line.
29. The button of the finding is **Show the Ways**. Its sheet gives two ways: an HTTP 301 redirect at the old host, and a request to the operator of the index. This finding changes no feed, so a read-only feed shows the button too. Studio puts no pointer file at the address of the index.
30. The finding `copy_other_recipients` has the level Warning. It shows for each copy with `open` and `differs_recipients`. Its title is "A copy pays other people", and its reason gives the URL of the copy.
31. No finding of items 24 to 38 gives a mark outside the tab **Issues**, so the other two apps of the suite need no change.
32. The button **Show What to Do** opens a sheet. The sheet says that only the operator of Music Index can remove the copy. It gives a report with the GUID, the public address of the feed and the URL of the copy, and the button **Copy the Report**. Studio sends no report.
33. This button changes no feed, so a read-only feed shows it too. **Show What to Do** and **Show the Ways** are the two exceptions to item 22.
34. A line under the rows says "Music Index has not read your last write yet." when the `last_build_date` of the index is earlier than the `lastBuildDate` of the last write of Studio (ADR 0127). The line is not a finding, and the count does not change.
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
41. Before a change of the Catalog (ADR 0295 items 82 and 88) sets the roles, the move corrects each link of item 39 in the drafts that it changes. Thus the match of ADR 0255 item 12 then finds the release, and the release gets its role.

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
44. **Add Tracks**, **Add a Cover**, **Open the Track** and **Add a Recipient** open a field or a sheet. They send no request and change no draft. **Add Tracks** opens the step that adds tracks to the release. **Add a Cover** opens the artwork sheet of the feed. **Add a Recipient** opens the payment page of the feed with the form "Add a Recipient" open.
45. **Use LNURL Address** and **Use Node Address** are repairs (item 4). The repair changes the type of each recipient in the draft that has that address and the other type. It does this in the feed value block and in each track value block. It changes no address, no split and no name. The user then sees the change in Review.
46. A recipient address that matches no format gives no finding. Only the form refuses it (item 53).

### The Release Checklist

47. The page of a release shows a checklist under its header when the draft has at least one finding of `no_tracks`, `no_cover`, `no_audio_file`, `no_recipient` or `no_artist_page`. With none of them, the checklist does not show.
48. The checklist title is "This release needs {n} things", or "This release needs 1 thing". The checklist has five rows in this order: "Tracks", "Cover image", "Audio file of each track", "Payment recipient" and "Artist page".
    - A row with no finding shows a check mark.
    - A row with a finding shows a cross and the button of item 42. The row "Artist page" has **Link a Page** when the draft has the finding `no_artist_page`.
    - When more than one track has no audio file, the row reads "{n} tracks have no audio file", and **Open the Track** opens the first one.
49. The checklist gets its rows from the findings of the check of the draft. The UI calculates no condition again. The rows change with each change of the draft, as the local findings do (item 18).
50. **Link a Page** in the checklist does the same action as **Link a Page** on the tab **Issues**. The checklist and the tab **Issues** use one function (item 44).
51. The tab **Issues** shows the five findings of item 42 as rows, as it shows each other finding. Each one counts in the tab label "Issues ({n})".

### The Address Type

52. A recipient row on the payment page has a warning mark when its address has a `wrong_address_type` finding.
53. Each form with the menu "Type" of an address shows the fields of the selected type only:

    | Type | Fields |
    |---|---|
    | "LNURL Address" | "LNURL address" |
    | "Node Address" | "Node address", "Custom key" (optional), "Account" (optional) |

    Each field has its own hint and its own format check. A node address is 66 hexadecimal characters. An LNURL address has the form that `keysend::lookup_url` accepts. The labels of the two optional fields tell that they are optional.
54. Each field keeps its text when the user changes the menu. The save uses the fields of the selected type only. When the text of a field matches the other type, the field tells the reason. It then has the button **Use LNURL Address** or **Use Node Address**. The button moves the text to the field of the other type and changes the menu.
55. The menu "Type" and the panel of ADR 0217 items 7 and 8 stay. The words of ADR 0138 stay.

### A New Release Opens Add Tracks

56. **Make the Release** can make a release with no track and no live item. Then the page of the release opens, and the sheet "Add tracks" opens on it. A release made from a different feed with tracks opens with no sheet. A playlist opens with no sheet.
57. A close of the sheet keeps the release page open, with its checklist. The sheet does not open again by itself.

### The Type Of A Feed

58. The core gives a feed a **medium problem** when its channel has no `podcast:medium` value that Studio edits. These values are `music`, `musicL` and `publisher`, in uppercase or lowercase letters. One of these conditions must also apply:
    - **Misspelled tag**: a child of the channel in the `podcast` namespace has a local name that is not `medium`. Its distance to `medium` is 1 or 2 edits, in uppercase or lowercase letters. An example is `podcast:meduim`.
    - **Other namespace**: a child of the channel has the local name `medium` in a namespace that is not `podcast`, or in no namespace.
    - **Misspelled value**: `podcast:medium` has a value that is not a known medium, and its distance to `music`, `musicL` or `publisher` is 1 or 2 edits. An example is `msuic`.
    - **No tag**: the channel has no `podcast:medium` and no element of the three conditions above. Also, one or more items have an `enclosure` with an `audio/` type.
59. A medium problem gives its condition and the full tag as it is in the file, for example `<podcast:meduim>music</podcast:meduim>`. It gives the line number when the core can find it. It also gives the suggested medium: the value of the bad tag when that value is a medium of item 62, else no value.
60. A feed with `podcast:medium` `podcast`, or with a different known medium, has no medium problem. ADR 0295 item 64 stays for that feed.
61. The page of a feed with a medium problem shows a notice. The notice replaces the text of ADR 0295 item 64:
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
65. Review shows the change as each other change of a draft. The user writes it with the write button of Review, or discards it. After the write, Studio reads the feed again. The feed then has its type. Studio shows it in Overview and in the left panel as each feed of that type (ADR 0295 items 28 and 42), and opens it in the editor.
66. A feed with a medium problem and no file host shows the notice of item 61 with no menu. The notice ends with "Connect the folder that holds this file in File hosts to correct it."
67. A candidate of ADR 0019 item 4 also gives the medium problem of item 58. The row of the list of found feeds then shows the cause after the type:
    - "misspelled tag {tag}" for a misspelled tag, an other namespace or a misspelled value.
    - "no medium tag" for no tag.

    The user can add the feed. The page of item 61 then offers the correction.

### A Link With No Role

68. A link with no role is a `podcast:remoteItem` in `podcast:publisher` with `medium="publisher"` and no `rel` attribute. It is not an artist link. ADR 0256 item 17 does not change. ADR 0271 items 1 and 8 give the repair of such a link, its panel in Review and the level on a read-only feed.

## Alternatives Considered

- Keep the seven ADRs current and add a fourth "Changed by" line. Not chosen: the global decision of 2026-11-14 permits three.
- One consolidation for each old ADR. Not chosen: the seven ADRs give one area, and their changes cross each other.
- Restate the rules of ADR 0228 items 8 to 10, ADR 0244 item 2, ADR 0245 items 1 to 4, ADR 0249 item 11 and ADR 0271 items 1 and 8 here. Not chosen: those ADRs are current and own their rules. This ADR names each one at its item.

## Consequences

- An agent reads one ADR for the feed check, the tab **Issues**, the release checklist, the address type and the type of a feed.
- A new finding kind or a new level changes this ADR.
- The code comments in `crates/` that name ADR 0174, ADR 0175, ADR 0219, ADR 0224, ADR 0247, ADR 0250 and ADR 0252 stay. A subsequent task changes them to the items of this ADR.

## How This Decision Is Checked

Mechanical. The tests of the seven ADRs and of the changing ADRs enforce these items, and this ADR adds no test:

- Core tests in `crates/core/src/feed_check.rs` examine items 5, 7, 8, 11, 14, 42, 43 and 68. Examples are `a_feed_with_no_condition_gives_no_finding`, `the_spelling_rule_has_three_changes`, `a_refused_link_gives_no_finding`, `a_split_sum_other_than_100_gives_no_finding`, `release_findings_apply_only_to_music_releases`, `old_link_check_requires_an_unknown_guid_and_accepts_url_spelling` and `page_findings_follow_adr_0213_for_releases_playlists_shows_and_publishers`.
- Core tests in `crates/core/tests/feed_check_repair.rs` examine the repairs of items 12, 17, 40 and 45. Examples are `add_the_link_with_a_body_that_has_another_guid_changes_no_draft_and_gives_the_reason`, `address_type_repair_changes_matching_feed_and_track_recipients_only` and `a_stale_revision_and_a_wrong_proof_change_nothing`.
- Core tests in `crates/core/src/feed_reads.rs` examine the reads of items 15, 16, 24 and 26. Examples are `the_chain_of_the_tag_ends_at_a_third_address`, `a_server_that_gives_no_range_answer_gives_no_fact_and_a_failed_read_is_unreadable`, `a_feed_with_no_guid_sends_no_request_to_the_index` and `a_superseded_index_answer_gives_the_guid_change_finding`.
- `crates/core/tests/corpus.rs` `the_check_of_each_corpus_feed_changes_no_byte` examines items 1 and 4. `crates/core/tests/placeholder_guid.rs` `a_new_feed_has_a_self_link_with_the_exact_public_address` examines item 13.
- Core tests in `crates/core/src/medium_problem.rs` and `crates/core/tests/pipeline.rs` `correct_medium_repairs_each_problem_through_the_draft` examine items 58 to 60 and 64.
- API tests in `crates/api/src/tests.rs` examine items 41 and 63: `gather_corrects_an_old_guid_before_linking_the_release_and_discard_restores_it` and `a_feed_with_a_bad_medium_shows_a_cause_and_the_draft_repair`.
- UI tests in `crates/api/ui-tests/feedcheck.test.mjs` examine items 9, 19 to 23, 32, 33, 40, 47 to 52 and 68. Examples are "the tab label has the count, and no count for no finding", "stop findings come first and stop the write", "read-only index findings keep their two sheet actions" and "the release checklist uses the five finding kinds and their existing actions".
- UI tests in `crates/api/ui-tests/outsidecheck.test.mjs` examine item 25. `crates/api/ui-tests/new-release-flow.test.mjs` "only a new release opens Add tracks" examines item 56. `crates/api/ui-tests/recipients.test.mjs` examines item 54.
- UI tests in `crates/api/ui-tests/shell.test.mjs` and `crates/api/ui-tests/words.test.mjs` examine items 61, 62 and 67.

No test examines the level Notice of a page finding on a read-only feed in the API. `crates/api/src/feed_check.rs` holds that logic, and ADR 0271 item 8 owns the rule.

Visual: no new visual check. Tasks 109, 110, 177 to 179, 190, 237, 241 and 247 gave the visual checks of these items.

Human: no new human check. The human gate of ADR 0174 stays open until it runs. In the AppImage, a repair of a real feed goes to Review, and the write puts it on a real file host. The human gate of ADR 0175 also stays open. In the AppImage, the check of a real feed shows what Music Index holds, and **Copy the Report** puts the report on the clipboard.

## Item Map

The map gives the item of this ADR for each old item. "Changed" names the subsequent ADR that gave a change to the item.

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
| ADR 0174 item 17 | 19 (changed: ADR 0228 item 13, the tab label; ADR 0239, the tabs) |
| ADR 0174 items 18 and 19 | 20 and 21 |
| ADR 0174 item 20 | 22 (changed: ADR 0175 item 9; the grant rule of ADR 0054 item 16 is now ADR 0255 item 51) |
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
