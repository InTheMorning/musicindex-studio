# ADR 0377: Recipients, Wallets And Splits

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0097](../archive/adr/0097-studio-suggests-the-lightning-address-of-a-wallet.md), Studio Suggests The Lightning Address Of A Wallet.
- Supersedes: [ADR 0133](../archive/adr/0133-the-share-bar-shows-the-divisions-of-a-payment.md), The Share Bar Shows The Divisions Of A Payment.
- Supersedes: [ADR 0144](../archive/adr/0144-recipients-use-one-picker-and-sort-by-split.md), Recipients Use One Picker And Sort By Split.
- Supersedes: [ADR 0201](../archive/adr/0201-people-opens-before-the-lightning-address-lookups.md), People Opens Before The Lightning Address Lookups.
- Supersedes: [ADR 0207](../archive/adr/0207-recipients-change-sets-and-wallets.md), Recipients, Change Sets And Wallets.
- Supersedes: [ADR 0223](../archive/adr/0223-a-split-in-shares-or-percent-a-release-search-and-one-tap-on-a-phone.md), A Split In Shares Or Percent, A Release Search, And One Tap On A Phone.
- Supersedes: [ADR 0244](../archive/adr/0244-studio-reads-the-fee-value-of-musicindex-adr-0088.md), Studio Reads The Fee Value Of musicindex ADR 0101.
- Supersedes: [ADR 0289](../archive/adr/0289-the-only-recipient-of-a-block-starts-with-the-split-100.md), The Only Recipient Of A Block Starts With The Split 100.
- Supersedes: [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md), Durations From The Files, Undo In The Bar, Paid Addresses First, And A Shorter Catalog Review.

## Context

A payment block lists the recipients of a feed, track or live item. A recipient has an address and a split. Different addresses can pay the same wallet. The editor changes one payment block at a time. In People, the user can change one wallet in more than one feed in Review. Studio sends no keysend payments and requests no invoices.

## Decision

### Pick and add recipients

1. The release and track editors share one recipient picker for **Add a recipient** and **Change…**. See [ADR 0374](0374-interface-components.md) items 22, 26 and 29.
2. The picker uses the People lists in [ADR 0332](0332-people.md) item 86. One person or payee selection fills the form. A payee is a recipient from a feed or track that Studio read into the collection. The Music Index search of [ADR 0374](0374-interface-components.md) items 29, 30 and 34 to 37 uses the `payment_routes` of a feed or track.
3. **Add to People** shows on an open recipient and on a payee row in the picker. It requires an address that no person holds. **Add to People** makes a person from the recipient. See [ADR 0332](0332-people.md) item 7 for the replacement of saved recipients.
4. Only **Copy from a Feed** uses check boxes to select multiple recipients. Each add appends the selected recipients and keeps all existing recipients. A copy keeps each fee mark. The picker needs the network only for Music Index.
5. When an add leaves the block with one recipient, its split starts at `100`. This applies to an add from the form and to a copy from Music Index. The row, share bar, checklist and Review agree on 100 %.

   The function `startSplits` in `crates/api/ui/recipients.js` gives this edit aid only for one add to an empty block. The user can change the value. **Undo** removes the add. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 14 and [ADR 0375](0375-undo-and-changed-fields.md) items 3 to 5.
6. An add to a block that has recipients, or an add of two or more recipients, gives each new recipient an empty split. Studio takes no split from a source feed. A split in a feed that Studio reads stays as it is. This also applies to an empty split of the only recipient.
7. On Payments, **+ Add a recipient** opens the form without adding an empty block to the draft. **Add a Recipient** in the feed check or checklist does the same. **Give This Track Its Own Recipients** does the same when the release has no recipients. **Add the Recipient** saves the new block and its first recipient in one edit. Closing the form without a recipient leaves the draft unchanged. On the feed page, "This feed has no recipients." shows again.

### Edit and display splits

8. An open recipient has the field "Split", the "Fee" check box, the address actions and **Remove**. The menu "Split as" offers "Shares" and "Percent", with "Shares" as the initial value. The mode stays only in the open row. The feed always holds shares.

   The line below the fees names each fee and says that it comes out of the payment. See musicindex ADR 0075 R-VALUE-5 item 7. See [ADR 0374](0374-interface-components.md) item 29 for the position of **+ Add a recipient**.
9. Below "Split", "Shares" shows "{percent} of this block", for example "25.0 % of this block". "Percent" shows "{shares} shares of {total}", for example "25 shares of 100". The field hint is "A recipient gets its shares divided by the total shares of the block." See [ADR 0369](0369-review-and-write.md) item 57.
10. In "Percent", the field shows the recipient's percentage rounded to a whole number. The user enters a whole number from 1 to 99. An invalid entry shows "Type a whole number from 1 to 99." and changes nothing.

    On Enter or when focus leaves the field, Studio gives the recipient the entered number of shares. Studio scales all the other shares, with the fees, as the core function `scale` does. The total becomes 100. When each other share is zero, `scale` keeps these shares at zero, and the total is the entered number. Review shows each changed split.
11. The field error "Give a split." replaces the other value for an empty split. The row meter and percentage show "—", even for one recipient. With one recipient and a split, "Percent" shows 100 in a read-only field. Its hint is "One recipient gets each payment."

    The share bar gives one recipient 100 % as musicindex ADR 0075 R-VALUE-5 item 5 specifies.
12. The editor shows non-fees first, then fees, with the largest split first in each group. A row sorts after focus leaves it, so it stays in its position while the user types or selects its controls. A change to "Fee" moves the row between groups only after focus leaves it. The row stays open. The share bar uses the row sequence. The rows have no move buttons or position menu.
13. At draft save, the core sorts each changed block by split, largest first, with fees after non-fees. Equal splits keep their sequence. An unchanged block keeps its sequence in the feed when its screen sequence differs. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 15 and 25.
14. The Simplified view of Review matches recipients by address, custom key and custom value. A position change gives no row. A moved recipient shows only changes to its values. The Detailed view shows its moved lines.
15. In the Simplified view, a new or removed payment block shows one row for each recipient. The label is "Added: {name}" or "Removed: {name}". A recipient without a name uses its title from Payments. A block without recipients keeps its single change row.

    The row text is "{address} · {type} · {percentage}". A node address uses its short form. The type uses the menu text. A fee adds " fee" after the percentage.

    When a user adds or removes one recipient in an existing block, the label is the recipient name. The text is "{verb}: {address} · {type} · share {split}". See [ADR 0369](0369-review-and-write.md) items 6 to 8, 10 and 11 for the views.
16. The summary of each recipient or fee shows the node address in monospace in the short form of musicindex ADR 0076 R-ADDRESS-1. An LNURL address or an address with `@` shows in full, with an end ellipsis when the row is too narrow. Hover text, **Copy** and the edit field give the full address. Below 760 px, the address goes below the name with an ellipsis when needed. The meter and percentage stay on the first line.
17. The share bar folds only parts below 5 % into "Other", with a total of at most 10 %. It shows at most 20 named parts plus "Other", so the user can see each part. At that limit "Other" can hold more than 10 %. One remaining part keeps its name.
18. The legend names the three largest parts in the sequence of the bar. It then gives the count and total share of the remaining recipients. The list names each recipient. These display rules change no split or feed.

### Address row menus

19. Each wallet address row on a person page has only one button, the address menu. Its items are **Make Default**, **Edit** and **Copy**, in that sequence. The default address omits **Make Default**. **Copy** requires an address. **Remove Wallet** stays a button for the wallet, outside the address row.
20. The row uses one menu control in both layouts. The wide button reads **Actions**. The narrow button is circular and uses the Lucide icon `ellipsis`. On Touch, the icon button has the default target of 44 px.

    The two forms share one accessible name that identifies the row, for example "Actions for hey@getalby.com". The label excludes the text character "…". See [ADR 0374](0374-interface-components.md) item 59 and musicindex ADR 0026 R-ELLIPSIS-1, ADR 0080 R-ACT-2 item 2 and ADR 0068 R-TARGET-1.
21. The wallet address row shows its label, its address and one status line for the use count and the **Default** tag when applicable. The node address uses the short form of musicindex ADR 0076 R-ADDRESS-1. Hover text and **Copy** give the full address. An LNURL address shows in full.
22. The feed and track editors use the same address row component and menu control as People. The menu has **Change…**, **Copy** and **Add to People**, in that sequence when available. **Copy** requires an address. **Remove** is a destructive button below the address row because it removes the recipient. A feed recipient has no **Make Default**.

### Fee values and feed words

23. `FeeReading::of` in `crates/core/src/feed/value.rs` removes space from the ends of the fee text and ignores letter case. The values `true`, `1` and `yes` identify a fee. The values `false`, `0`, `no`, empty text and a missing attribute are known and identify no fee. Each other value is unknown and counts as no fee. The core uses this function in `is_fee`.

    The UI function `isFee` in `crates/api/ui/recipients.js` applies the same rule. It removes spaces at both ends and ignores letter case.
24. The feed check gives one `unknown_fee` Warning for each recipient with an unknown value. It examines channel, item and live item value blocks and their value time splits. The finding has no repair.

    Its title is "{name} has an unknown fee value". Its reason is "The fee value is “{value}”. Studio reads it as not a fee. Apps can read it in a different way."

    For a value in an item, the reason names the item, because one recipient can occur in many items. For example, "The fee value of track 1 “Tide” is “maybe”." A podcast gives "episode 1", and a live item gives "the live show" with its title.

    The sheet "Feed Check" shows the Warning. The user can correct the fee on Payments. See [ADR 0388](0388-feed-check.md) items 9 and 11.
25. No fee value removes a recipient. A save keeps the source fee text until the user changes the fee of that recipient. Review, the wallet sheets and recipient sorting use the interpreted value.
26. Studio takes its shown feed words from `../musicindex/docs/glossary.md`. Studio keeps no other word list. A new shown word or name in a file has a glossary row before release. See musicindex ADR 0087 R-WORD-12 and R-WORD-13.
27. Studio keeps its own feed reader as musicindex ADR 0101 R-FEED-6 item 3 permits. The reader accepts the two namespace URIs of R-FEED-3 with any prefix. It applies R-FEED-4 item 5 to `fee`.

### Wallet identity and provider

28. A wallet is the node key with the custom key and custom value that receive payment. A `node` recipient gives those attributes. An `lnaddress` recipient gives them through its keysend lookup. Two recipients with the same wallet are one payee. A Lightning address without a `found` result remains its own recipient.
29. The core keeps the result of a Lightning address lookup in `keysend_lookups`. The record holds the node key, custom pair, result status and request time. The statuses are `found`, `none` and `failed`. A response with no keysend data, such as 404 or status `ERROR`, gives `none`.
30. The recipient list has each address, custom key and custom value combination one time. The name and type come from the most recent read or save. In "Payees with no person", the recipient picker lists each address of each wallet entry. The person row uses the default address of [ADR 0332](0332-people.md) item 86.
31. After each feed read and write, the collection keeps its recipients in `feed_recipients`. A recipient leaves the list when no feed in the collection has it. Recipient addresses are public. The tables `feed_recipients` and `keysend_lookups` hold no secret. See [ADR 0362](0362-vault-and-keys.md) item 21 for secret data.
32. `GET /recipients` gives one entry for each wallet with its key, most recent name, number of feeds and addresses. It gives each address, its type and, for each Lightning address, its lookup status. The wallet count is the union of the feeds that pay its addresses. It uses the same model as the operation feed list, from the draft or, with no draft, the library copy.
33. The wallet key is a `RecipientKey`. It uses the node key and custom pair when available. With no node key, it uses the Lightning address and its custom pair. The `recipients/uses` and `change-sets` routes take this key. The core finds matching `node` recipients and each `lnaddress` recipient whose lookup gives the key.
34. `GET /recipients` gives the provider of each node address, or null. A domain identifies a provider when two or more Lightning addresses of that domain in the collection resolve to the same node. The condition requires different custom values. One lookup cannot name a provider, because an address can resolve to a personal Alby Hub node. The alias of a node is evidence for the table. The displayed name is a domain.
35. The shared node table names `03b6f613e88bd874177c28c6ad83b3baba43c4c656f56be1f8df84669556054b79` as `fountain.fm` and `030a58b8653d32b99200a2334cfe913e51dc7d155aa0116c176657a4f1722677a3` as `getalby.com`. A table entry requires lookup evidence or the node alias from the Lightning network graph. See [ADR 0383](0383-catalog-and-overview.md) items 113 and 154 for the closed Alby node and its warnings.

### Lightning address lookups and suggestions

36. `GET /recipients` returns stored results and sends no lookup. The value editor uses these results and makes no lookup. A recipient of type `lnaddress` with status `none` shows the hint of [ADR 0332](0332-people.md) item 84.
37. `POST /recipients/lookups` takes its due addresses from the same recipient list as the GET route. It finds them with the workspace lock, sends requests without the lock and stores the results with the lock. It returns `{ "checked": n }`, where `n` is the number of addresses requested. With no due addresses or no keysend scheme, it sends no requests and returns `{ "checked": 0 }`.
38. An address with no result is due. A `found` or `none` result is due after one day. A `failed` result is due after one hour. Requests run in parallel, with a limit of 5 seconds each. A failed request keeps the preceding result.

    The core requests keysend data over HTTPS at each Lightning address domain. The provider sees the request and receives no user data. All lookup requests and relay connections follow [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 60 to 66.
39. People shows the people before `GET /recipients` answers and shows the parts that need recipients when it answers. People and the person page then send `POST /recipients/lookups`. If `checked` is more than 0, they read `GET /recipients` again and update the wallet rows. If the POST request fails, the page stays unchanged and shows no error.
40. When a user saves a person or a change from its linked page, Studio requests lookups for only the addresses that the save adds. The payment operation checks the selected address through `check_lnaddress` before the core runs. See item 46.
41. For a wallet with a node key, the core can suggest a Lightning address. A suggestion must resolve to the wallet's node key and custom pair. The first source, Collection, gives Lightning addresses of recipients in the collection with a name that matches a name of the wallet.
42. The Nostr source reads `lud16` from the newest kind 0 profile for each key of `profiles::feed_keys` in feeds that use the wallet. Keys with a name that matches the wallet come first. The core reads at most 8 keys in one relay request. See [ADR 0378](0378-credits-and-nostr-keys.md) item 28 for the lookup relays and [ADR 0332](0332-people.md) items 23 to 25 for suggestions on a person page.
43. The Provider source tries each name of the wallet at each domain from `keysend::provider_of`. It takes the part before `@` when the name has this character. It converts the name to lowercase and removes diacritics and invalid characters. For example, "Øystein" gives "oystein" and `ann@fountain.fm` gives `ann`. A name with no usable character gives no guess.
44. Each time the sheet opens, the core sends at most 16 lookup requests and one relay request for suggestions. Each lookup has the 5-second limit. If the wallet has a Lightning address, the core sends no suggestion request.

    The collection stores no lookup of a guess. The core excludes an address that the wallet has in the collection. Each suggestion gives its sources in the sequence Collection, Nostr, Provider. The suggestion route refuses a recipient with no node key.
45. **Use the LNURL Address** starts with the wallet's Lightning address when it has one and sends no suggestion request. With no Lightning address, it sends `POST /recipients/lnaddress-suggestions`.

    With suggestions, the "LNURL address" menu selects the first suggestion. It shows only the addresses and the last option "Other address". "Other address" shows the text field. The hint identifies the selected address's sources, for example "Studio found this address at the node provider". With no suggestion, the sheet shows the text field and the hint "Studio found no LNURL address for this wallet."
46. Before the core applies **Use the LNURL Address**, a fresh lookup must give the wallet's node key and custom pair. This applies to typed and suggested addresses. If the lookup does not match, the core refuses the change set and gives the cause. The user can use **Change Address**.

### Wallet rows and pages

47. A wallet row opens the wallet page. It shows the name as its title and the feed count at the right. A wallet with no name has the title "No name". Each address appears only on its own line, which names its type. The editor summary rule of [ADR 0373](0373-editor-pages-and-fields.md) item 17 does not apply.
48. The lines use the type words of [ADR 0332](0332-people.md) item 83. A node with a custom value includes "· account {value}" with or without a provider. The custom value distinguishes accounts of one shared node. A node without a custom value has no account part. A node key in the row uses musicindex ADR 0076 R-ADDRESS-1.

    Below the name, the wallet page shows the same address lines with the full node key. Only the operation sheets list the feeds of the wallet.
49. The row shows paid addresses first. In the paid group, the Lightning addresses come first. Unpaid addresses follow. When the wallet has a paid address, an unpaid Lightning address reads "Can use {address}". An unpaid node address and an address outside the wallet row keep their usual words.
50. When the wallet has an unpaid address, each paid address line ends with "· {n} feeds pay this" or "· 1 feed pays this". The count comes from `feeds` on each address of `GET /recipients`. The wallet page head uses the same sequence. This sequence does not change **Use the LNURL Address**.
51. For the position of People and its fold "Payees with no person", see [ADR 0373](0373-editor-pages-and-fields.md) items 1 and 2, [ADR 0386](0386-the-inbox-and-link-requests.md) item 7 and [ADR 0332](0332-people.md) item 37.
52. A person row opens the person page. Only the operation sheets list feeds with check boxes. Each sheet gives one check box for each feed below its fields. Each check box starts selected. Each wallet operation row gives the feed type, "Channel" when applicable, the track count and the live item count. **Use the LNURL Address** uses the scope and count of [ADR 0383](0383-catalog-and-overview.md) items 113 and 154.
53. An unlinked wallet's "Change your feeds" section offers **Change Address**, **Rename**, **Use the LNURL Address**, **Add to All Releases** and **Remove from Feeds**. **Use the LNURL Address** requires a node key. See [ADR 0332](0332-people.md) items 26 and 80 for a person's operations and the wallet section.

### Operations on recipients

54. **Change Address** and **Add to All Releases** require a type. The core refuses an operation with no type. "Type" is the first recipient field and has no empty option. The menu lists "LNURL Address" first, then "Node Address". The fields and their labels follow [ADR 0388](0388-feed-check.md) items 53 and 54.
55. Each address field starts with the wallet member of its type, if available. **Change Address** starts with a node member if available. **Add to All Releases** starts with a Lightning address if available. With no member of the preferred type, the other type is the start value. These start values are edit aids.

    Each field keeps its text when the user changes the type. The operation uses only the fields of the selected type. See [ADR 0388](0388-feed-check.md) item 54.
56. **Change Address** sets one address for the wallet. In each selected feed, it replaces the address, custom key, custom value and type of each matching recipient. Each split and other attribute stays the same.
57. **Rename** changes only the `name` of each matching recipient in the selected feeds. A feed in which each matching name is already the new name gives **Not changed**.
58. **Remove from Feeds** removes each matching recipient from its value blocks in the selected feeds.
59. **Add to All Releases** adds one address to each value block of each selected release of a level. The user selects the artist or label and enters a percentage from 1 to 99 before the recipient fields. The menu includes each publisher feed. This includes a feed with the role `hosting`. The core lists releases of that level, with each release selected at first. It excludes publisher feeds from the scope.

    A level includes the selected publisher feed and all feeds below it through `child_ids`. The core lists each release of these publisher feeds one time. See [ADR 0383](0383-catalog-and-overview.md) items 45 and 46 and [ADR 0332](0332-people.md) items 26, 77 and 80.
60. An operation applies to each channel, item and live item value block in scope. This includes podcast episodes. The operation keeps each value time split unchanged. See [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) item 25.

    Recipient operations exclude batch edits of other fields, such as OP3 and "Hide from apps". They leave one-way links unchanged. They never create a second value block in a channel or item. A publisher feed can be in scope for operations other than **Add to All Releases**. See [ADR 0378](0378-credits-and-nostr-keys.md) item 12 for the rule against copying recipients between a publisher feed and its releases.
61. Changes to a person and the effect of **Rename** and **Discard** on the person follow [ADR 0332](0332-people.md) item 29.
62. **Add to All Releases** gives the new recipient `p` shares for a selected percentage `p`. It scales the other non-fee splits to a total of `100 − p` and keeps their relative shares. The core rounds to integers and gives the remainder to the largest split.
63. **Remove from Feeds** scales the remaining non-fee splits to the non-fee total before removal and keeps their relative shares. A block with a non-fee total of 100 keeps that total. The core uses the same rounding rule as for an add.
64. The calculations are core feed rules as defined in [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 13. The operations keep each fee split.
65. **Use the LNURL Address** replaces each matching `node` recipient in the selected feeds with `type="lnaddress"` and the chosen address. It clears `customKey` and `customValue` and keeps `name`, `split` and `fee`. A feed with no matching node recipient gives **Not changed**.
66. When an operation puts an `lnaddress` recipient into a block with `method="keysend"` or with no method, the core writes `method="lnaddress"`. An unchanged block keeps its bytes. This method follows the specification example and MSP 2.0. An edit in the editor does not change the method.

### Review, write and discard a change set

67. The core applies an operation to the selected feeds as one change set. **Changed** means the core put the change in the draft. **Not changed** gives a cause. For example, the block can already have the recipient or the proposed new address. The feed can have no value block, or each split in the block can be a fee split.

    An unwritten change in another open change set also gives **Not changed**. This prevents a discard from restoring a draft over another change set.
68. The operation uses the existing draft when there is one. If the feed has no draft, the core makes one.
69. The collection keeps the change set and each feed's draft from before the change. It keeps them until all changed feeds are written or the user discards the set. The write of the last changed feed deletes the change set. A set with no unwritten changed feeds is closed. Starting a change set deletes closed sets.
70. **Discard** restores each draft from before the change byte for byte and removes each draft that the change set made. It skips a feed that the user has since written or whose draft the user has since discarded. A feed that a later Catalog step changed after a write gets the draft from before that step. For kept links in Catalog moves, see [ADR 0383](0383-catalog-and-overview.md) item 92.
71. Review lists the outcome for each feed. A changed feed opens its diff, and the first changed feed starts open. The diff also shows edits from an earlier draft. The primary button of each sheet reads **Review in N Feeds**. The Review bar keeps **Write N Feeds** and **Discard** in view at each scroll position. See [ADR 0332](0332-people.md) item 79.
72. Review shows each changed feed that Studio cannot write and gives the cause. For example, a feed has no file host or the vault is locked. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 19 for a read-only feed and [ADR 0365](0365-file-host-connectors.md) item 44 for the signer controls.
73. **Write** sends each writable feed in sequence through `pipeline::write_draft`. Each write uses the ID of the feed's diff shown in Review. Review shows each feed's status during the write. A release comes before its linked pages. For a `manual` file host, the user uploads the files. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 13 and 28.
74. A failed write or conflict stops only that feed. Each unwritten draft remains and the change set stays open. See [ADR 0369](0369-review-and-write.md) items 2 to 4 for the conflict rule.
75. Each write uses the feed announcement rules in [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 15 to 26.
76. A change set requires the user's vault. The scope of a feed grant follows [ADR 0364](0364-connected-apps-and-grants.md) item 34.
77. A change set can also hold a file host move. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 91 to 94 for its host operations and their removal on discard.

### Collection pages and feed checks

78. The Overview search follows [ADR 0383](0383-catalog-and-overview.md) items 29, 30, 39, 40, 146 and 148. Overview and People use the shared `SearchField` component. A list page search follows that ADR's item 43. Where the list page offers "Search releases", no matching row gives "No release has “{text}”." The search does not change the page address, sort or view.
79. The narrow root and the left panel use the destination sequence and bottom controls of [ADR 0373](0373-editor-pages-and-fields.md) items 1, 2, 4 and 5.
80. One tap opens the feed page at a narrow width. The stack and the page menu that opens the outline follow [ADR 0373](0373-editor-pages-and-fields.md) items 7 and 29 and [ADR 0376](0376-shell-navigation-and-page-fit.md) items 39, 44, 50 and 54.
81. The first-run library sheet has **Choose Folder…** adjacent to the path field in the desktop app. The selected path fills the field. Other shells offer only the field. See [ADR 0384](0384-library-and-file-operations.md) items 4 and 55 and [ADR 0376](0376-shell-navigation-and-page-fit.md) items 97 to 99 for the picker route and start folder.
82. The release kind and the option "From the tracks" follow [ADR 0381](0381-the-start-and-the-add-pages.md) items 39 and 40.
83. For **Read the Durations**, its result, one draft edit and the file read limits, see [ADR 0388](0388-feed-check.md) items 80 to 85.
84. For no notice after a Catalog change and the count and **Review** in the bar, see [ADR 0383](0383-catalog-and-overview.md) items 95, 96 and 120. For Catalog **Undo** with no **Redo**, see item 99 of that ADR and [ADR 0375](0375-undo-and-changed-fields.md) item 22.
85. The two Catalog Review groups, release folds, page types and `catalog_changes` follow [ADR 0383](0383-catalog-and-overview.md) items 97 and 153. An artist change is a change of place. A release row adds the type from `kind_shown` after its title, for example "Neon Diner · Single". Without `kind_shown`, it shows only the title.

## Rejected Options

- A browser text field with a suggestion list hides the choices until the user types.
- Wallet suggestions from Music Index need a Stophammer route that finds a recipient.
- An unlimited list of share bar parts can make each part too narrow.
- A full legend duplicates the recipient list.
- Sorting only on the screen leaves other apps with the sequence in the file.
- Sorting each block on save changes blocks that the user did not edit.
- A picker that lists only recipients in feeds excludes new payees.
- Replacing existing recipients on import can remove payees the user wants to keep.
- An empty split for the first new recipient leaves the feed with no split number.
- Showing an error in the share bar conflicts with musicindex ADR 0075 R-VALUE-5 item 5.
- Shares alone omit the percent edit.
- A fixed share in a change set can change the total.
- A zero share in a change set requires an edit of each feed.
- Adding `S × p / (100 − p)` while keeping the other shares does not give a block total of 100.
- Applying operations only to the channel can leave a track paying the recipient that the operation replaced.
- Skipping each open draft can require the user to write unrelated drafts first.
- Automatic inheritance from a publisher feed has no basis in Podcasting 2.0.
- A fallback address on a recipient has no supported attribute.
- Two blocks for two methods have no defined selection rule.
- A match on the recipient name alone cannot prove that two addresses pay the same wallet. The user can keep more than one wallet on a person. Studio gives no manual link between addresses outside a person.
- A blocking lookup can delay People for 5 seconds.
- Sending lookups in the GET route can make other requests wait.
- A timer can send requests when no page needs them.
- The table `feed_recipients` alone lacks fee flags and draft recipients.
- UI grouping alone cannot count the union of feeds from their models.
- A switch to disable keysend lookups has no effect on access to public feed addresses. The request carries no user data.
- Naming a provider from one lookup can label a personal node as a shared node.
- An explorer request adds a network step and can give the name "klnd0" for Fountain.
- An operation to replace a Lightning address with its node key duplicates **Change Address**. The node key can stop working when the provider changes it.
- A status filter adds toolbar controls.
- A bottom tab bar changes each narrow page.
- Opening the outline first adds a tap before the feed page.
- A duration button on each track requires one action for each file.
- A Catalog change notice above the bar can cover the page. A notice below the bar can move it.
- Putting all Lightning addresses first can put an unpaid address above the address that a feed pays.
- A flat Review list loses the groups of releases by artist.

## Open Points

- On `studio.musicindex.org`, check that a Fountain node recipient with a known account name gets its Fountain address as a suggestion.
- On `studio.musicindex.org`, check that the Fountain and Alby addresses each join their matching node recipient. The Strike address stays separate. Make sure that the Fountain node shows its provider name. Make sure that a node with no known provider shows its key.

  Select **Use the LNURL Address**. Write one feed. Make sure that the hosted file has `type="lnaddress"` and `method="lnaddress"`. See [Operator human checks](../runbooks/operator-human-checks.md), B3.
- Open Review for a change set that needs a signer on a relay host. Connect with **Connect a Signer** and verify that **Write** writes each feed. [Operator human checks](../runbooks/operator-human-checks.md)
- On a release and a track, examine the recipient address menu. Make sure that **Copy** puts the full address on the clipboard.
- Examine a wallet with paid and unpaid addresses in the People list and in the wallet page head. Finding 56 records the open visual check. [UI findings](../reviews/2026-11-23-ui-findings.md)

## How This Decision Is Checked

- `crates/core/src/keysend.rs` checks response parsing, refresh timing, result retention, provider detection, guess collection and confirmation that a guess pays the same wallet.
- `crates/core/src/pipeline.rs` checks sort order and unchanged blocks. `crates/core/src/review.rs` checks the field diff of a reordered recipient. `crates/core/tests/feed_reader_rules.rs` checks fee interpretation, warnings and preservation of the fee text. It reads `https://podcastindex.org/namespace/1.0` with prefix `pi` and `https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/1.0.md` with prefix `ns`.
- `crates/core/tests/change_set.rs` checks wallet operation results, LNURL attributes and method, use of earlier drafts, and byte-for-byte discard. `crates/api/src/tests.rs` checks recipient lookups, the workspace lock, suggestions and refusal without a node key, continued writes after a refusal and folder start paths.
- `crates/core/src/change_set.rs` checks Change Address, Rename, Remove and Add in value blocks.
  It checks scaling, rounding and preservation of fee splits.
  It checks that LNURL conversion removes the custom pair and keeps the name, split and fee.
  `crates/core/tests/change_set.rs` checks that a level lists each release one time.
- `crates/core/tests/corpus.rs` checks that recipient operations include podcast episodes and keep the bytes of each value time split.
- `crates/api/src/tests.rs` compares the wallet's feed count with the feeds from `recipients/uses`. It also checks a recipient that only a draft has.
- In `crates/api/ui-tests/`, `recipients.test.mjs` checks split display and percent arithmetic, start splits, fee interpretation, bar parts, wallet address lines, suggestion fields and wallet forms. `people.test.mjs` checks the picker rows and the shared address row menus. `values.test.mjs` checks that the add paths wait for the first recipient before saving a block. `review.test.mjs` checks the payment block rows in Review.
- In `crates/api/ui-tests/`, `people.test.mjs` also checks the sequence by split and the recipient form fields for each address type. `split-mode.test.mjs` checks integer scaling, the percentage, the total and the scaling of fees. It checks that a split that is not a number stops the change. It examines the source for split labels and hints.
- `crates/api/ui-tests/recipients.test.mjs` checks that the next feed can start after the first write fails. It checks each feed's status and the retry state.
- In `crates/api/ui-tests/`, `feedcheck.test.mjs` checks the duration row and the draft model update. `undohistory.test.mjs` checks the Catalog Undo controls. `movepages.test.mjs` checks Catalog Review grouping and types. The current owners give the other feed check and Catalog checks.
- In `crates/api/ui-tests/`, `people-lookups.test.mjs` checks the POST request and the refresh decision for a positive count, zero and a failed request. It examines the page source for separate recipient loading and calls to `refreshLookups` that let the page continue. `release-search.test.mjs` checks title matching, case, the shared component and a search with no rows. `narrow-root.test.mjs` checks the stack and menu placement. `release-kind-label.test.mjs` checks the option label and the first-run folder button. `crates/core/src/feed.rs` checks the kind for zero, one and more tracks.
- `crates/core/tests/corpus.rs` checks that XML, feed model and JSON round trips keep the source bytes. The checks `bash tools/gate.sh` and `cargo test -p studio-api` must pass.
- Test requests go only to hosts on the computer. Use the local test servers of [ADR 0365](0365-file-host-connectors.md) item 58. Review feed rules as [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 21 specifies. For a diff that adds a shown feed word, verify that the shared glossary has its row.
- At 1280 px and at 390 px with touch, add a recipient, change its address and check sorting, the fee line, and the split modes. Check an empty split and the address menu on a release and a track. Check **Copy**, **Add to People** and Escape. Check the first add and closing the form without saving. Check the recipient and Review rows in Light and in Dark. Examine the share bar at 1100 px and 390 px.
- Examine People and the person page after lookups at 1280 px in Light and 390 px in Dark. Examine **Use the LNURL Address** with and without suggestions in Light and in Dark. Use touch at 390 px. The desktop first-open check passed on 2026-11-14. The full address hover check passed on 2026-11-15.
- At 1280 px and 390 px, examine the collection search with and without matches. Examine the narrow root, feed navigation and a new release with no track. Check the duration read, Catalog Undo, paid wallet rows and Catalog Review. Verify the fit at 390 px and 761 px.
- In People, examine a wallet with two addresses, a shared provider node and a node with no provider. Open the wallet page and each operation sheet at desktop width and at 390 px in Light and in Dark. Examine the two address types in **Change Address**. Check the missing keysend details hint. Check Review during a write with one failed feed. Use `$edges()` to check the group edges.
- The operator checked the first-run folder selection in rc.27 and the typed start folder in rc.28. Both checks passed. [rc.27 human check](../reviews/2026-11-19-rc27-human-check.md) · [rc.28 human check](../reviews/2026-11-20-rc28-human-check.md)
- See Open Points for the recipient clipboard check, live lookups and a wallet with an unpaid address.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0097 | 1: 41. 2: 41, 42, 43. 3: 44. 4: 44. 5: 45. 6: 46. 7: 38. Consequences: 42, 44, 45. |
| ADR 0133 | 1: 17. 2: 17. 3: 17. 4: 17. 5: 18. 6: 18. |
| ADR 0144 | 1: 8, 22. 2: 1, 2, 4. 3: 3. 4: 12. 5: 13. 6: 13. 7: 14. 8: 16. |
| ADR 0201 | 1: 36. 2: 39. 3: 37, 38. 4: 37. 5: 37. 6: 39. 7: 40, 46. 8: 40. 9: 37. |
| ADR 0207 | 1: 1. 2: 2. 3: 28, 30. 4: 31. 5: 3. 6: 2, 4. 7: 2, 4, 5, 6. 8: 51, 79. 9: 32, 51. 10: 47, 48, 52. 11: 53. 12: 56. 13: 57. 14: 58. 15: 52, 56, 57, 58. 16: 59. 17: 60. 18: 59, 60. 19: 61. 20: 62. 21: 63. 22: 64. 23: 64. 24: 67. 25: 68. 26: 69. 27: 70, 77. 28: 71. 29: 72. 30: 73. 31: 74. 32: 75. 33: 76. 34: 28. 35: 29. 36: 36, 37, 38. 37: 28. 38: 33. 39: 30, 32. 40: 47, 48, 49, 50. 41: 48, 50. 42: 56, 57, 58. 43: 55, 59. 44: 53, 65. 45: 41, 42, 43, 44, 45, 46. 46: 66. 47: 54, 55, 59. 48: 36. 49: 34. 50: 35. 51: 28, 34, 48. 52: 70, 77. 53: 19. 54: 19. 55: 20. 56: 20. 57: 20. 58: 21. 59: 19. 60: 3, 22. Consequences and invariants: 4, 30, 31, 38, 60, 62, 64, 70, 73, 75 and How This Decision Is Checked. Non-goals: Context, 28, 42, 60, 66. |
| ADR 0223 | 1: 8. 2: 9. 3: 10. 4: 11. 5: 78. 6: 78. 7: 79. 8: 80. 9: 78. 10: 81. 11: 82. 12: 82. Consequences: 10, 80, 82. |
| ADR 0244 | 1: 23, 27. 2: 24. 3: 25. 4: 26. Context: 27. Consequences: 24, 25, 26. |
| ADR 0289 | 1: 5. 2: 6. 3: 5, 6. 4: 6. Invariant: 5. Consequences: 5, 6, 11. |
| ADR 0290 | 1: 83. 2: 83. 3: 83. 4: 83. 5: 83. 6: 83. 7: 84. 8: 84. 9: 84. 10: 84. 11: 49. 12: 49. 13: 50. 14: 50. 15: 85. 16: 85. 17: 85. 18: 85. 19: 85. 20: 85. |
