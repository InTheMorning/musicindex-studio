# ADR 0388: Feed Check

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0316](../archive/adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md), Page-open reads and the Show button.
- Supersedes: [ADR 0326](../archive/adr/0326-feed-check.md), Feed Check.

## Context

Studio checks the draft, reads public addresses and asks Music Index what it holds. The editor shows findings in the release list and the sheet "Feed Check". The check also identifies a bad or missing feed type. The user can open a repair in Review and write it.

## Decision

### The Check

1. The core module `feed_check` has one check function. It takes a feed, its public address and the facts of its reads. It gives a list of findings and sends no network request. The check applies to each feed that Studio opens in the editor. It also applies to read-only feeds. See [ADR 0299](0299-feed-moves-and-retirement.md) items 15 to 27.

2. Each finding has a kind, a level, a title, a reason and the entry that it is about. It has a repair when one exists.

3. The core gathers the local and network facts in a different step from the check. It gets the local facts from the draft and the collection. It gets the network facts separately, through reads with `NetPolicy::Public` (items 15 and 16). See [ADR 0057](0057-the-private-network-guard-of-the-server.md) items 1 to 4 for the server network guard.

4. The check changes no feed. A repair changes only the draft, after the user selects its button. The user reviews the diff before the write. See [ADR 0007](0007-draft-diff-write-and-announce.md) items 1 to 3.

    The check preserves the source bytes. A read and a write with no edit keep the source bytes. See [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) item 2.

5. These conditions give no finding:
    - A split sum other than 100. `split` is "The number of shares".
    - A media type other than `audio/mpeg`.
    - A track with no image.
    - A missing optional element, such as `podcast:locked`. A missing item `pubDate` is outside this exception. See [ADR 0304](0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) items 5 to 8.

6. A difference between the local feed GUID and the index GUID gives no finding in item 11. To compare these GUIDs, Studio needs a lookup by URL in Stophammer. See [ADR 0299](0299-feed-moves-and-retirement.md) item 36 condition 5. Items 24 to 38 give the index checks.

### The Levels

7. The levels are **Stop**, **Warning**, **Notice** and **Question**. A new level needs a decision record that changes this item. Give the level Stop to each new finding that stops the write.
    - A Stop finding makes Review refuse the write. The core gives `no_artist_page` and `no_publisher_page` this level, subject to item 10. For `short_address`, see [ADR 0245](0245-review-repairs-short-addresses-and-offers-the-people-values.md) item 1. For `no_support_address`, see [ADR 0309](0309-a-support-link-needs-an-address.md) item 2.
    - A Notice gives a repair or a button that opens the applicable field. Item 11 lists findings with no action, and item 22 covers read-only feeds.
    - A Question needs a value from the user and has no repair.

8. Review stops the write for a Stop finding only. The check gives each condition one level and stops no write. When [ADR 0299](0299-feed-moves-and-retirement.md) items 36 to 39 require a link refusal, Review shows the refusal and the check gives no link finding.

9. The sheet "Feed Check" shows Stop findings first, then Warning, Notice and Question findings. The Stop label is "Stops the write". The Stop and Warning labels use the error color of the theme. Item 20 gives the count.

10. For the page-link finding and its text, see [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) items 17 and 18. For the destination of **Link a Page**, see [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 18. For the Review refusal and the Notice level of page-link findings on a read-only feed, see [ADR 0271](0271-a-page-link-in-review.md) items 1 to 8. For the exceptions to the page refusal, see [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) item 22. Items 48 and 73 give the location of these findings.

### The Findings Of A Feed

11. These finding kinds apply to each feed. A new finding kind needs a decision record that changes this item. Items 27, 30, 40 and 42 give more kinds. Other owners give these findings:

    - For `unlisted_by_page`, see [ADR 0234](0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) items 5 and 6.
    - For `unknown_fee`, see [ADR 0244](0244-studio-reads-the-fee-value-of-musicindex-adr-0088.md) item 2.
    - For `short_address`, see [ADR 0245](0245-review-repairs-short-addresses-and-offers-the-people-values.md) items 1 to 4. The repair requires a dot in the host and identifies the finding by its field path.
    - For `guid_changed_outside` and `index_guid_changed`, see [ADR 0368](0368-feed-types-and-feed-identity.md) items 14, 15 and 20.
    - For page-link findings, see [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) items 17 to 19 and [ADR 0271](0271-a-page-link-in-review.md) item 8.
    - For `podroll_no_guid`, see [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 14 to 17.
    - For `no_pub_date` and `date_not_read`, see [ADR 0304](0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) items 5 to 12. For podcasts and their live items, see [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 5.
    - For `no_support_address`, see [ADR 0309](0309-a-support-link-needs-an-address.md) item 2.
    - For `missing_file` on each feed type, see [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 1 to 6. See item 87 for podcast episode files.

    | Kind | Level | Condition | Repair |
    |---|---|---|---|
    | `no_self_link` | Notice | The feed has a public address and no self link. | **Add the Link** (item 12) |
    | `self_link_differs` | Notice | The self link differs from the public address, and the draft does not change it. | **Use the Public Address** (item 12) |
    | `self_link_spelling` | Notice | The self link or the tag differs from the public address only in its spelling (item 14). | **Use the Public Address** (item 12). The repair keeps the tag, as [ADR 0299](0299-feed-moves-and-retirement.md) item 64 requires. |
    | `http_file` | Notice | An enclosure or an image has an `http` address, and the `https` address gives the same file (item 16). | **Use the https Address** |
    | `no_file_size` | Notice | An enclosure has no `length`, or `length` is 0. | **Read the Size** (item 17) |
    | `wrong_file_size` | Notice | The host gives a `Content-Length` that differs from `length`. | **Read the Size** (item 17) |
    | `no_duration` | Notice | A track has no `itunes:duration`. | **Open the Track**. The track page shows the notice of [ADR 0130](0130-the-facts-of-an-audio-file-stay-locked.md) item 3. A group of these findings also gets one row with **Read the Durations** (items 80 to 85). |
    | `move_not_confirmed` | Notice | The tag names a URL, and the body at that URL names a third URL (item 15). | None. The finding gives each URL of the chain. |
    | `no_language` | Question | The feed has no `language`. | **Select a Language** opens the field. |

### The Self Link

12. **Add the Link** and **Use the Public Address** first read the public address. The repair requires an RSS feed at that address with the draft's `podcast:guid`. On success, **Use the Public Address** sets each link of the finding to the exact public address. On failure, the repair changes nothing and gives the reason. A wrong self link can move the record in Stophammer.

13. `pipeline::new_feed` gives a new feed a self link with the exact text of its public address, when it has one. For a placeholder GUID, see [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 8. A copy follows `copy_feed`.

14. The self link uses the exact text of the public address. For exact comparison, see [ADR 0299](0299-feed-moves-and-retirement.md) item 29. To compare spelling, use lower case for the scheme and host. Remove the default port. Replace an empty path with `/`.

### The Reads

15. `move_not_confirmed` uses the chain reader from [ADR 0299](0299-feed-moves-and-retirement.md) items 28 to 36, with a limit of 10 hops. The finding shows when the chain ends at a URL that differs from the URL in `itunes:new-feed-url`.

16. `http_file` compares the HTTP and HTTPS addresses. A match requires equal `Content-Length` values and equal first 64 KiB. If a server does not answer a range request, the check gives no finding for that file.

17. **Read the Size** sends the `HEAD` request of [ADR 0023](0023-web-addresses-and-audio-file-facts.md) item 5. It puts `Content-Length` into `length` in the draft as a locked fact. See [ADR 0130](0130-the-facts-of-an-audio-file-stay-locked.md) items 1 to 3.

18. Each change of the draft updates the local findings. Each page with "Feed check" starts the address and index reads once at page open, after the first local answer. A draft save and a sheet open do not run the reads again. **Check Again** runs them again. A failed read gives no finding and gives a "Not read" row (item 73). For file status reads, see [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 1 to 4.

### Findings In The Editor

19. The feed editor has no tab **Issues** and no tab label "Issues ({n})". For the tabs and their sequence, see [ADR 0305](0305-shell-and-navigation.md) items 46 to 52 and [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 6.

20. The count includes the local findings and the findings from the last reads in this Studio session. The API keeps the last read facts of each feed in memory until the feed changes or Studio stops. The count excludes addresses that the reads could not reach. Items 51 and 70 give the counts on the page.

21. The sheet has no lead text about repairs or Review. Each finding has one row with its level, title, reason and any buttons. See items 22 and 73.

22. A read-only feed shows its findings without action buttons, subject to item 33. When the feed has a grant, the sheet explains above the rows that a draft with changes blocks a granted change. See [ADR 0364](0364-connected-apps-and-grants.md) items 23 and 49.

23. When the sheet has no finding or "Not read" row, it shows "Studio found no problem in this feed." The footer has **Check Again** (item 74).

### What Music Index Holds

24. The reads in item 18 use two requests to the Music Index API: `GET /v1/feeds/{guid}` and `GET /v1/feeds/{guid}/copies`. A failed request gives a "Not read" row with its request address.

25. After a write with a podping, the feed page shows the podping state, subject to the exceptions below. For this notice, Studio polls `GET /v1/feeds/{guid}` until Music Index has read the write or the request limit applies. **Check Again** starts the wait again. See [ADR 0375](0375-undo-and-changed-fields.md) items 42 to 45 for the notice, polling and move exception. See [ADR 0299](0299-feed-moves-and-retirement.md) items 144 and 145 for the podping action. The menu for the notice actions follows [ADR 0319](0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 2 and 3.

    A write of a hidden feed starts no polling for the notice and shows no notice. It sends a podping only if the write hides the feed. A stored write of a hidden feed gives no notice. The notice of an earlier write goes away when the feed becomes hidden. A write that clears "Hide from apps" sends a podping and shows the usual notice. See [ADR 0346](0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) items 4 to 8.

26. The index facts stay in memory with the facts in item 20. A feed with no `podcast:guid` sends no index check request.

27. `index_address_differs` is a Notice when the index `feed_url` differs from the public address. Its title is "Music Index has another address".

28. A spelling difference alone gives no finding (item 14). When the index does not hold the feed, the check gives no finding. The line says "Music Index does not hold this feed yet." For a hidden draft it says "Music Index does not hold this feed." The index does not take a hidden feed. A 404 with `superseded_by` gives `index_guid_changed` in place of the line. See [ADR 0368](0368-feed-types-and-feed-identity.md) item 20.

29. **Show the Ways** opens the sheet with the two ways to correct the address. The user can ask for an HTTP 301 redirect at the old host or contact the operator of Music Index. Studio puts no pointer file at the index address.

30. `copy_other_recipients` is a Warning for each copy with `open` and `differs_recipients`. Its title is "A copy pays other people". Its reason gives the URL of the copy.

31. Feed check findings give marks only in the rows in items 48 and 69, and in the sheet in item 72. The recipient warning mark in item 52 also applies. For a missing file, see [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 5 and 6. The left panel, Overview and the other apps in the suite have no marks for these findings.

32. **Show What to Do** opens a sheet. It says that only the operator of Music Index can remove the copy. The report gives the GUID, the public address and the copy URL. **Copy the Report** copies the report to the clipboard. Studio sends no report.

33. **Show What to Do** and **Show the Ways** are the two exceptions to item 22. They change no feed.

34. The check compares the index `last_build_date` with the `lastBuildDate` of the last Studio write. If the index date is earlier, the line under the rows says "Music Index has not read your last write yet." See [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) item 1. The line does not count as a finding.

35. A copy with the same recipients, a closed copy and a pending GUID change give no finding.

36. Items 24 and 25 give the only index requests for this check and the notice after a write.

37. The index findings do not stop a write.

38. Studio does not resolve a copy or change a GUID in the index. Stophammer ADR 0052, Stophammer ADR 0058 and Stophammer ADR 0106 give the index rules for copies and GUID changes. For the index change of a GUID at the same URL, see [ADR 0368](0368-feed-types-and-feed-identity.md) item 23.

### The Link With An Old GUID

39. A `podcast:remoteItem` in a collection draft has an old GUID when all these conditions apply:
    - Its `feedGuid` names no feed of the collection.
    - Its `feedUrl` names a feed of the collection, with the spelling rule in item 14.
    - That feed has a different `podcast:guid`.

    The check sends no request to find such a link. In phase 1, items 39 to 41 exclude links in `podcast:publisher` of a podcast. See [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 4.

40. `link_guid_old` is a Warning. Its title is "A link to {title} has an old GUID". Its reason gives both GUIDs. **Use the GUID of {title}** sets `feedGuid` on each such link in this draft that names that feed. The repair changes no other draft.

41. A Catalog change corrects the links in item 39 in the affected drafts before it sets roles. See [ADR 0345](0345-catalog-and-overview.md) items 82 and 88. The match in [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 12 then finds the release and the release gets its role.

### The Findings Of A Release

42. The core gives these five finding kinds. Each one has the level Notice. Item 11 gives the other finding owners.

    | Kind | Condition | Title | Reason | Button |
    |---|---|---|---|---|
    | `no_tracks` | A release has no track and no live item. | "No tracks" | "Listeners have nothing to play." | **Add Tracks** |
    | `no_cover` | A release has no feed image. | "No cover image" | "Apps show a blank square in place of the cover." | **Add a Cover** |
    | `no_audio_file` | A track has no enclosure. One finding for each track. | "{track} has no audio file" | "Listeners cannot play this track." | **Open the Track** |
    | `no_recipient` | A release has no payment recipient in the feed value block and in no track value block. | "No payment recipient" | "Listeners cannot pay you." | **Add a Recipient** |
    | `wrong_address_type` | A recipient address matches the format of the other type (item 53). One finding for each address. | "{name} has the wrong address type" | "{address} is an LNURL address. The type is Node address." Or the same text with the two types in the other order. | **Use LNURL Address** or **Use Node Address** |

43. "A release" is a feed with `podcast:medium` `music`. `no_tracks`, `no_cover` and `no_recipient` apply only to a release. `no_audio_file` and `wrong_address_type` apply to each feed that the editor opens. For podcast limits, see [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) items 3 to 5.
44. **Add Tracks**, **Add a Cover**, **Open the Track** and **Add a Recipient** open a field or sheet. They send no request and change no draft. **Add Tracks** opens the step to add tracks. **Add a Cover** opens the feed artwork sheet. See [ADR 0372](0372-artwork-and-file-fields.md) item 8.

    **Add a Recipient** opens the payment page with the form "Add a Recipient" open. Item 75 gives the order of the actions.

45. **Use LNURL Address** and **Use Node Address** change the type of each recipient with that address and the other type. They apply to the feed and track value blocks in the draft. The address, split and name stay the same. The user reviews the change before the write.

46. A recipient address that matches no format gives no finding. Only the form refuses it (item 53).

### The Release List

47. The release list is always below the header and above the tabs. At 760 px or less, its line starts closed each time the page opens. The line uses the target height and is a button with `aria-expanded`. It shows a mark, the list title and a chevron. It opens and closes the six rows in place.

    When the row "Feed check" has **Show**, the line also shows "Feed check: " and the row text in the muted color. This part moves to a second line when the two parts do not fit. The accessible name separates the two parts with " · ". A cross takes priority over "–", and "–" takes priority over "✓".

48. The six rows are "Tracks", "Cover image", "Audio file of each track", "Payment recipient", "Artist page" and "Feed check", in that sequence.

    - Before the first answer, the first five rows show "–" with no buttons. The title is "Checking this release…".
    - After the first answer, a finding in the first five rows gives "×" and a button when the action exists. A row with no finding gives "✓", subject to the rule for the audio row below.
    - With more than one track without audio, the third row says "{n} tracks have no audio file". **Open the Track** opens the first of them.
    - With `no_tracks`, the audio row shows "–" with no button.
    - The "Artist page" row shows only one action for `no_artist_page`. With a link with no role, it shows **Make It the Artist Link**. Otherwise it shows **Link a Page**. The details of [ADR 0271](0271-a-page-link-in-review.md) item 8 stay out of the row. Review shows them before a write as [ADR 0271](0271-a-page-link-in-review.md) items 1 to 6 give.
    - A finding with no applicable repair action gives no button. This includes a page-link finding on a read-only release.

    The title counts the first five rows with "×". It says "This release needs {n} things", "This release needs 1 thing" or "This release has each thing it needs." The "Feed check" row does not count in this title.

    After a completed delete, the list keeps all six rows. Each row shows "–" without a button. The title is "The feed file is deleted. Put the file back to check this release."

49. The list uses the draft check findings. The rows change with each change of the draft (item 18). The UI calculates no feed condition. For the audio row, the UI reads only `no_tracks` to give the mark "–" in item 48.

50. The release list and the sheet "Feed Check" use one function for finding actions, including **Link a Page**.

51. The release row "Feed check" follows item 70. Its count and sheet exclude `no_tracks`, `no_cover`, `no_audio_file`, `no_recipient` and `no_artist_page`. Each of these findings appears only in its checklist row.

### The Address Type

52. A recipient row on the payment page has a warning mark when its address has a `wrong_address_type` finding.
53. Each form with the menu "Type" of an address shows only the fields of the selected type. This includes the wallet forms of a person.

    | Type | Fields |
    |---|---|
    | "LNURL Address" | "LNURL address" |
    | "Node Address" | "Node address", "Custom key (optional)", "Account (optional)" |

    Each field has its own hint and format check. A node address has 66 hexadecimal characters. An LNURL address uses the format that `keysend::lookup_url` accepts.

54. Each field keeps its text when the user changes "Type". Save uses only the selected type’s fields. If the text matches the other type, the field gives the reason. **Use LNURL Address** or **Use Node Address** moves the text to the other field and selects its type.

55. For the panel below "Type" and the form refusal, see [ADR 0217](0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md) items 7, 8 and 11. For the address-type terms, see [ADR 0332](0332-people.md) items 82 and 83.

### Add Tracks On A New Release

56. **Make the Release** can make a release with no track and no live item. The release page opens with the sheet "Add tracks". A release made from a different feed with tracks opens with no sheet. A playlist opens with no sheet.

57. Closing "Add tracks" keeps the release page and its list open. The sheet does not open again by itself.

### The Type Of A Feed

58. The core gives a channel a **medium problem** when it has no editable `podcast:medium` and one of these conditions applies. Studio edits `music`, `musicL`, `publisher` and `podcast`, regardless of letter case.

    - **Misspelled tag**: a child element in the `podcast` namespace has a local name 1 or 2 edits from `medium`, regardless of letter case. An example is `podcast:meduim`.
    - **Other namespace**: a child element has the local name `medium` in a different namespace or in no namespace.
    - **Misspelled value**: an unknown `podcast:medium` value is 1 or 2 edits from an editable value. An example is `msuic`.
    - **No tag**: the channel has no `podcast:medium` and has none of the other conditions above. One or more items have an `enclosure` with an `audio/` type.

59. A medium problem gives its condition, the full source tag when present and its line number when available. A bad tag with an editable value gives that value as the suggestion. With no tag, the core suggests `podcast` if no item has `podcast:valueTimeSplit` and the feed has no `podcast:remoteItem` with `medium="music"`. See [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) item 12. Otherwise the problem has no suggested value.

60. A known `podcast:medium` value, including `podcast`, gives no medium problem. For a known type that the editor cannot open, see [ADR 0345](0345-catalog-and-overview.md) item 64.

61. The medium problem notice has the title "Studio does not know the type of this feed". It replaces the cause from [ADR 0345](0345-catalog-and-overview.md) item 64.

    - For a misspelled tag, another namespace or a misspelled value, it says "Line {n} has {tag}. Studio reads only `<podcast:medium>`." With no line number it starts with "This feed has {tag}."
    - For no tag it says "This feed has no `<podcast:medium>` tag."

62. The menu "Type of this feed" has these values, in sequence:
    1. "Release (music)"
    2. "Playlist (musicL)"
    3. "Artist or label page (publisher)"
    4. "Podcast (podcast)"

    The menu starts on the suggested medium or "Select a type".

63. At page open, `GET /api/v1/feeds/{id}/medium-problem` gives the problem for that feed. The feed list needs no host read.

    The primary button **Review the Change** is disabled until the menu has a type. It repairs the draft and opens Review. The only API route for this repair is `POST /api/v1/feeds/{id}/medium`. It refuses a feed with no medium problem.

64. The repair writes `<podcast:medium>` with the selected value and changes no other element.
    - For a misspelled tag or another namespace, it removes the elements that caused the problem and uses the position of the bad element.
    - For a misspelled value, it changes only the value.
    - For no tag, it uses the writer’s position for a new `podcast:medium`.

65. The feed list uses the editable medium of the draft so the editor can open Review. Review shows the draft change. The user writes the change with the write button of Review or discards it. After the write, Studio reads the feed again and opens it in the editor with its type. Overview and the left panel show it with that type. See [ADR 0345](0345-catalog-and-overview.md) items 28 and 42.

66. A feed with a medium problem and no file host shows the notice of item 61 with no menu. The notice ends with "Connect the folder that holds this file in File hosts to correct it."
67. A found feed candidate from [ADR 0019](../archive/adr/0019-select-a-feed-from-the-host.md) item 4 also gives the medium problem. Its result row shows the cause after the type. It says "misspelled tag {tag}" for a misspelled tag, another namespace or a misspelled value. With no tag it says "no medium tag". The user can add the feed and correct it on its page.

### A Link With No Role

68. A link with no role is a `podcast:remoteItem` in `podcast:publisher` with `medium="publisher"` and no `rel` attribute. It does not meet the artist-link requirement of [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) item 17. See [ADR 0271](0271-a-page-link-in-review.md) items 1 and 8 for its repair, Review panel and read-only level.

### The Feed Check Row

69. Each editor feed page other than a release has one row "Feed check" below the header and above the tabs. This includes artist, label, publisher and curator pages, playlists and podcasts. The row shows at all times.

    At 760 px or less, the row is one line of the target height with no box. When item 70 gives **Show**, the full line is the button. It shows the mark, "Feed check", the row text and "›". The button name includes "Feed check" and the row text. Without a button the line uses the muted color. It says "✓ Feed check" for "No problem" and "– Feed check · Checking…" during the read.

70. The row states below apply on a release and on each other feed page. The operator can change the states after the read and the technical choice in item 72.

    - While the reads run: the mark "–" and the text "Checking…". The row has no button.
    - With no finding and no address that a read did not reach: the mark "✓" and the text "No problem". The row has no button.
    - With one finding or more: the mark "×" and the text "1 finding" or "{n} findings". The row has the button **Show**.
    - With no finding and one or more unread addresses: the mark "–" and the text "1 address not read" or "{n} addresses not read". The row has the button **Show**.
    - When the check fails: the mark "–" and the text "Not checked". The row has the button **Show**, and the sheet shows the error and **Check Again**.
    - When the feed file is deleted: the mark "–" and the text "Not checked". The row has no button.

71. The row has the same height in each condition, with or without a button. A change of the count moves no section.

### The Feed Check Sheet

72. **Show** opens "Feed Check: {title}" with the results of the reads in items 18 and 24. **Check Again** runs the reads again. The index line alone gives no **Show** button. It appears when the sheet opens for a different row.

    A button must offer an action the user can take. See [ADR 0370](0370-changes-from-outside-and-merges.md) item 34.

73. The sheet has this sequence:
    1. The read-only or grant text (item 22).
    2. The finding rows in item 9 order, with the level, title, reason and available buttons. The page-link finding for a feed other than a release shows here, with the lines and buttons of [ADR 0271](0271-a-page-link-in-review.md) item 8. The one-sided page-link finding of [ADR 0234](0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 5 also shows here. For a GUID that changed outside Studio, see [ADR 0368](0368-feed-types-and-feed-identity.md) items 14 and 15.
    3. One row per address that a read did not reach, with the label "Not read" and the reason "Studio could not read this address." These rows have no separate section.
    4. The index line (item 34).
    5. With no row, the text "Studio found no problem in this feed." Before the first answer, the text "Studio is reading the addresses of this feed."

74. The footer of the sheet has **Close** and **Check Again**. During a read, **Check Again** shows "Checking…" and is disabled.
75. A repair keeps the sheet open and updates the rows. A button that opens a field, tab or sheet closes "Feed Check" first. This applies to **Open the Track**, **Add Tracks** and **Add a Cover**. It also applies to **Add a Recipient**, **Link a Page** and **Select a Language**. **Write {page}…** also closes the sheet first, then opens the page and Review. See [ADR 0234](0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) items 5 and 6.

76. **Show What to Do** and **Show the Ways** replace the sheet "Feed Check" with their sheets (items 29 and 32).

77. **‹ Feed Check** is at the left of each replacement sheet footer. It opens "Feed Check" again. **Close** closes both sheets.

78. Each sheet in items 72 and 76 fits at 390 px and 761 px. Each is in `tools/sheets.json`. See [ADR 0214](0214-each-sheet-fits-the-window-and-the-walk-opens-it.md) items 1 to 5.

### The Height Of The Release List

79. All six rows have the same height with or without a button. The list keeps its height in each condition. At 760 px or less, this rule applies to the open list.

### Read The Durations

80. On a release or playlist, the sheet groups one or more `no_duration` findings under one row. That row says "{n} tracks have no duration" or "1 track has no duration", with **Read the Durations**. Each finding keeps its own row and **Open the Track** action.

81. **Read the Durations** reads each affected audio file in the browser. The browser loads only metadata. It reads at most 3 files at a time and waits at most 20 seconds for each file. It uses the plain enclosure address without an OP3 prefix. See [ADR 0372](0372-artwork-and-file-fields.md) item 59 for OP3.

82. Studio puts the durations that it read into the draft in one edit. One **Undo** removes all of them. See [ADR 0375](0375-undo-and-changed-fields.md) items 3 to 5. Review shows the durations before the write.

83. If a file fails to load or gives no finite duration, the track keeps its finding. The row says "Studio read {n} durations." or "Studio read 1 duration." When files fail, it also says "{m} files did not load." or "1 file did not load."

84. Studio rounds the duration down to whole seconds, as for new audio in the editor. The UI gives seconds to the core. The core writes `itunes:duration`. See [ADR 0065](0065-the-core-applies-each-feed-rule.md) item 3.

85. Studio reads durations only after the user selects **Read the Durations**. The button is disabled during the read.

### The Check Route

86. `pageTabs` in `crates/api/ui/shell.js` gives no tab for the page `check`. That route opens the first tab with the sheet "Feed Check" open. `FeedCheckSheet` in `crates/api/ui/editor.js` gives the body of the sheet. `releaseChecklist` in `crates/api/ui/feedcheck.js` always gives the data for all six rows.

### Podcast Episode Files

87. The check reads the status of a podcast episode file. It skips the enclosure size check. It also skips the check for the same file at its HTTP and HTTPS addresses. A missing file can give `missing_file`. In phase 1, the episode has no file picker or **Choose a File…** button. See Open Points.

### References In Code

88. Keep references to archived ADRs of this area in code comments, test names and failure messages in `crates/`. The item maps resolve these references. A subsequent task changes them to the applicable items of this ADR.

## Rejected Options

- Run only the local check. "No problem" would miss unread addresses and copies on Music Index.
- Put **Check Again** on the row and wait for the user to start the reads. The page must give the result of the full check without a press.

## Open Points

- In the AppImage, repair a real feed from "Feed Check". Confirm that Review shows the repair and the write puts it on a real file host. The local release build check passed. [Local human test findings](../reviews/2026-11-11-local-human-test-findings.md)
- In the AppImage, check what Music Index holds for a real feed. For a copy that pays other people, confirm that **Copy the Report** puts the report on the clipboard. The earlier check found no such copy on an operator feed. [Human check walk, step 6](../reviews/2026-11-14-human-check-walk.md) and [rc.22 findings, step 11](../reviews/2026-11-13-rc22-human-test-findings.md)
- The operator can change the recommended display of the release list after a delete. [UI finding 229, task 279](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files)
- Check the phase 1 limit on the picker and **Choose a File…** for a missing podcast episode file. See [ADR 0372](0372-artwork-and-file-fields.md) item 20 and its open points. [UI finding 229, task 351](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files)

## How This Decision Is Checked

Existing tests

- `crates/core/src/feed_check.rs` checks URL spelling, refused links, finding kinds, release-only findings and the absence of a finding for a split sum other than 100.
- `crates/core/src/feed_reads.rs` checks the move chain, HTTP and HTTPS file comparisons, failed reads, index requests and responses, and missing-file status.
- `crates/core/tests/feed_check_repair.rs` checks the self-link GUID requirement, size repair and recipient type repair. It checks GUID repairs in channel and podroll links and verifies that the target draft stays the same. It verifies that a stale revision or incorrect proof leaves the draft unchanged. `crates/core/tests/corpus.rs` checks that the check preserves source bytes. `crates/core/tests/placeholder_guid.rs` checks the exact self link on a new feed.
- `crates/core/src/medium_problem.rs` checks medium problem detection and source lines. `crates/core/tests/pipeline.rs` checks draft repairs for all four conditions.
- `crates/api/src/tests/feed_check.rs` checks local and network findings, reuse of read facts, read-only page findings and Warning for a missing file. `crates/api/src/tests.rs` checks the medium repair route and correction of old GUID links during a Catalog change.
- `crates/api/ui-tests/feedcheck.test.mjs` checks the page-open hook, row states, narrow lines, release list, finding order and actions, unread addresses, sheet messages and grouped durations. The hook test supplies a second saved model for the same feed ID. It verifies that the hook sends no second request to `/reads`. It also returns to the first feed ID and verifies that the hook sends no new read request.
- In `crates/api/ui-tests/`, `shell.test.mjs` checks tabs, the medium problem view and candidate causes. `words.test.mjs` checks that `app.js` contains the text "Artist or label page (publisher)". `new-release-flow.test.mjs` checks when "Add tracks" opens. `recipients.test.mjs` checks the type correction. `outsidecheck.test.mjs` checks write notice states, actions, and suppression of polling for hidden feeds.

Visual checks with `tools/drive-ui.mjs`

- At 1280 px and 390 px, examine the row and release list in each condition in item 70. Verify the heights in items 71 and 79. At 390 px, open and close the release list and examine all six rows. At 761 px and 1280 px, examine the wide form.
- Examine the artist page with no problem in Dark and Light at 390 px and 1280 px. At 1280 px it shows "Feed check · No problem" without **Show**. At 390 px it uses item 69. At 390 px also examine the artist row with a finding and during the read.
- Check the fit of "Feed Check" and both sheets in item 76 at 390 px and 761 px. Examine the `missing_file` row and its action.
- Run `$edges()` on each changed page. Run `$load()` on a release and an artist page. At narrow width, check the buttons from the keyboard.
- Examine the **Read the Durations** row at 1280 px and 390 px. Check the sheet fit at 390 px and 761 px.

The AppImage checks that require a person are in Open Points. See the [operator human checks](../runbooks/operator-human-checks.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0316 | 1: 18, 24, 72. 2: 70. 3: 70, 73, 74. 4: 71. 5: 34, 72. 6: 51, 69, 70. |
| ADR 0326 | Items 1 to 85 keep their numbers. Consequences: 7, 11, 80, 86, 88. |
