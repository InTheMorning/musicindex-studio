# ADR 0369: Review And Write

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0007](../archive/adr/0007-draft-diff-write-and-announce.md), Draft, Diff, Write And Announce.
- Supersedes: [ADR 0114](../archive/adr/0114-the-review-shows-the-changes-in-words-and-marks-the-changed-part-of-a-line.md), Field And XML Views Of Review.
- Supersedes: [ADR 0217](../archive/adr/0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md), Write Results, Payment Types And Merge Undo.
- Supersedes: [ADR 0222](../archive/adr/0222-errors-give-a-step-terms-get-a-hint-and-the-first-run-has-two-stages.md), Error Steps, Term Hints And First Run.
- Supersedes: [ADR 0234](../archive/adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md), First Writes And One-Sided Links.
- Supersedes: [ADR 0245](../archive/adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md), Address Repairs And People Values.
- Supersedes: [ADR 0246](../archive/adr/0246-a-link-with-no-medium-equal-changes-in-review-and-the-people-button.md), Links With No Medium And Equal Changes.
- Supersedes: [ADR 0251](../archive/adr/0251-review-writes-the-two-sides-of-a-changed-link.md), Writes Of Linked Feeds.
- Supersedes: [ADR 0271](../archive/adr/0271-a-page-link-in-review.md), Page Links In Review.
- Supersedes: [ADR 0285](../archive/adr/0285-a-release-that-was-never-written-is-discarded.md), Discard Of A Feed Before Its First Write.

## Context

Studio holds feed edits in a draft. Review shows the effect of a write before the user approves it. A write can include a release and the pages that link to it. Studio checks the draft, the file host and the links. The result tells the user what Studio wrote and if listeners can play it.

## Decision

### Draft, Approval And Write

1. The user edits a draft. A draft changes no hosted file. Review shows the diff between the live file used as the base and the draft before the user approves the write.
2. Each host write uses `pipeline::write_draft` and the current approved diff ID. A different diff needs new approval. A feed grant is the exception to user review. See [ADR 0365](0365-file-host-connectors.md) items 16 and 17 and [ADR 0364](0364-connected-apps-and-grants.md) items 47 and 48.
3. A version conflict stops the write and shows the conflict. A read moves a draft with no edits to the bytes and version of the file that Studio read. A draft with edits keeps its base on an ordinary read.

    A draft has no edits when it has a base version and its bytes equal the base bytes. It has no host operation, feed move, draft file or pending audio replacement. Approval of a feed grant does not change the draft. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 39 and [ADR 0364](0364-connected-apps-and-grants.md) item 25.

    At startup, Studio automatically merges eligible changes when there is no conflict. Equal changes to the same field cause no conflict. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 31 to 45 for the merge and the conflict.
4. Studio keeps an immutable snapshot of the live file before replacement. The user can make a draft from a snapshot and approve its diff. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 45 for retention and [ADR 0376](0376-shell-navigation-and-page-fit.md) item 35 for **Versions**. For a `manual` file host, the version check and snapshot occur before Studio supplies the approved feed file. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 13, 18 and 23.
5. After a write completes, Studio announces through Podcast Index with a podping. The announcement selection and queue follow [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 15 to 33. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 26 and 65 for manual and temporary hosts. For the feed page notice after a write, see [ADR 0388](0388-feed-check.md) item 25 and [ADR 0375](0375-undo-and-changed-fields.md) items 42 to 45. For a write to a public folder, see the accepted items 19 to 21 of [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md).

### Views Of The Diff

6. The core compares the typed models of the base and the draft. It groups changes by element, such as "Title", "Credits · HeyCitizen" or "Track 3". Each change gives the field and its old and new values. The UI displays the result in "What changes". The field label for the `href` of a credit is "Website". See [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) item 10 and [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 13 and 14.
7. A set of more than two changes of the same path with one old value and one new value gives a summary. For example, "6 credits get the Nostr key City Radio". Equal sets in one group share a closed fold, "Show the {n} entries" or "Show the {n} credits".

    The core gives the position of each entry in its list in `entry_index`. The fold counts entries by that position and lists the name of each entry once. Two entries with the same name count as two entries. Only changes with warnings also show their own rows above the fold.
8. A set of more than two changes of one type with different old values gives a summary and two example rows. A collapsed line contains the remaining rows. One group can show these rows and the shared fold for equal sets.
9. A changed link entry takes its name from the link title in the draft. With no link title, Studio uses the title of the named collection feed. When that feed has a draft, Studio uses the draft for the match and title. If those sources give no title, Studio uses `feedUrl`, then "Entry {k}", with k the entry position in the fold. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 12 for link matching.
10. A Nostr key change shows the profile name and short key when available. When the profile name does not contain the normal name, Review shows “The profile name is not "{name}". Check this key.” A key with no profile gives no warning. See [ADR 0103](../archive/adr/0103-one-person-collects-the-items-of-many-suggestions.md) item 18.
11. The core marks the changed XML lines that the field changes explain. The field view and its last row must cover every changed line. The last row uses the `uncovered` count in item 12. It shows "1 more change in the XML" or "N more changes in the XML".

    For one change, the text is "This list does not show it. Select the detailed view to see each changed line." For more than one change, it says "This list does not show them. Select the detailed view to see each changed line."
12. The diff route keeps `unified`. It gives the field groups in `fields` and the lines in `lines`. The value `uncovered` counts the runs of adjacent changed lines that no field change explains.

    The route identifies each line as the same, removed or added. Changed lines carry their parts and the changed marks. The core uses `similar` 3.2 with the `inline` feature and semantic cleanup to mark readable parts. A removed line of a pair precedes its added line.
13. Each feed in Review of one draft or a change set has a "View" segmented control. The segments are "Simplified" and "Detailed". "Simplified" starts selected, and the device remembers the last selection. The account has no setting for this selection. The segmented control follows [ADR 0157](0157-the-page-tabs-are-a-segmented-control.md) items 4 and 5.

    "Simplified" shows the field view and the last row for any unexplained changes. It shows no lines of the file.

    The hint below the control for "Simplified" is "What changes in words, with each time in your local time." The hint for "Detailed" is "The changed lines of the XML, as the file host gets them."
14. "Detailed" marks a removed line with `−` and an added line with `+`. Added parts use the add color. Removed parts use the remove color and a line through them. The view shows three lines of context on each side of a change. "Show 1 more line" or "Show N more lines" opens that run. **Show the Whole File** opens all runs and becomes **Show Only the Changes**.

    **Show the Whole File** is on the right of the view bar. At 760 px or less, the view removes only the indentation that the shown lines share.

    "Detailed" uses the XML colors of musicindex ADR 0108 R-CODE-1 to R-CODE-4. Each changed run is one mark with the text token. See [ADR 0374](0374-interface-components.md) item 4.
15. "Simplified" shows feed times in the browser's local time, with the date and seconds. For the row of an added or removed live item, see [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 43. "Detailed" shows the source text. A muted line below each changed line with a time gives "Local time:" and the local time. This works with a mouse and with touch. Neither view changes the file.
16. A change of the hide switch gives one row, "Hide from apps", with "Yes" or "No". Its row covers `itunes:block` and each `podcast:block` without an `id`. A block with an `id` keeps its own row. When the switch state stays the same, the changed tags keep their own rows. The tag labels are "itunes:block tag" and "podcast:block tags". See [ADR 0063](0063-one-switch-hides-a-feed-from-apps.md) items 3 to 5.
17. Payment changes in "Simplified" follow [ADR 0377](0377-recipients-wallets-and-splits.md) items 14 and 15. For a changed recipient, "Simplified" shows a short node address and the type words. A type change can read "Recipients · Type: Node Address → LNURL Address". "Detailed" keeps the full address.

    For `podcast_guid` and `feed_guid`, a string that starts with `pending-` is a placeholder. In "Simplified", a new placeholder shows "Set when the feed has a public address". An old placeholder shows "none". "Detailed" shows the XML.

### Review Of A Changed Link

18. For channel `podcast:remoteItem` links with no `medium`, including discovery and role changes, follow [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 6 and 12. The same rule applies in `linked_releases`, `publishers_linking`, `set_roles` and `roles` in `studio-core`.
19. Review of a page includes its linked releases. Review of a release includes its linked pages, including at the first write. Studio includes a feed only when its draft has a link change against its written copy. A missing written copy contains no link.

    An addition, removal or role change to that link qualifies. Edits that leave that link the same give no row. See [ADR 0384](0384-library-and-file-operations.md) item 103 for the first write.
20. Each linked row has "Also write {title}" selected and locked. The row shows the complete draft diff, including edits unrelated to the link, because the write uses that full draft. The text below the rows is "A link is written on its two feeds."
21. The note in each linked row identifies the link change.

    | Review of | Row | Added link | Removed link |
    | --- | --- | --- | --- |
    | Release | Artist page | "Adds the link to {release} on the artist page." | "Removes the link to {release} from the artist page." |
    | Release | Label or publisher page | "Adds the link to {release} on {page}." | "Removes the link to {release} from {page}." |
    | Page | Release | "Adds {page} as the artist or label of {release}." | "Removes {page} from the artist or label of {release}." |

22. One press of **Write to the File Host** writes the releases before their pages. In Review of a page, the release rows come before the page write. In Review of a release, the page rows follow the release write. Each feed uses its own diff, signed events and write. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 8 for the announcement choice. For manual uploads and folder writes, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 28 and the accepted items 19 to 21 of [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md).
23. A failed write stops the sequence. Review names the feed whose write failed. Earlier writes stay complete. See [ADR 0384](0384-library-and-file-operations.md) items 104 and 105.

    When the release write fails, Studio writes no linked page. When a page write fails, Review shows the error for that page. Its release stays written. Feed Check reports a resulting one-sided link under item 35.

    For `signer_refused`, Review names each feed already written, in write order. See [ADR 0365](0365-file-host-connectors.md) item 51 for the messages before and after a completed write.
24. The diff route, `GET /api/v1/feeds/{id}/diff`, returns `also_write`. Each entry has `id`, `title`, `side` (`page` or `release`), `artist`, `change` (`added` or `removed`), `refusal` and `via`. The draft's page refusal gives `no_artist_page`, `no_publisher_page` or `null`. The field `via` gives the release ID for an additional page or `null`.

    The UI uses `side` for the write order. It uses `artist` and `change` for the notes.

    The feed diff, each `also_write` entry and each change-set feed row give `index_warning`. Its value is `no_tracks_or_payment_split` for medium `music` with no item and no channel `podcast:value`. Live items do not count. Otherwise the value is `null`. See [ADR 0345](0345-catalog-and-overview.md) item 100 for the warning text and write permission.
25. In Review of a page, each linked release with a refusal gets a Stop panel above the changes. The panel disables **Write to the File Host** and shows "Link a page to {release} first." above it. A linked page row in Review of a release has no page refusal.

    | Refusal | Title | Explanation | Menu |
    | --- | --- | --- | --- |
    | `no_artist_page` | "{release} has no other artist page." | "A release needs an artist page." | "Artist page" |
    | `no_publisher_page` | "{release} has no other artist, label or publisher page." | "A release needs a page." | "Page" |

26. The Stop panel starts with "Select a page". It lists eligible collection pages, except the page under review. The last choice is "New artist page…". **Link and Continue** links the selected page to the release and reloads the diff.

    For a new artist page, it opens the form with an empty name. After creation, Studio links the new page to the release and reopens the original Review. **Keep the Release** restores the link to the page under review and reloads the diff.
27. In Review of a page, a different page with a changed link to a release row also gets a locked row. Its entry has `side` `page` and `via` set to that release's ID. Studio writes it after the release. Its note is "Adds the link to {B} on {C}." or "Removes the link to {B} from {C}.", with B the release and C the different page.
28. A linked feed can include a link to a third feed in its draft. Review of a release does not add a third feed for that link. A remaining one-sided link can get the finding in item 35. Feed Check has no finding for the opposite case, where only the page lists the release. The Inbox has its own rule for waiting links. See [ADR 0386](0386-the-inbox-and-link-requests.md) item 2.

### A Page Link Required Before Write

29. The page requirement and refusal titles follow [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) items 17 to 21. Review shows the refusal title, the explanation and the link control together. The refusal disables the write. The write line is above the footer.
30. The refusal panel uses these texts.

    | Refusal | Explanation | Menu label | Write line |
    | --- | --- | --- | --- |
    | No artist page | "Music Index lists each release under its artist." | "Artist page" | "Link an artist page first." |
    | No artist, label or publisher page | "Music Index lists each feed under its page." | "Page" | "Link a page first." |

31. The menu starts with "Select a page". It offers the same pages as "Link to an artist or label page" for the feed. For a release, it always shows the pages of **Artist**. Its last choice is "New artist page…".

    **Link and Continue** is disabled until the user selects a page or "New artist page…". It makes the same link as **Link to This Page**, or sets **Artist** on a release. Review reloads the diff. When the refusal clears, the write becomes available. See [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 2 and 19.
32. With "New artist page…" selected for a release, **Link and Continue** opens the artist page form with the release's `itunes:author` as the name.

    After creation, Studio links the release to the new artist page and opens Review of the release again. The panel of a release has no **Make an Artist Page…** button.

    For a playlist or a show feed with no eligible page, **Make an Artist Page…** replaces the menu. After creation, Studio links the feed to the artist page and reopens its Review. A playlist or show feed keeps "Linked artist and label pages" and **Link to This Page**. A release uses the fields of [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 1 to 8 and 20.
33. For a release with an artist-page refusal and a link with no role, the panel adds "The link to {title} has no role." below the explanation. The title comes from the linked collection feed, the link's `title` or its `feedUrl`, in that order. **Make It the Artist Link** goes above the menu. It sets only `rel="artist"` on the first link with no role in the draft. Review reloads the diff and clears this Stop when the refusal ends. See [ADR 0388](0388-feed-check.md) item 68 for the link condition.
34. A missing required page gives a Stop on a writable feed. The titles are "This release has no artist page." and "This feed has no artist, label or publisher page." See [ADR 0256](0256-a-release-starts-on-the-page-of-its-artist.md) item 22 for the exceptions to the write refusal.

    The finding says "Studio cannot write it before the link." A release with a link with no role also gets "The link to {title} has no role."

    A release shows `no_artist_page` only in its "Artist page" checklist row. The row has no detail lines. Its only action is **Make It the Artist Link** when a link has no role. Otherwise its action is **Link a Page**. Review shows the details before a write.

    Other feeds show their page finding in "Feed Check". A read-only feed gets a Notice with no action or write refusal line. See [ADR 0388](0388-feed-check.md) items 48, 51, 73 and 75. For the destination of **Link a Page**, see [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 18.

### A Release That Its Page Does Not List

35. A written release that names a collection page in `podcast:publisher` gets a finding when the written page omits the release. The finding is the Notice `unlisted_by_page`. The title is "{page} does not list this release." The reason is "Apps show the release below {page} only after a write of {page}."

    **Write {page}…** closes "Feed Check". Studio starts a page draft if necessary. It adds the remote item of the release only when the draft does not have it. The release stays unchanged. Studio then opens the page and its Review. See [ADR 0388](0388-feed-check.md) items 22, 73 and 75 for action availability.
36. The comparison uses the page's library copy from its last write or read. If a feed made in Studio has no library copy, Studio uses its last written bytes in the collection. A matching link in the page draft does not clear the finding. The release row's "⚠ {page} does not list it yet" follows [ADR 0345](0345-catalog-and-overview.md) item 73.

    The feed list gives `unlisted_by`. It contains the IDs of the collection pages that the written release names and that do not list it.
37. The feed list gives `author` from the release's draft `itunes:author`. With no draft value, it uses the written copy. Below an artist page, the release row shows "Artist: {name}" only when the nonempty artist name differs from the page title. Studio removes spaces at both ends of each name for this comparison. It preserves letter case.

### Address Repairs Before Write

38. Each Review checks every feed that it writes. The core gives one Stop finding `short_address` per repairable field. The title is "{place} has an address that is not full". The reason is "{address} has no https://. Studio cannot write it." The repair is **Add https://**. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 1 to 3 for the fields and address validation.
39. A repairable address has no scheme and has a dot in its host. The trimmed text with `https://` in front must form a valid web address. Examples are `www.doerfelverse.com` and `doerfelverse.com/artists`. A text with an internal space, `none` or an empty host gives no short-address repair.

    The core gives the model path in `field`. The UI shows only the place in words, with the element name or title. Examples include "Credit · The Doerfels · Information address" and "Track 3 · Neon Diner · Audio file".
40. **Add https://** puts `https://` before the trimmed text of the named draft field. The repair changes only that field and appears in Review.

    Review groups the findings at the top by feed and shows the place, old address and replacement. The title is "1 feed has addresses that are not full" or "{n} feeds have addresses that are not full". **Add https:// in 1 Feed** or **Add https:// in {n} Feeds** repairs all listed fields and reloads the diffs.

    While the panel shows, Review disables the write button. The line "Repair these addresses first." shows above the footer. Studio writes no feed in this Review.
41. An invalid address with no short-address repair stops the write. Review gives the place in words and **Open the {release word}**. The write refusal is HTTP 422 `bad_address`. Its message gives each place in words. Its `details.fields` can contain model paths. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 3 for the model path in the draft response.
42. The People save validates the picture and information addresses, including fields that the user did not edit. An address error stays at its field. The saved value stays. A person made from credits copies only valid web addresses. For normalization on leaving an address field, see [ADR 0378](0378-credits-and-nostr-keys.md) item 53. Review changes a short address only after the user selects its repair button.

### People Values Before Write

43. Before Review opens, Studio reads the local index of credits and payees and the drafts. This operation makes no network request. Review checks each person with a credit or payee in a feed in scope. The core uses the credit and payee rows from the drafts under review, then rolls back those index changes. It keeps findings for those feeds only, and excludes "Not your default address" findings. See [ADR 0332](0332-people.md) items 64 to 73.
44. The differences panel is below the address repairs. It is titled "1 feed differs from People" or "{n} feeds differ from People". It lists the findings by person. Each person has **Use the People Values in 1 Feed** or **Use the People Values in {n} Feeds**. The group names the person, so the button needs no name. A difference can be intentional, so this panel does not stop the write.
45. That button opens "Correct the Feeds: {name}" with only the feeds in scope and the start selections of [ADR 0332](0332-people.md) item 71. **Apply to the Drafts** is the primary button. The core applies the selected **Correct** operations directly to those drafts. It creates no second change set.

    Studio returns to the same Review and reloads its diffs. The corrected findings are absent. **Discard** removes the corrections and shows the findings again.
46. Studio puts People values in a draft only after the user selects a button. The "From People" proposals for empty fields follow [ADR 0378](0378-credits-and-nostr-keys.md) items 49 to 52 and [ADR 0375](0375-undo-and-changed-fields.md) items 25 to 32.

### The Result Of A Write

47. When a write from Review of one feed completes, Review stays open. The result replaces the diff, and the footer has only **Close**. The title is "Written". A check icon precedes "{title} is written to {host name}." The UI uses the feed from the write route and the name of the file host. A change-set write, a feed-file delete and a granted write use their own results.

    A folder write also opens the upload sheet. A write to the temporary area gives the upload step and **Check**. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 13 to 16 and 64.
48. A result with a public address shows "Public address", the address and the Copy button.

    With no public address, the warning is "Listeners cannot get it yet." A folder gives "This folder has no public address." Each other host gives "This file host gives no public address."

    **Put It Online…** opens File hosts and opens the edit form for that host.
49. Review can leave a page draft with a new link to write. The result then adds "{page title} also changed." below the first line. **Open {page title}** opens that page. When the write also wrote the page, the result omits this line.

### Discard And Collection Removal

50. The UI uses `draft_state` "new" to identify a feed that Studio has never written. Review and "Retire and remove" give **Discard the {Type}…** and omit **Delete from File Host…**. "Retire and remove" is the last section of feed Settings. "Feed facts" holds only facts.

    The type is "Release" for `music` and "Playlist" for `musicL`. A publisher feed uses its type label, for example "Artist", "Label" or "Publisher". A feed with medium `podcast`, in uppercase or lowercase letters, uses "Podcast". Each remaining type uses "Feed".

    The first completed write clears the "new" state. A written feed keeps **Remove from Collection** and its confirmation. An ordinary Review of its changed draft gives **Discard the Draft**. **Delete from File Host…** requires a file host, a written version, no completed deletion and no pending or active retirement.
51. The discard confirmation is "Discard “{title}”?" with "Studio has not written this {type}. Nothing on the file host changes." The destructive button is **Discard the {Type}**. It removes the feed from the collection and closes Review when open. The removal status and **Undo** follow [ADR 0375](0375-undo-and-changed-fields.md) items 12 to 19. For hosted-file deletion, see [ADR 0299](0299-feed-moves-and-retirement.md) items 95 and 115.

    The title for a failed draft discard is "Studio could not discard the draft."
52. Collection removal clears a release's remote item from a page draft if the written page does not list the release. This applies to written and unwritten releases. Studio keeps a link that the written copy contains because changing it requires a page write. If only the build date differs after the cleanup, Studio removes the page draft.

    When removal has an undo record, **Undo** restores the release and the affected drafts. A removal with pending files or pending host operations has no undo record.
53. When **Move This Release…** adds no host operation or feed move, it sets the target media host and clears `files_connector_kept`. With no move in the draft, there is no move to undo. A move that adds an operation keeps the former host under [ADR 0261](0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) items 20 and 21. The migration clears a kept media host when the feed has no draft operation and no draft feed move.

### Errors And Help

54. An action error gives the true cause and a step the user can take at that place. The notice uses the action title when the caller supplies it. Otherwise it uses the title of the error code. An unknown code has the title "Studio could not finish this."

    | Action | Title |
    | --- | --- |
    | Write a release | "Studio could not write the release." |
    | Write a publisher page | "Studio could not write the page." |
    | Save a draft change | "Studio could not save the change." |
    | Connect a file host | "Studio could not connect the file host." |
    | Add a feed by address | "Studio could not add the feed." |
    | Set up the library | "Studio could not set up the library." |

    `ERROR_STEPS` in `crates/api/ui/errors.js` gives the steps. Add a step to the table for each new error code. For `bad_address`, `role_taken`, `no_index_match` and `folder_move_failed`, use the error message as the step when available. When the code has no step, show "Try again. If the error stays, restart Studio." A field error stays at its field. See musicindex ADR 0085 R-MSG-1 items 2 to 4 and [ADR 0362](0362-vault-and-keys.md) item 20.
55. **Try Again** uses the same action and input. The notice offers the button only when the caller supplies `onRetry` and `retryHelps` permits another attempt. The status must be 0 or 500 or more. An error code that requires user action first prevents another attempt.

    The notice puts distinct raw text in the closed fold "Details" below the step. It omits the fold when raw text is absent or equals the step.
56. A failed import row shows **Remove** first and **Try Again** next. **Try Again** sends the same file with the same options. Its accessible name is "Try again: {file name}".

    A failed list load shows "Studio could not load {the list}." and **Try Again** in the list area. The empty message is for a load that succeeds with no result. The list names are "the wallets", "the suggestions", "the snapshots", "the moves", "the feeds of this folder" and "the members". See [ADR 0374](0374-interface-components.md) item 14 for button order.

    "The suggestions" covers More suggestions, profile address suggestions and page suggestions for a person. The internal `loadRecipients` operation in `values.js` returns an empty list after a failure. The editor then makes no lookup.
57. A feed-standard term keeps its name and gets a hint where a new artist first sees it. The hint explains what the item does in at most two sentences. It uses the hint line of `Field` or the same style below a control or fold. The hint for "Send a podping" ends at the right edge with its check box.

    | Place | Hint |
    | --- | --- |
    | Release artist field | "The artist name that podcast apps show." |
    | "Name" of a publisher feed | "The name that podcast apps show for this page." |
    | "Send a podping" | "Tells podcast apps that the feed changed, so that they show the change in minutes." |
    | **Payments** | "Podcast apps send the payments of listeners to the recipients on this tab." |
    | "Split" in "Shares" | See [ADR 0377](0377-recipients-wallets-and-splits.md) item 9. |
    | "Payees with no person" | "Wallets in your payments that no person in People has." |
58. On the musician path, **Make the Page** reads **Making the Page…** while Studio makes the page. See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) items 4 to 16 for the start sheet and steps after it.

    The library result shows only positive counts for "Release folders", "Feed files" and "Files moved". When each count is zero, it says "The folder has no releases yet."
59. A form with the "Type" select menu shows a panel below it. The panel changes with the selection. It gives an icon, an explanation, an example and where to find the address.

    | Type | Icon | Explanation | Example | Where to find it |
    | --- | --- | --- | --- | --- |
    | "LNURL Address" | `at-sign` | "Looks like an email address. Most wallet apps give you one. Some apps call it a Lightning address." | `name@getalby.com` | "In your wallet app, under Receive." |
    | "Node Address" | `zap` | "A code of 66 letters and numbers. You have one when you run a Lightning node, or when a node service gives you one." | `031ce2f1…1d9dc0d5` | "In the settings of your node." |

60. "LNURL Address" is first in the menu and is the default in "Add a Recipient". A recipient already in the feed keeps its type. For the initial types of the change-set sheets, see [ADR 0377](0377-recipients-wallets-and-splits.md) items 54 and 55.

    The form refuses an address that does not match the selected type. The field gives the reason. The address fields and type correction follow [ADR 0388](0388-feed-check.md) items 53 and 54. The menu and line terms follow [ADR 0332](0332-people.md) items 82 and 83.
61. The "Person to merge" sheet, its credit-use facts and its undo follow [ADR 0332](0332-people.md) items 31, 32 and 52. A schema migration adds the collection table `person_merge_undo` for the undo data of the last merge.

### Change-set Review

62. For the signer controls in Review of one feed or a change set, see [ADR 0365](0365-file-host-connectors.md) item 44. It gives the event count, the loading state, the different-key state and the case with no event to sign.
63. A page with its own changed draft keeps its draft status and **Review** when the open change set does not write it. Otherwise the top bar shows the count and **Review** for the open change set. Overview shows the count and **Review** while the change set is open. See [ADR 0345](0345-catalog-and-overview.md) item 96.
64. The operation title for a Catalog change set is "Changes in the Catalog". Its Review groups follow [ADR 0345](0345-catalog-and-overview.md) item 97.
65. When an add or removal of a recipient needs shares to be recalculated, a value block can give a "Not changed" cause. If the other recipients include a non-fee recipient and their non-fee splits total zero, the cause is `splits_zero`. Its text is "Each split of the value block is 0." If there are no other non-fee recipients, the cause is `only_fees`. Its text is "Each split of the value block is a fee." See [ADR 0377](0377-recipients-wallets-and-splits.md) item 67.

## Rejected Options

- Write on each save. An error can reach listeners before review.
- Announce only by manual action. An index can keep old data when the user forgets to announce.
- Show YAML. A conversion can hide changes in the XML bytes.
- Show two XML columns. Two columns do not fit a phone.
- Use only a structural diff of the XML tree. The field view and intraline marks already show the meaning and the exact changes.
- Show only the field view. The user also needs to examine the XML diff.
- Show only the count of equal edits. The fold lets the user see which entries change.
- Accept every channel link with no `medium` as a release link. It can name another type of feed.
- Make a linked write optional. The link can go out on one side.
- Lock a linked row only when the link is its only edit. The full draft is the unit of approval and write.
- Include each linked draft. An unrelated edit on a page could go out with a release.
- Offer a linked write only from the page side. A link made from the release would still need a second Review.
- Replace a page-link Stop with a warning. The release needs the required page before the write.
- Repair short addresses at write time. The user must see the repair in the diff.
- Write the other feeds while a short address remains. The Stop applies to the full Review.
- Replace People values automatically. A People difference can be intentional.
- Remove links from page drafts when their written files still list the removed release. The user did not ask to publish a link removal.
- Show **Delete from File Host…** before a first write. The action has no file to delete.
- Show raw error text as the instruction. The user needs a step that addresses the cause.
- Let a failed load show an empty list. The user needs to know the load failed.
- Put a popover on each term. A touch screen needs a large target.
- Replace the feed-standard terms. The terms must agree with the standard and the other apps.
- Infer the payment type from a single field. The user needs the explanation and fields for the selected type.

## Open Points

- A person page does not offer **Correct the Feeds** immediately after a save of a new value. A decision in [ADR 0332](0332-people.md) would be necessary.
- A retention limit needs a decision if the collection database becomes too large. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 45 and its open points.
- Check the focus ring of the Review segments with a keyboard. Check the result panel with "{page title} also changed." after a real write. The task 175 walk could not write "Loose Single".

## How This Decision Is Checked

- Run `tools/gate.sh` before each code commit. See [ADR 0387](0387-process-packages-and-releases.md) item 61.

- `crates/core/tests/pipeline.rs` checks approval, conflicts, snapshot creation and rollback through a draft. It checks a new read with and without draft edits. It checks matching by the draft GUID and use of the collection title when a link has no title or loses its title.

- `crates/core/src/review.rs` checks field groups, XML coverage, intraline marks and list positions in the serialized field changes. `crates/core/tests/publisher.rs` checks links with no medium.

- `crates/api/src/tests.rs` checks changed links, the linked release refusal, the replacement page row and `index_warning`. It checks one-sided link findings, `unlisted_by`, the written `author` and cleanup with undo. It checks a move that adds no operation and restoration of the media host after discard of a later move. It also checks short-address repairs and People corrections. `crates/core/src/collection.rs` checks the kept media host migration.

- `crates/core/src/feed/links.rs` checks which short addresses permit repair. `crates/core/tests/feed_check_repair.rs` checks the Stop and the repair of one field. `crates/core/src/feed_check.rs` checks the reason for a publisher link with no role. `crates/core/src/people.rs` checks a refused save, the previous address, the feeds in scope and exclusion of neutral findings. It also checks merge undo and its invalidation under [ADR 0332](0332-people.md) item 52.

- `crates/api/ui-tests/review.test.mjs` checks diff rows, context, local times, indentation and equal sets. It also checks key warnings, payment rows and the placeholder GUID. `writeresult.test.mjs` checks result text, locked rows, order, write failures and discard labels. `confirms.test.mjs` checks the discard confirmation. `feedcheck.test.mjs` checks page refusals, findings, address repairs and the People panels. `shell.test.mjs` checks the warning line for a missing link.

- `feeddelete.test.mjs` examines the source condition for **Delete from File Host…**. `recipients.test.mjs` checks the type sequence, address formats and split causes. It examines the source for the panel texts and the initial recipient type. `people.test.mjs` checks the credit title, role and feed count. It checks that `mergeLinks(null)` gives an empty list.

- `crates/api/ui-tests/errors.test.mjs` checks error steps and retry conditions. It examines the UI source for the closed "Details" fold, the import button sequence and the error notices of eight list loads. `hints.test.mjs` checks the hint texts. `welcome.test.mjs` checks the start steps and library counts.

- Examine Simplified and Detailed at 1100 px and 390 px in both themes. Use touch at 390 px. Check context folds, complete XML, local times and the key warning. Check that `$edges()`, `$overflow()` and `$fieldText()` give no finding.

- At 1280 px and 390 px in both themes, check that the two segments, hint and button fit. Check that one click changes the view. Examine the XML colors and changed marks. With a keyboard, check the focus ring and arrow keys for the segmented control.

- At 1280 px and 390 px, check the status and both local times of an added live show. Check that the full text wraps. Check for one "Hide from apps" row with "No → Yes" and no unexplained change. Check both tag lines in "Detailed". In "Payments", check the row for the first recipient of "Loose Single". For a new release without a public address, check "Podcast GUID" for "Set when the feed has a public address".

- At 1280 px and 390 px, examine the refusal before selection, after selection and after **Link and Continue**. Examine the page refusal with **Make It the Artist Link** before and after the repair.

- At 1100 px and 390 px, examine the first write and an existing link in Review from both sides. Check the locked rows and the linked release's Stop panel. Check that **Keep the Release** removes the Stop panel and the linked row. Resolve the refusal with another page and examine the additional page row and the three-feed write. Check "New artist page…" with no other eligible page. Make the page and check its locked row in the original Review.

- At 1100 px and 390 px, examine the change-set Review before and after the signer connects. Before connection, check **Connect a Signer** and the disabled **Write** button. After connection, check that **Connect a Signer** disappears and **Write** becomes available. Check that a change set with no event to sign has no signer row.

- At 1100 px and 390 px, examine a one-sided finding and its release row. Check a row with a different artist. Check discard in "Retire and remove" and in Review. Examine the write result with a public address and with each no-address warning.

- With the tutorial data, check the address Stop for "Bloodshot Lies - The Album". Check that the write button is disabled. Select **Add https:// in 1 Feed**. Check that the panel closes and the write button works.

- Give The Doerfels the information address `https://www.doerfelverse.com/`. Check the People differences panel.

- After **Move 3 Artists**, check the relation `artist` for each release of Elijah Lied. For The Doerfels, check the summary and closed fold "Show the 18 entries". Open the fold and check the release titles. Check that no "Medium" row repeats.

- At 1280 px and 390 px, examine an error notice with its step, **Try Again** and the closed "Details" fold. Open the fold. Check a failed import, a failed list load and the hints. Examine steps 1 and 2 of the start sheet and the library result.

- At 1280 px and 390 px, examine the two payment types. Check the merge sheet before and after selection and the notice with **Undo**.

- On the server, write a new release from its artist page. Read the link in the written files. Change a title with an apostrophe and check the changed words in Review. On the desktop, add an existing release to a page. Read both files after the single Review write. See [Operator human checks](../runbooks/operator-human-checks.md), older steps A3 and B1, and [the desktop check walk](../reviews/2026-11-23-desktop-check-walk.md).

- Correct the Nostr key of a person. Before the write, check the key, profile name and warning in "What changes".

- Open a relay-host change set with no signer connected. Select **Connect a Signer**. Check that **Write** becomes available and writes the feeds. Profile the slow Review scroll in WebKitGTK on the operator's computer. The runbook also gives the open checks for the read-only Elijah Lied release, iPhone discard and the first write of both label-path pages. See [Operator human checks](../runbooks/operator-human-checks.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0007 | 1: 1. 2: 1, 2. 3: 2, 3, 4. 4: 4. 5: 5. 6: 3. Invariants: 2, 4. Consequences: 4, 5 and Open Points. |
| ADR 0114 | 1: 6. 2: 7, 8. 3: 10. 4: 11. 5: 11. 6: 12. 7: 12. 8: 13. 9: 6, 13. 10: 14. 11: 14. 12: 14. 13: 13. 14: 15. 15: 15. Consequences: 6, 11 to 14. |
| ADR 0217 | 1: 47. 2: 47, 49. 3: 48. 4: 48. 5: 5, 47. 6: 47. 7: 59, 60. 8: 59. 9: 60. 10: 60. 11: 60. 12: 61. 13: 61. 14: 61. 15: 61. 16: 61. 17: 61. |
| ADR 0222 | 1: 54, 55. 2: 55. 3: 55. 4: 56. 5: 56. 6: 57. 7: 57. 8: 58. 9: 58. 10: 58. |
| ADR 0234 | 1: 50, 51. 2: 51. 3: 19, 20, 22. 4: 23. 5: 35. 6: 35. 7: 36. 8: 36. 9: 37. 10: 37. 11: 52. 12: 53. 13: 53. |
| ADR 0245 | 1: 38. 2: 39. 3: 39. 4: 40. 5: 38. 6: 40. 7: 40. 8: 41. 9: 42. 10: 43. 11: 44. 12: 45. 13: 44. 14: 42, 46. Consequences: 43 to 46 and Open Points. |
| ADR 0246 | 1: 18. 2: 18. 3: 18. 4: 7, 10. 5: 9. 6: 8. 7: 44. |
| ADR 0251 | 1: 19. 2: 19, 36. 3: 19. 4: 20. 5: 21. 6: 20. 7: 22. 8: 23. 9: 24. 10: 25, 26. 11: 25. 12: 27. 13: 31, 32. Consequences: 20, 22, 28, 35. |
| ADR 0271 | 1: 29, 31, 33. 2: 30. 3: 31. 4: 31. 5: 29, 30. 6: 32. 7: 49. 8: 33, 34. 9: 32. Consequences: 19, 22, 32, 49. |
| ADR 0285 | 1: 50. 2: 50. 3: 50. 4: 51. 5: 51. 6: 50. 7: 50. |
