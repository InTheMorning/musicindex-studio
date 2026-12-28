# ADR 0379: The Page Of A Person

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0108](../archive/adr/0108-people-data-at-rest-stays-plain.md), People Data At Rest Stays Plain.
- Supersedes: [ADR 0113](../archive/adr/0113-the-page-of-a-person-suggests-a-picture-and-an-information-address.md), The Page Of A Person Suggests A Picture And An Information Address.
- Supersedes: [ADR 0116](../archive/adr/0116-the-page-of-a-person-has-save-and-discard.md), The Page Of A Person Has Save And Discard.
- Supersedes: [ADR 0117](../archive/adr/0117-the-page-of-a-person-finds-values-on-musicindex.md), The Page Of A Person Finds Values On musicindex.
- Supersedes: [ADR 0118](../archive/adr/0118-member-of-offers-a-credit-on-the-artist-feed.md), "Member Of" Offers A Credit On The Artist Feed.
- Supersedes: [ADR 0132](../archive/adr/0132-a-person-can-be-part-of-many-artists-and-labels.md), A Person Can Be Part Of Many Artists And Labels.
- Supersedes: [ADR 0139](../archive/adr/0139-the-default-address-is-on-its-row.md), The Default Address Is On Its Row.
- Supersedes: [ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md), A Credit Name Shows Where It Is Used.
- Supersedes: [ADR 0141](../archive/adr/0141-the-form-of-add-a-wallet-comes-first.md), The Form Of Add a Wallet Comes First.
- Supersedes: [ADR 0143](../archive/adr/0143-a-feed-row-names-the-tracks-of-a-person.md), A Feed Row Names The Tracks Of A Person.
- Supersedes: [ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md), Page Links, Existing Values, Edits And Feed Credits.
- Supersedes: [ADR 0159](../archive/adr/0159-a-person-can-link-to-a-page-on-music-index.md), A Person Can Link To A Page On Music Index.
- Supersedes: [ADR 0163](../archive/adr/0163-one-sheet-finds-and-links-a-page-on-music-index.md), One Sheet Finds And Links A Page On Music Index.
- Supersedes: [ADR 0170](../archive/adr/0170-update-people-from-their-linked-pages.md), Update People From Their Linked Pages.
- Supersedes: [ADR 0192](../archive/adr/0192-add-a-person-has-the-layout-of-the-other-pickers.md), Add A Person Has The Layout Of The Other Pickers.
- Supersedes: [ADR 0194](../archive/adr/0194-the-nickname-saves-at-once-and-the-update-sheet-selects-each-value.md), The Nickname Saves At Once, And The Update Sheet Selects Each Value.
- Supersedes: [ADR 0196](../archive/adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md), A Person Keeps A List Of Pictures And Websites, With A Default.
- Supersedes: [ADR 0199](../archive/adr/0199-a-linked-page-row-names-its-host-and-add-a-person-keeps-the-source-of-its-values.md), A Linked Page Row Names Its Host, And Add A Person Keeps The Source Of Its Values.
- Supersedes: [ADR 0272](../archive/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md), Add To A Person, Write The Key, And Start With What Studio Found.
- Supersedes: [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md), Profile, Page Links, Roles, Key Search And Feed Correction.

## Context

People keeps the names, credits, keys, wallets and page links that a user associates with a person. The page of a person lets the user keep profile values, link pages and see where feeds credit or pay the person. Studio can find values in the collection, on Music Index and in Nostr profiles. The user can save local data, or start a separate review of changes to feeds.

## Decision

### Storage And Page Layout

1. The collection keeps People data in SQLite without encryption. A server operator can read these data, with the links between identities that the user made. People, its pickers and its suggestions remain available while the vault is locked. See [ADR 0385](0385-collections-and-account-transfer.md) items 4 and 6 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 50.
2. People holds no secrets. The ADR for a new field of a person must state that the field holds no secret.
3. On a server, the People page shows "The operator of this server can read the people that you keep." The desktop omits this text. The [server runbook](../runbooks/studio-server.md) tells the operator that collections and their backups hold personal data about people who do not use Studio.
4. Account deletion removes the People data with the user folder. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 11.
5. Examine plain storage again before the server permits sign-up without an invite code or People adds data that the feeds do not give. A note or an email address is an example. Record the result in a new ADR. A read-only link keeps a public feed GUID and title. These values hold no secret and stay plain at rest. The server notice also stays.
6. The head stays above the tabs. **Profile** starts with "Profile", with "Pictures", "Websites" and "Nostr keys" in that order. The row "Check your feeds" follows, then "Linked artist and label pages". **Profile** has no "Credits" or "Payment addresses" navigation row. **Credits** and **Payment** keep their own sections. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 93 to 95 and [ADR 0332](0332-people.md) items 44 to 48 and 63.
7. On People, "Suggestions from your feeds", "People" and "Payees with no person" are folds with counts. "People" starts open. Each other fold starts open when it has fewer than 6 rows. During a visit, the page keeps each fold open or closed as the user sets it. A search keeps each fold that it filters open.

### Save, Discard And Nickname

8. The "Name" field, "Usual role" and its group, picture and website lists and defaults, payment default, linked pages and lookup fills are pending changes. Each added or removed link counts as one change.

   Removal of a default picture or website counts as one change. **Save** sends the changed list and its default. **Make Default** also counts as one change on its own. The pending model has no Preact or browser state. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 10.
9. The toolbar stays in view at all scroll positions and widths. It uses the draft toolbar markup and position. It shows "No changes", "1 change not saved" or "N changes not saved", then **Discard** (normal) and **Save** (primary). With no pending change, Studio disables these buttons. A feed uses **Review** as its primary button.
10. A pending control has a mark at its start edge. Its Undo button restores the saved value without a request. Fields have no "Saved" status or hint "Studio saves each field when you leave it."

    A list with a removed entry shows its change count at its heading. It shows the count also when the list becomes empty. This heading has no field Undo button. See [ADR 0375](0375-undo-and-changed-fields.md) items 38 to 40.
11. **Save** sends all pending changes in one request to `POST /people/{id}/save`. The core applies them in one transaction. If the transaction fails, Studio keeps the saved values and shows the error in the status. Success gives "No changes". **Save** changes no feed and keeps one current version of a person. Routes that save individual values stay for the sheets.
12. **Discard** restores the saved values without a request. Pending changes stay across a tab change. They do not stay after the page closes.
13. Before the user leaves with pending changes, Studio opens "Leave without saving?" and names the pending changes. **Discard Changes** (destructive) is first. **Keep Editing** (normal) is last and gets the first focus. The texts are in `confirms.js`.

    With pending changes, a browser close or reload uses `beforeunload`. Studio does not call `confirm()` or open its own sheet then. See [ADR 0374](0374-interface-components.md) items 14 to 18 and musicindex ADR 0085 R-CONFIRM-1.
14. The "Add a Wallet", Nostr key, credit name and support link sheets save with their own confirmation. So do actions in "More from your feeds", "Check your feeds" and "Change your feeds", and **Merge with a Person** and **Delete Person**. These actions use the saved values. If pending changes exist, Studio opens "Leave without saving?" before it opens the sheet or starts the action.
15. **Change** in "Change the Nickname" saves only the nickname immediately. Other pending changes stay pending. The toolbar does not count the nickname. If the request fails, the sheet stays open and shows the error. See [ADR 0332](0332-people.md) items 45, 92 and 93.

### Pictures, Websites And Detail Suggestions

16. A person has a list of pictures and a list of websites. Each nonempty list has a default. The page, People and each other reader of a single picture or website use the default. A new credit takes the default as a start value.
17. The defaults stay in `people.img` and `people.href`. The table `person_values` keeps `person_id`, `kind` (`picture` or `website`), `value`, `position`, `created_at` and the source. A value is unique for one person and one kind.
18. A page source has the feed GUID, title and host of the feed address. A suggestion from a Nostr profile keeps the public `npub` in `PersonValue.profile`. It holds no secret. A value has a page source, a profile source or no source.

    A website from a credit uses its feed as the source. When **Make the Person** takes a picture from a selected credit, the picture keeps the source feed of that credit. See [ADR 0373](0373-editor-pages-and-fields.md) item 64.
19. A migration puts each nonempty `img` and `href` into `person_values` without a page source. Migration 55 adds `source_npub TEXT`. Earlier rows keep `NULL` in that column. The core keeps each default in its list. A save with a default address absent from its list adds that address without a page source.
20. Manual additions, linked page suggestions, Music Index fills, credit suggestions and **Add All Suggestions** add values to the lists. An existing default stays. In an empty list, the new value becomes the default. For selection of the first default from several credit websites, see [ADR 0373](0373-editor-pages-and-fields.md) items 60 to 64.
21. The groups "Pictures" and "Websites" show the address of each value. Each picture also has a small preview. A page source reads `From "{title}" on {host}`. A profile source reads `From the Nostr profile of {name}`, with the short key when the profile has no name. A value without a source reads `Added in Studio`.
22. Each row has **Remove**, **Edit**, then **Make Default** or the tag "Default" with its check icon. The tag uses the same column as **Make Default**, so each **Remove** stays in one column. **Add a Picture Address** and **Add a Website** open a field below their groups. **Edit** opens the same field with the saved value. See [ADR 0373](0373-editor-pages-and-fields.md) items 66 and 67 and [ADR 0378](0378-credits-and-nostr-keys.md) item 53.
23. While the default row stays in the list, only **Make Default** selects a different row. Removal of the default selects the first remaining row. Item 20 gives the rule for an empty list. These changes and edits to the lists are pending until **Save**.
24. A merge appends the other person's values to the kept person's lists and preserves the kept person's defaults. The People export gives `img` and `href` for the defaults and `pictures` and `websites` for the lists with their sources. See [ADR 0332](0332-people.md) items 31 and 34.
25. The core supplies detail suggestions through `GET /people/{id}/detail-suggestions`. The answer has `img` and `href`, each a list of `{ value, sources }`.
26. A `profile` source gives the key and the `picture` and `website` of the newest kind 0 for each key of the person. Studio uses the lookup relays, shell network policy and the profile lookup limit of 5 seconds. The requests run without a workspace lock. A relay that does not answer supplies no profile source. Other sources stay. See [ADR 0378](0378-credits-and-nostr-keys.md) item 28 and [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 65.
27. A `credit` source gives the indexed `img` and `href` of matching credits and names their feeds. A `member` source gives the image and `link` of a linked publisher feed and names that feed. The credit match follows [ADR 0332](0332-people.md) item 65.
28. Suggestions accept `http` and `https` addresses. Equal values join one suggestion with all their sources. Values already in the person's list are excluded. The order is profiles, then credits by feed count in descending order, then member feeds.
29. With no default, the suggestions show open under "Suggestions for the picture" or "Suggestions for the information address". With a default, one summary opens the same list. It reads, for example, "1 other picture in your feeds and profiles" or "2 other websites in your feeds and profiles". The words use the count and the kind of value.
30. Each suggestion shows the address and a line that names its sources. A picture row previews the `https` address. **Add** has the action role and the accessible name "Add {value}". It puts the value in the list as a pending change without an API request.

    **Correct N Feeds** offers to copy the value into existing credits. The write needs Review. Detail suggestions have no dismissal and offer no name or usual role. See [ADR 0372](0372-artwork-and-file-fields.md) for previews and [ADR 0332](0332-people.md) items 64 to 73 for corrections.

### Page Links And Collection Credits

31. A person can have zero or more links to publisher feeds in `person_members`. A link to a feed in the collection can offer to add a credit. A read-only link brings suggestions from an artist or label feed on Music Index. It keeps the feed GUID and title. It neither imports the feed nor changes Releases or the left panel. Studio writes nothing to that feed.
32. When the section `member` is empty, it shows only its add row. It has no heading, hint or empty line. With links, it shows "Linked artist and label pages", rows in name sequence and this hint.

    "Add the details of this person to your artist or label page. After Save, you can add a credit to each new feed. A read-only link shows the changes of a page on Music Index here. The links stay in Studio."
33. A collection link shows the type dot, title, first role and "In the credits of this feed", "Only in Studio" or "Not saved yet". Its **Remove** button removes the row from the page immediately. **Discard** restores it. The role and credit condition come from the core. **Remove** has the normal style.
34. A read-only row shows its title, "Read only" and a separate line "On {host}". **Remove** stages removal of the link. The UI matches the response of `GET /people/{id}/page-suggestions` by `feed_guid`. The core obtains the host from the feed address.

    Without a host, the line reads "Host not known". A missing page shows "Music Index does not know this page now". The host line applies only to read-only links.
35. The link picker lists unlinked publisher feeds in name order and excludes a first role of `hosting`. A feed without a role remains and shows only its title. An existing link to a hosting feed stays and can be removed. The picker on a new person keeps at most one link. The "Artist or label" menu of **Add to All Releases** lists all publisher feeds. See [ADR 0374](0374-interface-components.md) item 60 and [ADR 0332](0332-people.md) items 42 and 77.
36. The head shows linked collection feeds with their dots, links and roles. On the People list, the markers follow [ADR 0386](0386-the-inbox-and-link-requests.md) items 42 to 44. A release uses its separate fields. For the playlist and show feed section, see [ADR 0381](0381-the-start-and-the-add-pages.md) item 51.
37. A selection or removal is pending until **Save**. **Save** sends the complete list. The core replaces the lists in the save transaction and refuses a collection link to a feed that is not a publisher feed. The link itself changes no feed. One usual role belongs to the person. The user can choose a different role for each credit offer.
38. The People export gives the read-only link's feed GUID, title and time. A save preserves the time of a retained link. The full account archive includes the links with the collection. See [ADR 0332](0332-people.md) item 34 and [ADR 0385](0385-collections-and-account-transfer.md) items 28 to 30.
39. After a save adds a collection link, Studio offers to add a credit to a writable feed whose channel has no credit of the person. After a save removes a link, Studio offers to remove its channel credit when one exists.
40. The add sheet has the title "Add {name} to the Credits of {feed}?". Its note is "{name} is part of {feed} in Studio. The credits of the feed can also show it, so that apps and musicindex.org can find {name}." The "Role" menu uses the credit role list. It starts with the usual role and group of the person. "The credit" has one row with the name, role, group, picture, information address and Nostr key of the credit. See [ADR 0378](0378-credits-and-nostr-keys.md) items 14 to 19.
41. The add sheet gives the public-data note "The feed is public. The name, the picture and the information address go in it." With a key, the second sentence reads "The name, the picture, the information address and the Nostr key go in it." The remove sheet has the title "Remove {name} from the Credits of {feed}?". Its note reads "The feed then does not name {name}. Studio shows the review first."
42. Both sheets have **Not Now** (normal) and **Review in 1 Feed** (primary). **Not Now** keeps the saved link state and changes no feed. **Review in 1 Feed** makes a change set for one feed. An add writes one channel `podcast:person` with the chosen values and role group. A remove takes out each matching credit of the feed, also on its tracks and live shows.

    The write goes through `pipeline::write_draft` with the feed's approved diff ID. See [ADR 0369](0369-review-and-write.md) items 1 to 4. For adding a credit to releases, see [ADR 0332](0332-people.md) item 77.
43. Before it makes an add change set, the core links the credit name and key as [ADR 0378](0378-credits-and-nostr-keys.md) item 42 specifies. It retains a name this person already has. If a different person has that name, the core stops and makes no draft. Discard of the change set keeps the credit name.

    Removal uses the person's linked credit names and keys. A channel credit with only the same name can give a remove offer with no feed change. "More from your feeds" can offer that credit name.
44. The add operation is `credit_feed`. Review and "Changes to write" title it "Add to the Credits".
45. A save opens one credit sheet for each offer, with removals first. When two or more sheets open, each starts with its position, for example "1 of 2". Either button advances to the next sheet. If creation of the change set fails, the current sheet stays open.

    After the last sheet, one change set opens its review. Two or more open "Changes to write". With none, the page of the person stays.
46. A publisher feed has the section "People" when it has a person with a membership or a channel credit. The section `members` has the tier `details`. In `crates/api/ui/pages.js`, it follows `channel` and precedes `feed`. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 65 to 69.

    The core supplies the union of both groups through `GET /feeds/{id}/members`. Each row shows the person's picture, name, usual role and "In the credits of this feed" or "Only in Studio". It opens the page of the person.
47. The section note is "The people that are part of this {role word}. A person that is not in the credits is only in Studio." The role word is the lowercase feed label, or "feed" when it has no role. "Check your feeds" keeps its own rules.

### Find A Page And Fill Values

48. The add row **Link to Their Artist or Label Page** opens "Link {name} to a page". The head opens "Find a page for {name}" in the same sheet. With no linked page, **Find a Page for {name}** has the action role. For the head button text and position in each state, see [ADR 0375](0375-undo-and-changed-fields.md) item 49.
49. Both sheets put the open group "Pages with this name" before the other collection pages. A title matches the person's name, nickname or a credit name without regard to case or spaces at the ends. When no page matches, the group shows `No page has the name "{name}".` The closed fold "Other pages in your collection (N)" opens only on user selection. A UI model module compares the names of collection pages as a display aid. The core owns feed decisions.
50. Only a user selection makes a link. A selection in "Pages with this name" closes the sheet and stages the link and the page title as "Name". Selecting another collection page first opens "Link to a page with another name?".

    It shows `The person is "{name}".` and `The page is "{title} · {type}".` When the feed has no role, the page line has only the title. It then shows "Studio links the page and puts its title in the field Name." **Cancel** keeps the sheet open. **Link Anyway** stages the link and the title. An equal title makes no change to "Name". See musicindex ADR 0085 R-CONFIRM-1.
51. Below "Other pages in your collection (N)", **Find a Page for {name}** opens the search in the same sheet. The search field stays at the top, then the collection pages, then the results. A search sheet with a field list starts at its maximum height and keeps that height. Only the rows below the search field scroll.

    The field list floats at the field. When there is less space below, it opens above the field. This also applies to the credit and picker searches and **Find Tracks to Add**.
52. The search starts with the stored name of the person and runs when the search opens and after edits. Opening the person page alone sends no search request. Studio uses `GET /people/{id}/musicindex` and the Music Index client of the shell (`--musicindex`). The core searches `/v1/search?type=publisher&include=link_facts`. The request uses the search text without the person's other data. See [ADR 0374](0374-interface-components.md) items 38 to 50 for query fields, request errors and the empty message.
53. The core classifies search results. The sheet shows nonempty groups in level order and preserves index order in each level. The headings are "Confirmed", "Two-way links" and "Claims". "Two-way links" requires an empty `agreed_roles` and a `two_way_link_count` greater than zero. Without a name match in this group, the row has a hollow feed dot.

    Release counts include all release types. See musicindex ADR 0085 R-SCOPE-1 item 2 and R-WORD-9 item 5. Studio uses the subtypes of R-WORD-9 items 1 to 4 only when it has each release's track count. For the states, notes, dots, type lines and accessible descriptions, see [ADR 0386](0386-the-inbox-and-link-requests.md) items 36 to 39.
54. For "Two-way links", the name matches if a value of `confirmed_release_artists` equals the feed title or contains its whole words. The row's release artist also counts unless its source is `placeholder`. The Music Index `creditMatch` rule uses lowercase, reads `&` as "and" and reduces each run of other characters to one space. This is a display rule in the core. See musicindex ADR 0156 items 79 and 80.
55. A search row has the picture, title and type line. With details, it adds the feed host and its available values, for example "wavlake.com · a picture, a website and a wallet". The core reads details for at most 10 rows. A row without detail has no host and values line.
56. A Music Index result opens "From Music Index: {title}" before it makes a link. The sheet reads `GET /people/{id}/musicindex/{guid}`. It shows the type line and **Open on musicindex.org** at `https://musicindex.org/#feed={guid}`.
57. "Link" comes before "Fill". "Link this page" starts selected. Its line is "Read only. Subsequent changes of this page show on this person." or "Your page. The details of this person go to this page." An existing link shows "Already linked" and has no check box. A GUID in the collection makes a collection link. Each other GUID makes a read-only link.
58. The first row in "Fill" is "Name" with the feed title. Its line is "The title of the page". It starts selected when the title differs. The user can clear it, for example for a label page. A title equal to the name makes no change.
59. The "Picture" row takes `image_url` and shows a preview. The "Information address" row takes the `website` from `source_links` and shows "The link of the feed". Both accept only `http` or `https` addresses and start selected when the person's corresponding default is empty.
60. Each channel `payment_routes` entry of type `node` or `lnaddress` gives a "Wallet" row with its split. Studio checks a Lightning address with keysend and shows the result. Without a keysend scheme, Studio sends no keysend request and has no result. The user can select a wallet row only if it has a key and meets item 63. The row gives "Paid to:" and the recipient name, or "The feed gives no name for this recipient." Each wallet row shows "A feed can pay a band member, a collaborator or an app. Add this wallet only when this recipient is this person." See [ADR 0377](0377-recipients-wallets-and-splits.md) items 28, 29 and 38 to 46.
61. A wallet matches when the recipient name equals the person's official name, a credit name or the page title. The comparison ignores case, spaces and punctuation. Wallets that match show first. Others stay in the closed fold "N other recipients on {title}". They keep their labels and selection rules. A selected row in the fold counts in the primary button.
62. "Nostr key" takes the `nostr_npub` from `source_ids`. With no key, the row has no check box and reads "This feed gives no Nostr key. Use "Add a Nostr Key" to search the Nostr profiles." The profile search opens in its own sheet. The check boxes for wallet and Nostr key rows start clear.
63. A current row reads "Already the value of this person" or "Already a wallet of this person" and has no check box. A wallet or key of a different person names that person without a check box. A row already present retains its content in gray, with a check mark and an accent-tint status tag such as "Already in this list". The user cannot select a row for an existing value. This rule applies to the fill, the picker sheets and the check of a suggestion. Item 79 gives the rule for "In your feeds".
64. **Back** has the normal role and returns to the search. The primary button reads **Link and Fill N Fields** when the user selects a link and fields. It reads **Link** with only the link selected and **Fill N Fields** with only fields selected. One field gives **Link and Fill 1 Field** or **Fill 1 Field**. With no selection, the label function returns no text. The disabled button reads **Fill**.

    One UI function gives the primary button text. A second function gives the state of the link row. `pickLink` gives the patch of a link.

    The note reads "Studio puts the values in the fields and the page in the links. Select Save to keep them. Studio changes no feed."
65. The action puts each selected value in one pending patch. The patch includes the link only when the user selects "Link this page". A filled field shows "From Music Index: the {type word} feed {title}". Without a type word, the text is "From Music Index: the feed {title}". Pictures and websites follow the list and default rules. Wallets and keys also wait for **Save**.

    An unknown feed gives HTTP 404 `not_in_index` with "Music Index has no feed {guid}". If the lookup fails, Studio shows an error in the sheet and leaves the person as it was. Requests use the shell network policy and Music Index client time limit. A lookup imports no feed, saves no local data and changes no feed. Its values are public and add no field to a person.
66. Search result rows represent feeds, not the name-only rows of `/v1/artist-names`. A credit picker search can find a contributor only when Music Index returns a feed for that search.

### Suggestions From Linked Pages

67. When the page of a person opens, Studio reads each read-only link on Music Index and stores no result. Studio sends no individual page suggestion request before the page of the person opens. Item 71 gives the batch request. A request that gets no answer gives no suggestion and no error. Studio identifies a page missing from Music Index as item 34 specifies.
68. The picture, website, Nostr key and wallets of a linked page can be suggestions. Each suggestion appears at its field or group. The line of a picture or website starts with "New", for example "New picture from". The saved value says only "From". Studio excludes values that the person already has.

    Each suggestion button has the accessible name "Add {value}". For a wallet, the value is its address. Each picture or website suggestion shows the source line of item 21 and **Add**. Pictures and websites join their lists as pending changes. An existing default stays.

    **Add** for a Nostr key makes a pending change until **Save**. A wallet has **Add**, with the recipient name and page title, and uses "Add a Wallet".
69. The closed fold "N other recipients on TITLE" has each wallet that does not match under item 61. Its rows name their recipients and also have **Add**.
70. **Add All Suggestions** shows below the linked page rows when one or more values qualify. It stages new pictures, websites, keys and matching wallets until **Save**. Other recipients remain in the fold. A value already present has no hidden suggestion state and does not change.
71. People shows **Update from Linked Pages** when one or more people have a read-only page link. Only this button starts the batch requests to `GET /people/linked-page-changes`. The review sheet groups values below each person's name. Each picture, website, key and matching wallet gets its own initially selected check box.
72. Each picture shows a preview and address. A website or wallet shows its address. A key shows its value.

    The picture or website has its source line. One page can supply at most one picture and one website. When two pages give the same value, it shows once with the first page as source. Nothing already in the lists is offered again.
73. **Update** sends only selected values to `POST /people/linked-page-changes`. It is disabled when none are selected. A person with no selected value does not change. The update adds pictures and websites to their lists and preserves existing defaults. It changes no feed. With no new value, the sheet says "The linked pages have no new values for your people."

### Add A Person And Other Pickers

74. "Add a Person" uses the shared picker layout. The form has "Name", "Picture address" and "Website". A pending link shows the page title and a **Remove** button. Then "From Music Index" has **Fill From a Feed**, which opens "Fill this person from a feed". For the layout, fold counts, initial fold states and shared search, see [ADR 0374](0374-interface-components.md) items 26, 27, 30 to 32 and 37.
75. Selecting an artist or label feed from the search fills the title, picture and website and stages the link. It makes no person. The folds are "Your artist and label pages", then "Already in People". A selection from the first stages the link. **Open** in the second closes the sheet and opens the existing person. The match follows [ADR 0332](0332-people.md) item 91.

    The sheet omits the hint "Select a page to add the person with a link to it." It omits **Add "{name}" Without a Page**.
76. **Add the Person** is disabled with an empty name. The button is at the bottom. One request, `POST /people` with `links`, saves the person and the link in one transaction. The sheet "Add to a Person: {name}" saves a new person and the wallet in the same way. If the core refuses the link or the wallet, it adds no person, and the sheet shows the error. After a save, Studio opens the person. **Cancel** closes the sheet and makes nothing. A linked page's Nostr key and wallets are suggestions after creation, with other recipients in their fold.
77. When the pending link comes from a Music Index selection, `POST /people` includes `source` with `feed_guid`, `title` and `feed_url`. The flags `img_source` and `href_source` identify the unchanged page values separately. Removal of the link or replacement with a collection selection omits `source`. When Music Index has no feed address, `feed_url` is empty and the source has no host.

    The core makes a `ValueSource` and obtains the host with the same function as the page suggestions. A value that differs from the page keeps no page source. A body without `source` supplies no page source for either value. The stored fields are `source_guid`, `source_title` and `source_host`.
78. In "Check: {name}", the absence of people means the sheet opens as "A new person" with no "Person" menu. It shows "Name", "Link to an artist or label page", the items, **Make the Person** and **Hide This Suggestion**. When people exist, the menu starts on the matching person or "Select a person". The payee sheet "Add to a Person: {name}" follows the same start rule. See [ADR 0332](0332-people.md) items 38 to 42 and 96 to 97.
79. A result of "Find a Nostr profile" from the user's feeds is gray with the tag "In your feeds". It stays selectable so the user can use an unowned key. If a person holds the key, that person's name or picture fills a missing result value. The tag and pointer distinguish the selectable row from an unavailable row. See [ADR 0378](0378-credits-and-nostr-keys.md) items 33 to 35 for the shared picker.
80. On the page of a person, **Add a Nostr Key** starts "Find a Nostr profile" with the person's name and starts the search immediately. It has no list "Your people". Other entry points start with an empty field.
81. In "Add a Credit" and "Add a Credit Name", a selected feed offers its channel credits and the credits from its first 25 tracks below the feed row. It shows each name and role pair once. Selecting a credit fills its name, role, group, picture, website and Nostr key in the applicable form. A feed with no credit has only its own row.

    The lookup reads the channel and each track in its own response. The maximum is 26 requests. The sheet shows no progress for these requests. For the credit-name form fields, see [ADR 0378](0378-credits-and-nostr-keys.md) item 40.
82. **Edit** on a credit name or a support link opens its add sheet with its saved values. A save replaces those values, removes no Nostr key and changes no feed. A key has no **Edit**. To replace it, the user removes it and adds another. See [ADR 0378](0378-credits-and-nostr-keys.md) items 40 and 45.

### Payment And Credit Use

83. "Payment" has no select menu for the default. The text above the wallets reads `"Add a Recipient" uses the default address of this person.`

    The "Default" tag has a check icon, the accent color and the badge radius of musicindex ADR 0068 R-RADIUS-1. The default address is first in its wallet. Its wallet is first in the section. For the address row design and menu, see [ADR 0377](0377-recipients-wallets-and-splits.md) items 19 to 21.

    **Make Default** moves that address first in its wallet and its wallet first in the section immediately. The row gets the pending mark. **Save** keeps the default and **Discard** restores the saved default.
84. In "Add a Wallet", the form has no heading and comes before the payee list. It stays in view during a scroll above 760 px. At 760 px or less it scrolls with the list. The form and its **Fill From a Feed** search follow [ADR 0374](0374-interface-components.md) items 26 and 37.
85. A payee row has no chevron. Selection fills the form with type, address, custom key and account. It adds nothing and keeps the sheet open. The selected row has an accent tint and outline. An edit of the address, custom key or account clears the selection. **Add the Wallet** adds the form values.
86. **Edit** in the address menu opens "Edit a Wallet" with the address values and **Save the Wallet**. A save replaces the whole wallet because keysend joins the other addresses to the old key. The sheet names the other addresses before the save. The wallet keeps its place.

    A default address in the old wallet moves to the new address. The save changes no feed. "Check your feeds" then shows feeds with differences.
87. "Credited as {name}" starts closed and counts credit names. Its name is the credit name equal to the person's name, else the first credit name, else the person's name. The hint, key rows and use labels follow [ADR 0378](0378-credits-and-nostr-keys.md) items 43 to 45.
88. The core gives `credit_name_uses`. The row title is the credit name. "Used in" counts feeds and credits by normal name and says "No feed yet" if there are none. "Roles" puts a usual role that occurs first and shows it in brackets. Other roles keep their sequence.

    The "Used in" and "Roles" lines use the Lucide `disc` and `tag` icons in muted text color. The "Nostr" line on a key row uses `zap` in the same color. **Add a Credit Name** and **Add a Nostr Key** stay outside the name fold.
89. A credit row or payee row in "More from your feeds" uses **Add to {name}**. A credit name row in "Credited as" uses **Remove from {name}** in the normal style. The nickname supplies `{name}` when present. The label can go to a second line at narrow widths. These actions change no feed.

    A key warning keeps **Correct the Feeds** and **Add Anyway**. See [ADR 0332](0332-people.md) item 55.
90. The core indexes recipient places in `feed_recipients` in the form used by `feed_credits`. A migration adds the column and refills the index from library copies. A feed without a library copy gives no places until its next read. See [ADR 0332](0332-people.md) items 6 and 62.
91. `GET /people/{id}` gives `pay_places` and `role_places` by feed. A "Pays" or "Credited as" line of an operation feed row ends with the places.

    The places are the channel or the track titles. With one to three places, the line shows all places. With more than three places, it shows the first two and "and N more". Without places, the line has no place suffix. See [ADR 0332](0332-people.md) items 54, 61, 68 and 74.
92. In "Where this person is", a place with a credit of the person that has no key ends with "no Nostr key". When the person has a key and the feed has such a credit, the entry offers **Write the Key in N Credits…**. This primary button goes before **Open the {release word}**. The count is the number of the person's credits in that feed that have no key.

    The action opens "Correct the Feeds: {name}" for that feed, with only "Nostr key" selected. Review remains necessary. See [ADR 0332](0332-people.md) items 59 to 61 and [ADR 0374](0374-interface-components.md) items 68 and 71.
93. "Usual role" starts with "In your feeds" when the core gives one or more listed role and group pairs in `credit_roles`. It shows each pair from the person's credits once, in role-list order and without regard to case. A role in more than one group names its group, for example "Editor (Cast)".

    The pairs also stay in their usual groups. "Music" and the other groups follow. An unlisted role is available through "Other role…". The UI does not read feeds to build this group. See [ADR 0378](0378-credits-and-nostr-keys.md) items 14 to 19.

### Correct The Feeds

94. The core gives each possible change and its places for each feed, including changes the user left clear. The UI uses the change kinds and places from the core preview. It does not use `correctAvailable`. The UI uses the selected feeds to show a change only when there is a place for it. A feed remains selected until the user clears its row. Clearing a change leaves its row available.

    Changing a check box uses the current result without a new request. Changing the "Key" menu requests possible changes again. The request to create a correction includes only changes that the sheet shows and the user selects. Review lists only changes from that request.
95. "Picture" and "Website" are separate changes. A person without a picture gets no "Picture" row. Each action line uses neutral words and gives no count, except for "Replace other addresses named "{name}"", which keeps its address and warning. The key warning stays after the "Nostr key" line. See [ADR 0332](0332-people.md) items 58 and 71 for the exact action lines and warning.
96. A feed row gives one line for each place of each selected action. Examples are `Release: put their Nostr key`, `Track 4 "Lies": put their Nostr key` and `Live show "{title}": put their Nostr key`. The core gives the places and the UI supplies the words. Pronouns in these texts are neutral.
97. A feed with no selected change is absent from the list. When change rows show and none is selected, Studio disables the primary button. The sheet says "Select a change to see its feeds."

    When no change remains for the selected feeds, Studio also disables the primary button. The sheet says "Each selected feed is correct." See [ADR 0332](0332-people.md) items 71 to 73.

## Rejected Options

- Encrypt People data with the vault key. People, the pickers and the suggestions must work with a locked vault.
- Encrypt the full collection. The user needs to read the collection with a locked vault.
- Search Music Index when a person opens. This would send the name at each visit.
- Show one list of page results with a badge on each row. Each level needs its own group.
- Search all indexed credits by person name here. Music Index does not provide this search.
- Show suggestions only for an empty list. Other values would be hidden when the person has a default.
- Keep every suggestion list open. Long lists would take space from the page.
- Use a text field with a `datalist` for suggestions. It would show neither the sources nor the previews.
- Save a field when focus leaves it. A lookup can fill several values that the user has yet to examine.
- Put pending changes in a separate bottom bar. The toolbar has the same position as the feed draft controls.
- Stage each independent wallet or key sheet through the page toolbar. Its own confirmation already saves that item.
- Make a person on selection of a search result. The user must be able to inspect and cancel the form first.
- Replace the default with each new source value. Two linked pages could replace each other's values on each update.
- Combine every publisher link offer in one sheet. A credit can need a different role in each feed.
- Add a credit on Save without an offer. The feed is public and each write needs Review.
- Use the credit as the record of a link. The user can keep the link in Studio when Studio cannot write the feed.
- Remove every credit that has only the same name. This could remove a different person's credit.
- Show every wallet with equal priority. A page can pay a different person or an app.
- Put the default address in a second select menu. This duplicates the wallet rows.
- Keep a fixed sequence for wallets and their addresses. This can hide the selected default.
- Save a host in `person_pages`. A move can change the host, which the current lookup supplies.
- Read the host from the feed address in the UI. The core owns the rule.
- Use only a confirmation when a page has a different name. A closed fold also keeps other pages out of the first group.
- Show only existing roles with "More roles…". A new role would require another step.
- Start a Nostr profile search only after **Find**. The page of the person already has the search name.
- Put the key write button in "More from your feeds". Its row disappears after the item joins the person.
- Show the "Person" menu when there is no person. It has only one applicable state.
- Count places in each correction action line. Each feed row already identifies the places that change.
- Let search results set the sheet height. This moves the content while the user reads it.

## Open Points

- Link a collaborator's real page and verify that a later picture change appears with **Add**. See [Operator human checks](../runbooks/operator-human-checks.md#outside-services) check 1.
- Open HeyCitizen and select **Add** on the picture from the Nostr profile. Select **Save**, then open the person again. See [Operator human checks](../runbooks/operator-human-checks.md#older-checks) for the related Nostr checks.
- In **Profile** on an iPhone, use **Add a Nostr Key** to find and add a key by name. See [Operator human checks](../runbooks/operator-human-checks.md#older-checks) check C5.
- Open a collaborator and select **Find a Page for {name}**. Select a real artist feed. Fill the picture and website, then select **Save**.
- The style and position of the credit name and website row buttons are open. See [UI finding 18](../reviews/2026-11-23-ui-findings.md#finding-18-the-row-buttons-are-stronger-than-the-row).
- "Check: {name}" has no picture selection. Whether it should offer pictures from the selected credits remains open. See [UI finding 78](../reviews/2026-11-23-ui-findings.md#finding-78-a-picture-from-the-credits-says-added-in-studio).

## How This Decision Is Checked

- `crates/core/src/lookup.rs` checks search levels, name matching and the 10-row limit. It also checks wallet name matches, wallet ownership and keysend results. The lookup tests use a local test server. No test sends a request to a host outside the computer.
- `crates/core/src/people.rs` checks suggestion sources, ordering, deduplication and address filtering. It also checks that credit suggestions stay when no relay profile is available. It checks link persistence, credit name counts, role pairs, wallet edits, page sources and batch selection.
- `crates/core/src/collection.rs` checks recipient places and the migration of existing defaults into the picture and website lists. `crates/core/src/musicindex.rs` checks that channel and track credits join. It checks that a repeated name with the same role appears once.
- `crates/core/tests/change_set.rs` checks channel credit add and removal, role groups, a credit name conflict and the places of corrections.
- `crates/api/src/tests.rs` checks the person save, the members list, detail suggestions, creation sources and places in the person response. It checks that a refused link adds no person. It checks the Music Index lookup routes and wallet edits. After creation, the test for a new person checks that `GET /people/{id}` gives an empty `credit_roles` list.
- `crates/api/ui-tests/people.test.mjs` checks the server notice, pending changes, default sequence, credit offers and suggestion lines. It also checks page links, batch selection, search fills, correction choices and correction places. It checks which wallet rows the user can select and their initial selection. It checks that the nickname save uses saved fields and keeps other changes pending.
- `crates/api/ui-tests/find-names.test.mjs` checks the head search labels. `crates/api/ui-tests/confirms.test.mjs` checks the leave sheet and the confirmation for a page with another name.
- `crates/api/ui-tests/pages.test.mjs` checks the publisher and person section sequences. It distinguishes a tab change from a departure from the page of a person.
- `crates/api/ui-tests/roles.test.mjs` checks "In your feeds" and the group labels for a role in more than one group. It checks that "In your feeds" is absent when there are no roles for it.
- Read the [server runbook](../runbooks/studio-server.md) for the notice about personal data in the collection and its backups. Walk the server notice and the People folds. Search and return to a fold during the visit.
- Walk the head, tabs, pending bar, leave sheet and nickname sheet. Examine profile lists with and without defaults. Examine a person with two pictures from different pages and one website. Check the source lines, "Default", **Remove** and **Make Default**.
- Examine the open and closed states of the detail suggestions. Check **Add** for a picture suggestion and a website suggestion. Open the credit name fold. Check the role menu and the key search from the page of a person.
- Walk empty and populated page links. Include two read-only pages with the same title and different hosts. Check the picker and the confirmation for a page with another name. Examine search groups, the floating field list, the stable sheet height and the link and fill in "From Music Index". Examine the add-person form with a pending link. Check the source lines after creation.
- Walk "Add a Credit", "Add a Credit Name" and the edit sheets for a credit name and a support link. Examine existing rows and selectable "In your feeds" rows in "Find a Nostr profile". Check the credits below a selected feed row.
- Walk the publisher "People" section and successive credit offer sheets. Examine a row of "Check your feeds" at 1280 px and at 390 px with touch. Examine "Where this person is" and the key action. Check that each button in "Where this person is" opens the applicable page or sheet. Examine "Check: {name}" without people. Examine "Correct the Feeds" with and without an applicable role or picture.
- Walk the payment default, a long wallet picker, a selected payee and a wallet edit. Examine **Add All Suggestions** on the page of a person. Examine **Update from Linked Pages** on People and its review sheet with two people and four values. Check the source line of each picture and website in that sheet.
- Check the server notice, detail suggestions and pending changes at 1100 px and at 390 px with touch. At those widths, also check lookup, publisher links and credit offers. Check the picker, profile, payment, update and correction layouts at 1280 px and at 390 px with touch. Use the light and dark themes for these checks. Also check the applicable sheets at 761 px. The applicable `$edges()`, `$fieldText()` and `$overflow()` checks must give no findings.
- Use `$load()` for the new person's **Profile** on the pilot walk in `.studio-dev/ui-load/pilot.json`. The result must give fewer than 42 hint words.
- Change the role and website of a person. Select **Discard** and check that Studio restores both saved values. Change them again and select **Save**. Open the person again and check the two saved values. Check B7 passed. See [the older checks](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- Link one person to an artist page and a label page. Select **Save**. Select a different role in each credit sheet. Write the two feeds. Check that each page shows "In the credits of this feed".
- For the removal in B8, remove the label link. Select **Save**. Write the change. Check that only the label credit disappears. Check B8 passed. See [the older checks](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- The desktop check of "Add a Person" passed on 2026-11-12. After a Music Index selection, the operator went back and selected **Cancel**. The number of people stayed at four. The check also created one person from a real page and one person without a page.
- The task 131 nickname check passed on 2026-11-12. The head showed the new nickname immediately. The bar showed "No changes".
- The partial update check in task 131 passed on 2026-11-13. The cleared website stayed out of the update. The selected picture joined its list with its source. The rc.22 check verified that clearing the only value disables **Update**. See [the rc.22 findings](../reviews/2026-11-13-rc22-human-test-findings.md).
- The task 102 batch check with real linked pages passed on 2026-11-12. The update added the picture, website and matching wallet. It excluded the other recipients. See [the local human findings](../reviews/2026-11-11-local-human-test-findings.md).
- The task 133 human check verified that a repeat update omitted saved values and preserved the defaults.
- The task 138 desktop check passed on 2026-11-14. The Prosperous Soul rows showed "On wavlake.com" and "On feeds.fountain.fm". The new person's picture and website showed `From "Strange Love" on musicsideproject.com`.
- In task 263, **Write the Key in 2 Credits…** opened "Correct the Feeds: MaryKateUltra" with only "Nostr key" selected. Review preceded the write.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0108 | 1: 1. 2: 2. 3: 3. 4: 3. 5: 4. 6: 5. Consequences: 1, 2, 5. |
| ADR 0113 | 1: 25. 2: 26, 27. 3: 28. 4: 28. 5: 26. 6: 29. 7: 30. 8: 20, 23, 30. Consequences: 25–30. Non-goals: 30. |
| ADR 0116 | 1: 8, 15, 23, 37, 65. 2: 9. 3: 9. 4: 10. 5: 11. 6: 12. 7: 9, 11. 8: 13. 9: 14. 10: 13. Consequences: 8, 11, 30. Non-goals: 11, 12. |
| ADR 0117 | 1: 48. 2: 48, 51, 52. 3: 52. 4: 53. 5: 54. 6: 53. 7: 55. 8: 56. 9: 59, 60, 62. 10: 59. 11: 59, 62. 12: 63. 13: 64. 14: 65. 15 (wallets): 61. 15 (limits): 65. 16: 65. 17: 2, 5, 65. Changed notes: 48, 53. Consequences: 52–65. Non-goals: 52, 62, 66. |
| ADR 0118 | 1: 31, 37. 2: 32. 3: 39, 40, 45. 4: 40, 41, 42. 5: 42, 43. 6: 39, 41, 42, 43. 7: 42. 8: 46. 9: 46. 10: 46, 47. 11: 43. 12: 44. Consequences: 39, 43, 46, 47. Non-goals: 31, 42. |
| ADR 0132 | 1: 31, 37. 2: 32. 3: 32. 4: 33, 34. 5: 35, 48, 49, 51. 6: 35. 7: 35. 8: 8, 12, 33, 37. 9: 11, 37. 10: 35, 36, 40, 46, 47, 78. 11: 39, 45. 12: 42, 45. Consequences: 27, 31, 37. Invariants: 33, 37, 42. Non-goals: 35, 37. |
| ADR 0139 | 1: 83. 2: 83. 3: 83. 4: 8, 83. 5: 83. 6: 83. 7: 83. |
| ADR 0140 | 1: 87. 2: 87. 3: 88. 4: 87. 5: 87, 89. 6: 88. 7: 88. 8: 88. Consequences: the former identity rule is removed. See 88. |
| ADR 0141 | 1: 84. 2: 85. 3: 85. 4: 85. 5: 85. 6: 86. 7: 86. 8: 86. |
| ADR 0143 | 1: 90. 2: 91. 3: 91. 4: 90. |
| ADR 0146 | 1: 32, 36, 48, 78. 2: 36. 3: 63. 4: 63. 5: 79. 6: 82. 7: 82. 8: 81. 9: 66. 10: 7. Consequences: 63, 79, 81. |
| ADR 0159 | 1: 31, 39, 42. 2: 31, 67, 68. 3: 5, 31. 4: 48, 49, 51, 52. 5: 34, 56, 57. 6: 37, 65. 7: 67. 8: 20, 68. 9: 68. 10: 34, 67. 11: 5. 12: 38. 13: 61. 14: 68. 15: 69. Changed notes: 5, 57, 68, 69. |
| ADR 0163 | 1: 48, 51. 2: 49, 51, 53. 3: 50. 4: 56. 5: 57. 6: 57. 7: 57, 63. 8: 59, 60, 62, 63. 9: 64. 10: 64. 11: 65. 12: 51. 13: 51. 14: 51. 15: 12, 50, 58, 65. Consequences: 48, 51, 57, 64, 65. |
| ADR 0170 | 1: 70. 2: 69, 70. 3: 20, 68, 70, 72. 4: 71. 5: 71, 72. 6: 73. |
| ADR 0192 | 1: 74. 2: 74. 3: 75. 4: 75. 5: 76. 6: 76. 7: 76. 8: 51. Consequences: 74–76. |
| ADR 0194 | 1: 15. 2: 15. 3: 71. 4: 71, 73. 5: 72. 6: 68. 7: 68. |
| ADR 0196 | 1: 16. 2: 17. 3: 18. 4: 19. 5: 19. 6: 20. 7: 23. 8: 68, 72. 9: 18, 21. 10: 22. 11: 20, 22. 12: 23. 13: 20, 68. 14: 20, 72, 73. 15: 24. 16: 24. Operator choice on source: 18, 21. |
| ADR 0199 | 1: 34. 2: 34. 3: 34. 4: 33, 34. 5: 77. 6: 77. 7: 77. Consequences: 21, 34, 72, 77. |
| ADR 0272 | 1: 89. 2: 89. 3: 89. 4: 92. 5: 92. 6: 92. 7: 78. 8: 78. 9: 78. 10: 6. 11: 6, 32. 12: 32. Item 10: the two tab navigation rows and their counts are removed. Consequences: 6, 78, 92. Finding 12 is closed by the separate key list. |
| ADR 0294 | 1: 6. 2: 6. 3: 48. 4: 49. 5: 49. 6: 49. 7: 51. 8: 50. 9: 50. 9a: 49, 50, 51, 56, 57. 10: 93. 11: 93. 12: 93. 13: 80. 14: 80. 15: 94. 15a: 94. 16: 95. 17: 95. 18: 95. 19: 96. 20: 97. 21: 97. Invariants: 50, 93, 94, 96. Operator choices: 48, 51, 56, 94, 97. Consequences: 6, 49, 94. |
