# ADR 0378: Credits And Nostr Keys

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0074](../archive/adr/0074-nostr-keys-for-artists-labels-and-contributors.md), Nostr Keys for Artists, Labels and Contributors.
- Supersedes: [ADR 0075](../archive/adr/0075-the-publisher-page-has-payments-and-credits.md), Publisher Payments and Credits.
- Supersedes: [ADR 0112](../archive/adr/0112-a-credit-role-comes-from-a-list.md), Credit Roles.
- Supersedes: [ADR 0137](../archive/adr/0137-the-people-list-fills-nostr-keys-and-open-entries.md), People in the Nostr Picker.
- Supersedes: [ADR 0169](../archive/adr/0169-an-open-credit-can-find-on-music-index.md), Fill an Open Credit from a Feed.
- Supersedes: [ADR 0185](../archive/adr/0185-a-write-gives-only-real-changes-of-a-credit.md), Credit Changes at Write.
- Supersedes: [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md), One List of Nostr Keys.
- Supersedes: [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), Credit Names and People Values.

## Context

A feed can give the public Nostr key of its channel and of each contributor. Studio edits those keys and the other fields of a credit. People keeps the names and keys that Studio uses to match credits across feeds. A user can find a profile, take values from a feed on Music Index, or use a proposal from People.

## Decision

### Feed Keys And Credit Writes

1. `Person.npub` holds the `npub` attribute of `podcast:person`. A read and a write with no edit give the same bytes.
2. The channel `podcast:txt` with `purpose="npub"` holds the feed key. The release, publisher and playlist pages can edit it. A track has no feed key of its own.
3. Studio preserves the key forms that a feed has. It writes a Nostr key only as the attribute in item 1 or the channel text in item 2. It sets a key only after an entry or selection by the user.
4. At draft save, the core converts changed keys to `npub`. It accepts `npub1…`, `nprofile1…`, 64 hexadecimal characters and a `nostr:` URI (NIP-21). A key that the user did not change keeps its form.
5. A changed key that NIP-19 cannot decode gives the field error "Not a Nostr key". The draft keeps the typed value and reports it in `bad_keys`. A new bad key stops the write with HTTP 422 and `bad_key`. An unchanged bad key from the hosted feed does not stop the write. The UI shows the error and leaves conversion to the core. See [ADR 0065](0065-the-core-applies-each-feed-rule.md) items 1 and 3.
6. **Credits for this track** copies each release credit with its Nostr key.
7. The sheet "Add a Credit" requires a name. The field "Name" of an open credit refuses an empty value. The field shows "A credit needs a name." and keeps the name it had before.
8. The write omits each credit with no name and no Nostr key. This also applies to an existing draft. Review shows an omitted hosted credit as a removed line. `Feed::credit_places` does not count the entry as a credit.
9. When all values of an entry match the hosted tag, the write gives the same tag bytes. Review shows no change for that tag. A draft with no changed value gets no new `lastBuildDate`. See [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) item 2.
10. A changed attribute keeps its position in the hosted tag. This also applies when the user clears and restores the attribute. Only an attribute that the hosted tag does not have goes at the end.

### Publisher Payments And Credits

11. The role section comes first on a publisher page, in the tier `identity`, because the role tells what the page is. The page uses the release editors for credits and recipients. For the tabs, see [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 1 and 3 to 5. For the release list, see [ADR 0296](0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md) item 1.
12. The publisher page edits the feed's value block, support links, people and license. The recipient picker offers the same recipients as for a release. When the user selects a person, the recipient form gets that person's default payment address. See [ADR 0332](0332-people.md) item 86. Studio copies no publisher recipients into its releases and no release recipients into the publisher feed.
13. A publisher feed can edit `podcast:podroll` under "Recommended music". See [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) item 5 and [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) item 5. The publisher editor has no `feedImg` or value time split control. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md), Non-Goals, and [ADR 0368](0368-feed-types-and-feed-identity.md) item 3.

### Credit Roles

14. The core owns the role list and gives it to the UI through `GET /api/v1/roles`. This route needs no open vault. The list starts with the MSP 2.0 group "Music" and its roles Band, Vocalist, Guitarist, Bassist, Drummer, Keyboardist and Musician.

    Then the list gives all 63 roles in the 11 groups of `taxonomy.json`. "Editor" is in two groups. The core records the taxonomy commit. It updates the list when the taxonomy changes. The source commit is `f593c5da3f6ef680cd80b92d96078795744dac0b` (CC0 1.0). Some apps may not know the unofficial "Music" group.
15. The credit role menu shows one option group for each group in the list. It ends with "Other role…". That option shows the field "Other role" and the menu "Group". The field hint is "Use a role from the menu when one fits. Apps know those roles."
16. At draft save, the core writes the role and group from the selected option. This keeps the selected group when two groups have the same role. It writes lowercase values, for example `role="vocalist"` and `group="music"`. It uses the official taxonomy group name, for example `group="audio production"`. If the list has no match, the core uses the supplied role and group. It removes spaces at each end and writes the values in lowercase.
17. The menu matches a feed role without regard to letter case. If the list has no match, the menu shows "Other role…" with the role text. A credit that the user did not change keeps its bytes.
18. A new credit has no role selected. The menu shows "Select a role" and the hint "Apps show a credit with no role as Host." For the People check of a missing role, see [ADR 0332](0332-people.md) item 64.
19. The menu "Usual role" uses the same list. A person keeps the usual group, also for "Other role…". The menu starts with "In your feeds" when it has entries for that group. See [ADR 0294](0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) items 10 to 12. A credit from "Your people" or **Add to All Releases** takes the usual role and group. See [ADR 0332](0332-people.md) items 26 and 87.

### Music Index Values In A Credit

20. An open credit on **Credits** and the sheet "Add a Credit" have **Fill From a Feed** under "From Music Index". The search title is "Fill this credit from a feed". For the shared search and add form, see [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md) items 3 and 5, [ADR 0168](0168-a-search-sheet-keeps-its-field-still.md) items 1 to 4 and [ADR 0298](0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) item 16. The open credit has no **Fill from a Person**. See [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md) item 8.
21. In an open credit, the selected result fills each empty field. A field with a value keeps it. The line below the search row names the filled fields, for example "Filled from Music Index: Picture address". It stays until the next edit of the credit. See [ADR 0332](0332-people.md) item 95.
22. When the result differs from an existing field value, Studio shows the result value below the field with **Replace**. Equal values give no choice. A list field offers **Add**, which keeps the current list values and adds the new value. No credit field holds a list, so an open credit shows no **Add**.
23. Each fill, **Replace** and **Add** changes only the feed draft and follows the same review as other credit edits. This rule also applies when the search row serves a list field.

### Nostr Profile Lookup

24. `GET /api/v1/nostr/profiles?q=TEXT&feed=ID` gives matching profiles. The feed ID is optional. An empty query gives HTTP 422 and `invalid_query`. The UI sends profile queries only to Studio. The core follows the network policy when it connects to other servers. See [ADR 0057](0057-the-private-network-guard-of-the-server.md) items 1 to 3.
25. The core reads the query in this sequence. First it tries the key forms of item 4. Then it tries a web address with an `npub` or `nprofile`, such as `https://njump.me/npub1…`. Then it tries a NIP-05 address `name@domain`, or a domain for `_@domain`. It treats other text as a name.
26. A key or a NIP-05 address identifies one profile when it resolves. For a name, the core takes keys from credits and feeds in the collection with names that contain the text. It also reads the first five feed results of Music Index `/v1/search` through `/v1/feeds/{guid}?include=source_ids,source_contributors`. It keeps a key from these feeds when its name contains the text. The third source is a NIP-50 request for kind 0 to the search relay. The name search sends the text to Music Index and the search relay.

    The test relay of the core supports the NIP-50 `search` filter.
27. The core asks the three sources at the same time. Each source has a limit of 5 seconds. A slow or failed source does not stop the others. The answer names sources that did not answer. The relay source keeps profiles that arrive before the limit. If the request ends before `EOSE`, the answer also names the relay as failed.

    The collection notice is "Studio could not read your feeds." The Music Index notice is "Music Index did not answer." The relay notice is "The search relay did not answer."
28. The core merges results by key. A result gives the key, display name, picture address, NIP-05 address, check result and each source. The Music Index source gives the number of feeds. The core reads kind 0 for the keys from `LOOKUP_RELAYS` in `crates/core/src/nostr_events.rs`. The newest event wins. For `lud16` as a wallet suggestion, see [ADR 0332](0332-people.md) items 23 to 25.

    This decision excludes Nostr Music events of kinds 36787 and 34139. It excludes a proposal to add the `npub` attribute to the podcast namespace.
29. The core checks each NIP-05 address with its domain. When the check succeeds and the NIP-05 domain matches the feed `link` domain, the result has `domain_match`.

    The UI loads a profile picture directly from its host through HTTPS. For an HTTP address, it tries the HTTPS form and keeps the saved address. A file that Studio holds loads through Studio. See [ADR 0109](0109-images-and-audio-load-from-their-hosts.md) items 1 and 5 and [ADR 0202](0202-an-http-image-shows-from-its-https-address.md) items 1 to 4.
30. Settings has the field "Nostr search relay" in the tier `setup`. The collection setting `nostr_search_relay` starts at `wss://search.nos.today`. An empty setting stops only relay searches. The other sources and the key forms still work. See [ADR 0305](0305-shell-and-navigation.md) items 77, 78 and 85 for the save.

### The Nostr Picker

31. A credit has the row "Nostr". Its summary shows a name and the short key, or "Not set" when it has no key. The feed row is "Nostr profile". See [ADR 0147](0147-the-nostr-and-artwork-rows-show-a-preview.md) items 1 and 3 to 5 for the name and preview. A row with a key reserves 32 px for the picture while it loads.
32. On a publisher page, a playlist or an album that is not a release, "Nostr profile" follows the artist or author field in the first section. On a release it starts the section "Feed". See [ADR 0313](0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md) items 2 and 3. The release key belongs to its feed. See [ADR 0312](0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md) item 6.
33. Both rows open "Find a Nostr profile". Its one search field is "Name, npub or NIP-05 address", with the button **Search**. When the session has a Nostr key, it offers **Use My Key**. See [ADR 0123](0123-one-type-of-value-has-one-picker.md) items 4 and 5 for use in People.
34. The sheet shows "Your people" below the field before the first search. The field text filters the list. `nostrPickRows` in `crates/api/ui/people.js` gives one row for each key of each person and omits the current key. **Search** adds "Search results" below the list.

    For the fold and **Fill From a Feed**, see [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md) items 2 and 15. That action opens "Fill this Nostr key from a feed". With no key, the sheet says "This feed has no Nostr key."
35. The picker on a person's page omits "Your people". A key of another person requires a merge. See [ADR 0332](0332-people.md) item 52. **Add a Nostr Key** starts with the person's name and searches at once. Other entry points start with an empty field. See [ADR 0294](0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) items 13 and 14.
36. Each result has one row with a picture, a display name, a NIP-05 address and its check, a short key and its sources. Source texts include "In your feeds", "In 3 Music Index feeds" and "Nostr search". A matching domain shows "Confirmed at" and the domain. For values from a person in a result, see [ADR 0146](0146-link-words-already-marks-and-credit-edits.md) item 5.
37. The user selects a result to set its key. For a credit with no name or no picture, two check boxes offer the profile name and the profile picture as start values: "Use the profile name" and "Use the profile picture". A check box starts selected when its field is empty.

    Outside this sheet, a profile picture goes into the feed draft only after the user selects **Use**. See [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 11 to 14 and its invariant for profile pictures.
38. A row with a key opens its profile card with **Remove** first and **Change** second. If Studio finds no profile, the sheet says "Studio found no profile for this key". For the button order, see [ADR 0193](0193-a-destructive-button-is-the-first-button-of-its-row.md) items 1 and 2.

### Credit Names And Keys In People

39. Each person's Nostr keys are in one list, `person_keys`. A credit name holds only a name, with its normal name as its identity. The identity is unique in the collection. `person_credit_names` has no `npub` or `href` column.

    A feed credit matches by normal name or by a key of the person, whatever name the credit has. The website has no effect. Credits with the same normal name can belong to different people. When these credits have different keys, Studio gives one suggestion for each key. For credit matches and suggestion groups, see [ADR 0332](0332-people.md) items 9, 13 to 17 and 65.
40. "Add a Credit Name" and "Edit a Credit Name" have "Name" and the row "Nostr key". **Edit** opens the same sheet with the saved name and an empty key field. There is no "Information address" field. See [ADR 0123](0123-one-type-of-value-has-one-picker.md) item 5 for the picker.

    **Fill From a Feed** opens "Fill this credit name from a feed". For the form and the credit choices, see [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md) item 14 and [ADR 0146](0146-link-words-already-marks-and-credit-edits.md) item 8.

    The name and key save in one transaction. If a different person already has the key, Studio refuses the form and changes nothing. The add form with a key and no name adds only the key. An edit removes no key.

    Adding or changing a credit name in People changes no feed. See [ADR 0332](0332-people.md) items 2 and 3.
41. "Check: {name}", "More from your feeds" and "Add to a Person" add the selected credit name and its key to their respective lists in one transaction. An item is already in the person if the person has its normal credit name and its key, when present. Studio compares no website. See [ADR 0332](0332-people.md) items 30, 53 and 55 and [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 7 to 14.
42. Before the core creates the change set for a new credit on a publisher feed, it links the credit name to the person. That record takes only the credit's name. The key of the credit goes into the person's key list. See [ADR 0118](0118-member-of-offers-a-credit-on-the-artist-feed.md) item 11.
43. The fold "Credited as {name}" counts names and shows one row for each name. It uses the name-selection rule of [ADR 0140](0140-a-credit-name-shows-where-it-is-used.md) item 1. The row title is the name. "Used in" counts feeds and credits by the normal name. The credit's key and website have no effect on the counts.

    "Used in" shows, for example, "1 feed · 2 credits", or "No feed yet". When the matching credits have roles, the row shows "Roles". If the roles include the usual role, it comes first and has brackets. See [ADR 0140](0140-a-credit-name-shows-where-it-is-used.md) item 7. The row has no "Website" or "Nostr" line.

    The hint reads "How Studio recognizes this person in your feeds. A credit with one of these names, or with a Nostr key of the tab Profile, counts as this person. This changes no feed." Studio adds "Brackets mark the usual role." only when a row has brackets.
44. Key rows are in "Nostr keys" on **Profile**. See [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 15 to 18. A key row has the profile name as its title, or the short key if it has no name. Its "Nostr" line shows the profile name and short key. "Used in" counts credits with that key, or says "No credit yet".

    When credits with the person's names have no key, each key row shows "N credits with a name of this person have no key". The core counts those credits across all feeds. See [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 4 and 5.
45. **Remove from {name}** in the fold removes only that credit name. **Remove** on a key in **Profile** removes only that key. A removal changes no feed. See [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) item 2 and [ADR 0281](0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 16.
46. Migration 54 moves keys out of `person_credit_names` before it drops `npub`. A key with no owner in `person_keys` goes to the person of the credit name. A key that already has an owner stays there.

    For each row with a key, the migration removes the entry if it has no name. It uses the normal name for a retained entry's identity. If that identity already exists, it removes the migrated entry and keeps the existing name with its person. The migration deletes the undo data for a person merge or deletion.
47. Migration 56 moves each remaining credit name address to the person's "Websites", with no source. It skips an address already there and preserves the default. It removes the address from the credit names. See [ADR 0196](0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) item 3.

    When credit names have the same normal name, the migration keeps the row with the lowest `id`. This also applies to rows from different people. The migration keeps each person and each person's websites. It clears the undo data for a person merge or deletion that uses the earlier schema.

    Both migrations write no feed and need no vault. Studio runs the migrations when it opens an older collection, including one from an account archive. See [ADR 0385](0385-collections-and-account-transfer.md) items 5 and 37.
48. `GET /api/v1/people/export` gives no key in a credit name. Each form makes the key available immediately in **Profile**, the Lightning address suggestions and the credit picker. The key is also available to **Correct the Feeds** and **Write the Key in N Credits…**. See [ADR 0332](0332-people.md) items 23, 34, 45, 71 and 87 and [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 4 to 6.

### People Proposals And Short Addresses

49. In a matching credit, the core proposes the person's only key for an empty key and the default website for an empty website. More than one key gives no key proposal. A different key or website stays unless the user selects a correction. A website on the person's "Websites" list is not a difference. For the correction panel, its "Key" menu and picture choices, see [ADR 0375](0375-undo-and-changed-fields.md) item 32.
50. A writable publisher feed gets website proposals only when exactly one person in the collection has a membership link to it. The section "Linked artist and label pages" shows these links. See [ADR 0146](0146-link-words-already-marks-and-credit-edits.md) item 1.

    The default website can fill an empty channel `link`. Each other website that the channel does not have can become an `atom:link` with `rel="alternate"`. This includes the default website when the existing `link` differs. The proposal preserves that `link` and removes no link.

    Music Index reads the channel alternates as websites (`feed.atom:link[@rel='alternate']`). See [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md) item 1 and [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 3.
51. The core calculates proposals and Studio puts a People value in a draft only after the user selects a button. The editor and Review show "From People". **Use** and **Use All** follow [ADR 0375](0375-undo-and-changed-fields.md) items 25 to 31. Review fills no value by itself. Each write needs a reviewed diff. See [ADR 0007](0007-draft-diff-write-and-announce.md) items 2 and 3.
52. The empty-field proposals from People do not include a credit picture. For a profile picture proposal and for the credit field label "Website", see [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 10 to 14.
53. When focus leaves a field with a short address, Studio asks the core through `POST /api/v1/address/repair`. The core removes spaces at each end of the text. It requires a dot in the host and checks the conditions of [ADR 0245](0245-review-repairs-short-addresses-and-offers-the-people-values.md) item 2. Studio puts `https://` before the text that meets these conditions. The field shows the new text, and Undo restores the typed text. The field has no **Add https://** button.

    Review offers a repair button for a short address in a hosted feed. See [ADR 0245](0245-review-repairs-short-addresses-and-offers-the-people-values.md) item 6. The repair route uses `field` to identify the finding because two fields can have the same address. Each entry of `bad_addresses` also gives `place` for the user.

## Rejected Options

- A Nostr key in the credit's `href`. Music Index does not read it as a key, and the credit loses its website field.
- A track feed key in item-level `podcast:txt`. Track keys are outside the scope of this editor.
- A fixed search relay. A relay can stop, so the user can change it.
- A role list with only official roles. It would omit Vocalist, Guitarist and Drummer.
- A free-text role as the first choice. It allows different spellings of the same role.
- Group slugs such as `audio-production`. They do not match the official names.
- Separate tabs for People and Nostr search. This requires a tab change to see both sources.
- A search that omits Music Index. Keys that feed authors wrote give evidence for the name.
- Only a field error or only a write filter for a nameless credit. The first misses existing drafts. The second gives no field error.
- A key stored on a credit name as well as on the person. Two copies can differ, and the key already matches separately.
- A credit name with a website in its identity. An address change can hide existing credits.
- Stop a migration at an identity conflict. An older collection would fail to open.
- Keep person undo data with the old credit name schema. Undo can restore an obsolete identity.
- Fill a feed from People on open, review or write. A missing or different value can be intentional.

## Open Points

- Item 37 lets a selected check box put the profile picture into a credit. The invariant of ADR 0306 names only **Use**. ADR 0306 does not name the check box, so both rules stay. The operator decides if the check box "Use the profile picture" stays or starts clear.
- Examine a faster default search relay, more than one search relay, or a longer relay limit. [UI finding 70](../reviews/2026-11-23-ui-findings.md#finding-70-a-search-for-the-name-of-a-nostr-profile-does-not-find-it)
- The style and position of the row buttons on credit names and websites are open. [UI finding 18](../reviews/2026-11-23-ui-findings.md#finding-18-the-row-buttons-are-stronger-than-the-row)
- In "Check: {name}", a selected credit adds its key when the key check box is clear. The proposal to add a key only when its check box is selected awaits the operator's decision. [UI finding 220](../reviews/2026-11-23-ui-findings.md#finding-220-a-selected-credit-adds-its-nostr-key-also-when-the-key-is-not-selected)
- "Check: {name}" offers no picture selection. The choice of pictures from credits remains open. A new person's picture from a credit shows the source line of that credit. [UI finding 78](../reviews/2026-11-23-ui-findings.md#finding-78-a-picture-from-the-credits-says-added-in-studio)
- On a test release, select "Vocalist" on a credit and write the feed. Check for `role="vocalist" group="music"` in the hosted XML. [Human check B1](../runbooks/operator-human-checks.md#older-checks)
- Find a contributor key by name and an artist key by NIP-05 address. Examine Review and write the feed. Select **Credits for this track** after **Use the release credits**. Check that each copy keeps its key. [Human check B4](../runbooks/operator-human-checks.md#older-checks)
- On an iPhone, select **Add a Nostr Key** on **Profile**. Find the key by name and add it. [Human check C5](../runbooks/operator-human-checks.md#older-checks)
- Complete the desktop credit proposal check with **Use All**. See [ADR 0375](0375-undo-and-changed-fields.md), Open Points.

## How This Decision Is Checked

- `crates/core/tests/corpus.rs` checks byte-for-byte round trips of the published fixtures, including `phafe-music-the-singles.xml`.
- `crates/core/tests/pipeline.rs` checks key conversion, preservation, a one-attribute edit and the write refusal for a new bad key. `crates/core/tests/edits.rs` checks nameless credits and byte and attribute order.
- `crates/core/src/nostr_events.rs` checks conversion of accepted key forms and refusal of incorrect forms. `crates/core/src/feed/keys.rs` checks the model paths of incorrect keys. `crates/api/src/tests.rs` checks `bad_keys` in draft and save responses and the write refusal with HTTP 422 and `bad_key`.
- `crates/core/src/roles.rs` and `crates/core/tests/model.rs` check the role list and the role and group at draft save. `crates/api/ui-tests/roles.test.mjs` checks the menu choices, including "In your feeds".
- `crates/core/src/profiles.rs` checks query forms and partial relay results. `crates/api/src/tests.rs` checks profile sources, source failures, NIP-05, `domain_match`, the relay setting and address repair.
- `crates/core/src/testing/relay.rs` checks the NIP-50 `search` filter.
- `crates/api/ui-tests/nostrkey.test.mjs` checks key summaries, sources and selected profile values. `crates/api/ui-tests/credits.test.mjs` checks the copied credit keys and the empty-name error.
- `crates/api/ui-tests/people.test.mjs` checks People picker rows, credit fill, replace, list addition, the fill note and the name and key row models.
- `crates/api/ui-tests/people.test.mjs` also checks the existing credit name and key in the add sheet. It checks that the name and key have their own removal actions.
- `crates/core/src/people.rs` checks the credit name transaction, retained keys and name counts. It checks that the transaction adds selected credit names and keys and rolls back on conflict. It checks key use counts and the count of credits without a key. It also checks that a credit website in the person's website list gives no difference.
- `crates/core/src/collection.rs` checks migrations 54 and 56. `crates/core/src/change_set.rs` checks credit and publisher proposals and their draft scope. `crates/core/tests/change_set.rs` checks the credit name link and the person's key list after the addition of a publisher credit.
- `crates/api/ui-tests/pages.test.mjs` checks the publisher section order and the position of "Nostr profile". `crates/api/ui-tests/shell.test.mjs` checks the artist feed tabs.
- `crates/core/src/feed/links.rs` checks which short addresses get a repair. `crates/api/ui-tests/address.test.mjs` checks that the field applies a repair only if its text matches the request.
- Examine the Nostr rows, Settings and picker with results and a profile card. Use Light and Dark at desktop width and at 390 px. Use `$edges()` of `tools/drive-ui.mjs`. Check the picker at 1280 px and 390 px with touch, `$fieldText()` and `$overflow()`.
- Examine the publisher page, its **Payments** and **Credits** editors and the recipient picker. Use Light and Dark at desktop width and at 390 px. `$edges()` must give no defect.
- Check the role menu and "Other role" at 1100 px and at 390 px with touch in Light and Dark. `$fieldText()` must give an empty result for these controls. Check "Usual role" and the person search at 1280 px and 390 px.
- Examine the fold with one credit name, first when it is closed and then when it is open. Examine **Profile** with one Nostr key. Use Light and Dark at 1280 px and 390 px. `$edges()` must give no defect.
- At 1280 px and 390 px in Light and Dark, check the credit fill and **Replace**. Check the empty-name error and the removed credit line in Review. Examine "Edit a Credit Name". Check a short address after focus leaves its field. Check a credit proposal and "From People" before and after **Use All**. See [ADR 0375](0375-undo-and-changed-fields.md), How This Decision Is Checked.
- The operator checks of filling a real credit picture and opening an upgraded collection with the person's name, key and profile passed. The publisher recipient and support link write passed in the older check B2. The later People proposal check used **Use**. The remaining human checks are in Open Points.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0074 | 1: 1 · 2: 2, 32 · 3: 3 · 4: 4 · 5: 4, 5 · 6: 5 · 7: 24 · 8: 25 · 9: 26 · 10: 27 · 11: 28 · 12: 28 · 13: 29 · 14: 24 · 15: 29 · 16: 30 · 17: 30 · 18: 31 · 19: 32 · 20: 33, 34 · 21: 36 · 22: 36 · 23: 37 · 24: 33 · 25: 38 · 26: 6 · Consequences and invariants: 3, 26 to 29, 36 · Non-goals: 28 |
| ADR 0075 | 1: 11 · 2: 11, 12 · 3: 12 · 4: 12 · Non-goals: 13 |
| ADR 0112 | 1: 14 · 2: 15 · 3: 15 · 4: 16 · 5: 16 · 6: 17 · 7: 19 · 8: 18 · Consequences: 14, 16 to 18 |
| ADR 0137 | 1: 33, 34, 35 · 2: 34 · 3: 35 · 4: 20, with the prohibition only · 5: removed · 6: removed · 7: removed · 8: removed · 9: 34, for the Nostr picker only · Consequences: 12, 34 |
| ADR 0169 | 1: 20 · 2: 21 · 3: 22 · 4: 22 · 5: 23 |
| ADR 0185 | 1: 7 · 2: 8 · 3: 8 · 4: 9 · 5: 10 · 6: 10 · Consequences: 8, 9 |
| ADR 0276 | 1: 39 · 2: 39, 47 · 3: 39, 46 · 4: 40 · 5: 40 · 6: 41 · 7: 42 · 8: 43 · 9: 43, 44 · 10: 43 · 11: 43 · 12: 44 · 13: 44 · 14: 45 · 15: 46, 47 · Consequences and non-goals: 39, 43 to 49, 51 |
| ADR 0279 | 1: 39 · 2: 39 · 3: 40, 41, 42, 43 · 4: 47 · 5: 49, 51 · 6: 49 · 7: 49 · 8: 49 · 9: 51, for the current proposal control · 10: 50, 51 · 11: 51 · 12: 49, 52 · 13: 53 · 14: 53 · 15: 51, 53 · Consequences: 39, 43, 50, 51 |
