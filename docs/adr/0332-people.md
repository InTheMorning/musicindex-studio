# ADR 0332: People

- Status: Accepted
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). On 2026-12-12 the orchestrator session asked for this consolidation before the acceptance of ADR 0330, which changes item 36. This ADR makes no new decision. It restates each live rule of ADR 0278, with each change from a subsequent ADR.
- Changed by: [ADR 0386](0386-the-inbox-and-link-requests.md) item 7, on 2026-12-23. It restates the change of the archived [ADR 0356](../archive/adr/0356-the-inbox.md) item 6, on 2026-12-21. It restates the change of the archived [ADR 0330](../archive/adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md) item 6 of 2026-12-12. Item 36: the bottom group starts with **Inbox**, then People.
- Changed by: [ADR 0386](0386-the-inbox-and-link-requests.md) items 42 to 44, on 2026-12-23. It restates the change of the archived [ADR 0334](../archive/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md) items 11 to 15, on 2026-12-12. Item 37: a row of "People" shows markers for its pages in place of "Linked to {feed}".
- Supersedes: [ADR 0138](../archive/adr/0138-the-names-of-a-wallet-address-and-the-correction-of-a-wrong-key.md), The Names Of A Wallet Address And The Correction Of A Wrong Key. Items 55, 82, 83 and 85 restate its live rules.
- Supersedes: [ADR 0278](../archive/adr/0278-people.md), People.
- Uses: [ADR 0377](0377-recipients-wallets-and-splits.md) for the change sets and the wallets. [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) for the feed rules. [ADR 0363](0363-the-server-sign-in-and-sessions.md) for the network policy. [ADR 0373](0373-editor-pages-and-fields.md) for the entries. [ADR 0379](0379-the-page-of-a-person.md) for the places and the data at rest.
- Uses: musicindex ADR 0075 R-VALUE-5 (musicindex `bf58554`) for the shares method of item 62.
- Uses: these current ADRs own a part of the People area. This ADR names each one at its item. [ADR 0378](0378-credits-and-nostr-keys.md) (the usual role), [ADR 0374](0374-interface-components.md) (the pickers), [ADR 0374](0374-interface-components.md) (the sheet layout), [ADR 0374](0374-interface-components.md) (the button order), [ADR 0377](0377-recipients-wallets-and-splits.md) (the lookups), [ADR 0379](0379-the-page-of-a-person.md) (the page of a person, its links and its sheets).
- Uses: [ADR 0376](0376-shell-navigation-and-page-fit.md) items 93 to 96 (the tabs of the page of a person) and items 17 to 21 (the rows of the panel footer).
- Uses: [ADR 0378](0378-credits-and-nostr-keys.md) (the fill of an open credit), [ADR 0376](0376-shell-navigation-and-page-fit.md) items 61 to 70 (the tiers).
- Uses: [ADR 0379](0379-the-page-of-a-person.md) items 6, 32, 78, 89 and 92 (the button words, the key in the credits of a feed, a suggestion with no person and the tab Profile). [ADR 0374](0374-interface-components.md) items 68 and 71 (the word "release"). [ADR 0378](0378-credits-and-nostr-keys.md) items 39 to 42, 46, 47 (one list of Nostr keys and its migration).
- Restates: [ADR 0378](0378-credits-and-nostr-keys.md) items 39 to 43 in items 9, 30 and 65. [ADR 0373](0373-editor-pages-and-fields.md) items 62, 63 and 65 in items 30 and 44 to 46. [ADR 0379](0379-the-page-of-a-person.md) items 6, 94 and 95 in items 44 and 71. These ADRs stay current for their other items.

## Context

- People exists so that a user can join the scattered identities of one person: the payees, the credits, the Nostr keys and the support links of the feeds. The [People module design note](../research/2026-11-01-people-module-design-note.md) gives the jobs J1 to J11 and the answers of the operator of 2026-11-01.
- ADR 0278 consolidated ADR 0270 on 2026-11-29. [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) and [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) then changed it. Thus ADR 0278 had three "Changed by" lines.
- The proposed [ADR 0330](../archive/adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md) changes item 36, and that change needs a fourth "Changed by" line on ADR 0278. The global decision of 2026-11-14 permits three. This ADR is the one current ADR for People, and ADR 0330 changes this ADR.
- Each item keeps its number of ADR 0278. Thus items 1 to 97 keep the numbers of ADR 0270, and items 1 to 88 keep the numbers of ADR 0203. A code comment that cites "ADR 0203 item N", "ADR 0270 item N" or "ADR 0278 item N" cites item N of this ADR.
- [ADR 0374](0374-interface-components.md) items 68 and 71 give the words of items 61, 68 and 69: "Release" for the channel of a music feed, and "release" as the release word. Items 61, 68 and 69 use these words, as `releaseWord` in `crates/api/ui/people.js` does.
- [ADR 0376](0376-shell-navigation-and-page-fit.md) keeps the item numbers 1 to 134 of the archived ADR 0277 and ADR 0305. Thus each citation of "ADR 0277 item N" in ADR 0278 is "ADR 0376 item N" here.
- The superseded ADRs keep their context, their alternatives and their checks. They are in `docs/archive/adr/` for research. The item map at the end of this ADR gives the new item of each old item.

## Decision

### The Module

1. The core has the module `people`. It keeps the people of the collection of one user. It has no feed rule and no HTTP server code ([ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)).
2. `people` writes no feed. A change of a feed from a person is a change set of [ADR 0377](0377-recipients-wallets-and-splits.md). Each feed writes through `pipeline::write_draft` with the ID of its own diff.
3. A value from a person is a start value in a feed. The feed keeps its own copy, so a change of a person does not change a feed. This is an edit aid ([ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)).
4. The module serves the desktop shell and the server shell. On the server, each user folder has its own collection, and thus its own people ([ADR 0363](0363-the-server-sign-in-and-sessions.md) item 4).
5. The collection keeps the people and their links in tables of their own. The tables hold no secret.
6. The core keeps an index of the credits of each feed, as `feed_recipients` keeps the recipients ([ADR 0377](0377-recipients-wallets-and-splits.md) item 31). It has the name, the role, the group, the information address and the `npub` of each credit. Equal credits of a feed give one row of the index. It also has the places of each credit: the channel, and the GUID, the number and the title of each item. The index of the places keeps the split of each place. The core refreshes the indexes after each read and each write. A run that applies a change refills them from the library copies ([ADR 0379](0379-the-page-of-a-person.md) item 90).
7. A migration made one person from each saved recipient, with its name and its wallet. After the migration, `saved_recipients` has no row.

### A Person

8. A person has a name, a nickname, a usual role with a usual group ([ADR 0378](0378-credits-and-nostr-keys.md) item 19), a list of pictures and a list of websites. Each list has one default value ([ADR 0379](0379-the-page-of-a-person.md)). The nickname is empty at the start. Items 31, 34, 45, 92 and 93 give its rules.
9. A person has these links. The user makes each link:
    - Wallets. A wallet keeps the identity of [ADR 0377](0377-recipients-wallets-and-splits.md) item 28, and the keysend lookup links its addresses. A wallet is in a maximum of one person.
    - Nostr keys, in the `npub` form. Each person has one list of Nostr keys, in `person_keys`. Each key of a person is in that list and only in that list. A credit with a key of the list is a credit of the person (item 53, [ADR 0378](0378-credits-and-nostr-keys.md) item 39).
    - Credit names. A credit name is a name, with no website and no key. Its identity is the normal name. A credit of a feed with that normal name is a credit of the person ([ADR 0378](0378-credits-and-nostr-keys.md) item 39).
    - Support links, each with a label and a URL.
    - Links to publisher feeds that the person is part of. A person can have many ([ADR 0379](0379-the-page-of-a-person.md)).
    - Links to artist and label pages ([ADR 0379](0379-the-page-of-a-person.md)).
10. A person has a default address. It is one address of one of its wallets. The first address of the first wallet is the default until the user selects **Make Default** ([ADR 0379](0379-the-page-of-a-person.md)).
11. An artist or a label is its publisher feed, not a person.
12. The core gives a wallet of a person its type from its address, at each write and at each read. An address with `@` is a Lightning address, and each other address is a node key. A form cannot store a node key as a Lightning address (the [local use findings](../reviews/2026-11-06-local-use-findings.md), finding 19).

### Suggestions

13. The core suggests people from the index of the recipients and the index of the credits. A suggestion groups the credits with one normal name (task 063, Words). Credits with equal normal names join one suggestion. This applies to a credit with an information address, a credit with an `npub` and a credit with neither.
14. When two or more different `npub` values have one normal name, each `npub` makes its own suggestion, because they can be two people. The credits of that name with no `npub` then make one more suggestion.
15. A credit with an `npub` and no name makes a suggestion of its `npub`.
16. A payee joins the suggestion of its normal name. When a name has more than one suggestion (item 14), the payee joins the suggestion with no `npub`. When that suggestion does not exist, the payee joins each suggestion of its name. A payee also joins through the wallet of a payee that joined by name.
17. The identity of a suggestion is `name:{normal name}`, or `npub:{npub}` for a suggestion of item 14 or item 15. A dismissal from before 2026-11-01 with a different identity does not hide the new suggestion.
18. A suggestion gives the number of feeds with a credit and with a payee. Its evidence lists `SameNpub` when the suggestion has one `npub`. It lists `SameName` when a payee joined by name, and `SameWallet` when a payee joined through a wallet.
19. The core makes no person and no link without the user. The user selects the items of a suggestion in the sheet of items 38 to 42.
20. The core gives no suggestion for an item that is already a link of a person.
21. **Hide This Suggestion** makes the core keep a dismissal, and the suggestion goes from the list. A suggestion that gets a new item comes back by itself. The core gives the hidden suggestions: each dismissed suggestion with no new item. **Show Again** removes the dismissal at once. It changes no person and no feed.
22. The core gives the places of each role of a suggested credit.

### The Lightning Address Of A Nostr Profile

23. For each Nostr key of a person, the core reads the `lud16` of the newest kind 0. It uses the lookup relays of [ADR 0378](0378-credits-and-nostr-keys.md) item 28. It then makes the keysend lookup of [ADR 0377](0377-recipients-wallets-and-splits.md) item 29.
24. The address is a suggestion on the page of the person, with the result of the lookup. The user adds it to a wallet, or hides it with **Dismiss**. The collection keeps each dismissed address for that person, and the address does not come back. The collection keeps no lookup of a suggestion that the user did not add, as [ADR 0377](0377-recipients-wallets-and-splits.md) item 44 says for a guess.
25. Each request follows the network policy of the shell ([ADR 0363](0363-the-server-sign-in-and-sessions.md)).

### The Operations Of A Person

26. The change set of [ADR 0377](0377-recipients-wallets-and-splits.md) has the operations of a person. The core applies each one to the selected feeds:
    - **Use This Address**: each recipient of each wallet of the person becomes the selected address. The `name`, the `split` and `fee` stay. Two recipients of the person in one block then merge into one recipient, with the sum of the two splits. A fee recipient and a recipient with no fee do not merge.
    - **Rename**: the new name replaces the `name` of each recipient of the person, the name of each credit of the person, or both. The user selects them.
    - **Add to All Releases**: the core adds items to each release of a publisher feed. An item is the default address with a percentage, a credit with the usual role and the usual group, or a support link. The user selects one or more items. A release that has the item already is "Not changed" for that item.
    - **Remove from Feeds**: the core removes each recipient of the person, each credit of the person, or both. The splits follow [ADR 0377](0377-recipients-wallets-and-splits.md) item 63.
    - **Correct**: the changes of item 71.
27. When an operation puts an `lnaddress` recipient into a block, the core writes the method of [ADR 0377](0377-recipients-wallets-and-splits.md) item 66.
28. These operations are feed rules. They are in the core ([ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)).
29. A change set does not change a person. Discard does not change a person. When the change set of **Rename** changes a feed, the core also changes the name of the person. **Rename** does not change the nickname.

### Add, Merge And Delete

30. The core adds the selected items of a suggestion to a person in one transaction. A conflict of one item adds no item. The sheet "Check: {name}", "More from your feeds" and "Add to a Person" use this transaction ([ADR 0378](0378-credits-and-nostr-keys.md) item 41). They put each key of a selected credit into the key list of item 9, and the name of the credit into the credit names. The transaction also adds each selected website and sets the default website. It changes no name, no picture and no default payment address of the person ([ADR 0373](0373-editor-pages-and-fields.md) items 62 and 63).
    - An item of these sheets is already in the person when the person has its credit name and its key. Studio compares the name with the credit names ([ADR 0378](0378-credits-and-nostr-keys.md) item 41), and the key with the key list.
31. A merge moves each link of the other person to this person, then deletes the other person, in one transaction. The name, the usual role, the default picture, the default website and the default address of this person stay. The other values go into the lists of this person, after its values ([ADR 0379](0379-the-page-of-a-person.md) item 24). This person keeps its nickname, or it gets the nickname of the other person when it has no nickname. The dismissed addresses of item 24 move to this person. A change set of the other person gets this person.
32. A merge changes no feed.
33. A delete removes the person and its links. It changes no feed. The items of the person can then come back as a suggestion, because they are no longer a link of a person (item 20).

### The Export

34. The route `GET /people/export` gives a JSON file of the people. Each link has its evidence and the time of the link. The evidence is the statement of the user, the keysend lookup or a Nostr signature. The file gives the nickname. The nickname holds no secret, so it stays plain at rest ([ADR 0379](0379-the-page-of-a-person.md) item 2). It gives the defaults in `img` and `href`, and the lists in `pictures` and `websites` with their sources ([ADR 0379](0379-the-page-of-a-person.md) item 24).
35. The export holds no secret. An import of people is not a part of this ADR. [ADR 0385](0385-collections-and-account-transfer.md) imports a full account.

### The People Destination

36. The bottom group of the left panel starts with **People**, with the Lucide icon `users`. The sequence is People, File hosts, Settings, then Lock Studio. On the desktop with the list of collections, the collection row follows Settings ([ADR 0376](0376-shell-navigation-and-page-fit.md) items 19 and 21). On a server, the row "Sign Out" follows "Lock Studio" or "Unlock Studio" ([ADR 0376](0376-shell-navigation-and-page-fit.md) items 17 and 21).
37. The People page shows these sections in this sequence. A section with no data does not show, but "People" always shows:
    - On a server, the line of [ADR 0379](0379-the-page-of-a-person.md) item 3.
    - A search field. It finds a person, an address or a key.
    - The buttons **Add a Person** (action), **Update from Linked Pages** (normal, [ADR 0379](0379-the-page-of-a-person.md) item 70) and **Export People** (normal). **Add a Person** opens the sheet of [ADR 0379](0379-the-page-of-a-person.md) item 74.
    - "Changes to write", with each change set that is not closed. A row shows the operation, the person or the wallet, and "N feeds to write".
    - The fold "Suggestions from your feeds". A row shows the name, the counts, for example "Credit in 3 feeds · Payee in 6 feeds", and one line with the evidence. With no person, this fold comes before "People". Else it comes after "People". The note of the fold is "Each name is a credit in your feeds. Add it to a person that you have. Make a new person only for a person that is not in the list."
    - "People". A row shows the picture, the nickname or the name, the usual role, "Linked to {feed}, {feed}" ([ADR 0379](0379-the-page-of-a-person.md) item 36) and the default address. The number of feeds is at the right. With no person, the section shows "No people yet. Check a suggestion above, or add a person."
    - The fold "Payees with no person". A row is a wallet of [ADR 0377](0377-recipients-wallets-and-splits.md) item 28, with the address line of item 83.
    - The fold "Hidden suggestions", with its count. It starts closed. Each row shows the suggestion as the list of suggestions shows it, with the normal button **Show Again**.

### The Sheet "Check: {name}"

38. A suggestion row opens the sheet "Check: {name}". When the collection has one person or more, its first field is the select menu "Person". The menu choices are "Select a person", then "A new person", then each person from A to Z. When the collection has no person, the sheet has no menu "Person". It opens in the state of "A new person" (item 42), with the field "Name", the menu "Link to an artist or label page", the items, **Make the Person** and **Hide This Suggestion** ([ADR 0379](0379-the-page-of-a-person.md) item 78).
39. With one person or more, the menu starts as follows ([ADR 0379](0379-the-page-of-a-person.md) item 78). When the name of a person or one of its credit names matches the name of the suggestion, the menu starts on that person. Two names match when they have the same match form of musicindex-lib (`fold_match_text`). Letter case and marks thus have no effect, and punctuation only separates words. An address, a Nostr key and a name with an empty match form use the normal name. Else it starts on "Select a person" (item 96).
40. With a person in the menu, the sheet lists each item of the suggestion. An item that the person has already shows "Already in {person}" and has no check box. Each other item shows "New" and starts with the selection of item 41. The primary button reads **Add 1 Item** or **Add N Items**, and it adds the items as item 30 gives.
41. An item with the normal name of the suggestion starts selected. An item with a different name in its feed starts not selected. A key with the warning of item 58 starts not selected.
42. With "A new person", the sheet has the field "Name" and the select menu "Link to an artist or label page" ([ADR 0379](0379-the-page-of-a-person.md) items 32, 36, 48 and 78), and the primary button reads **Make the Person**. The menu keeps one feed. Its placeholder is "None", and its hint is "The artist or label page of this person. Studio changes no feed." **Hide This Suggestion** (normal) stays in each state. The sheet changes no feed.
43. A credit row of the sheet has the release as its title, then one line for each role with its places, as item 54 gives.

### The Page Of A Person

44. The page of a person shows its sections in this sequence:
    - Identity: the head, with **Find a Page for {name}** (item 45).
    - Identity: "Profile", with the groups "Pictures", "Websites" and "Nostr keys", in this sequence ([ADR 0373](0373-editor-pages-and-fields.md) item 65).
    - Identity: the navigation row "Check your feeds". It always shows. There is no row "Credits" and no row "Payment addresses" ([ADR 0379](0379-the-page-of-a-person.md) item 6).
    - Identity: "Linked artist and label pages" ([ADR 0379](0379-the-page-of-a-person.md) items 6 and 32).
    - Identity: "Credits".
    - Identity: "Where this person is".
    - Content: "More from your feeds", then "Payment".
    - Details: "Support links".
    - Setup: "Change your feeds".
    - Limits: **Merge with a Person** and **Delete Person**.

    **Find a Page for {name}** is in the head ([ADR 0373](0373-editor-pages-and-fields.md) item 65). **Merge with a Person** and **Delete Person** stay at the bottom of the page. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 93 to 95 divide this sequence into tabs. The page keeps the changes of its fields as pending changes until **Save** ([ADR 0379](0379-the-page-of-a-person.md)). The nickname saves at once (item 45).

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
45. The head shows the picture, the nickname or the name with a pencil button, the role line and **Find a Page for {name}**. The role line holds the usual role, and each linked publisher feed with its type dot, its link and its role. It does not list the Nostr keys, because the group "Nostr keys" of "Profile" shows them. Each key there shows its profile (item 57), the result of its check, a copy button and **Remove** ([ADR 0373](0373-editor-pages-and-fields.md) item 65).
    - The head shows the nickname. With no nickname, it shows the name.
    - The pencil button has the accessible name "Change the Nickname". The button opens the sheet "Change the Nickname", with the field "Nickname" and the hint "Only Studio shows the nickname. Studio does not put it in a feed. A new credit uses the field Name in Credits."
    - **Change** in the sheet saves the nickname at once. The nickname is not a pending change, and the bar of the page does not count it ([ADR 0379](0379-the-page-of-a-person.md) item 15).
    - The save changes only the nickname. Each other pending change of the page stays pending. If the save fails, the sheet stays open and shows the error ([ADR 0379](0379-the-page-of-a-person.md) item 15).
46. "Linked artist and label pages" follows [ADR 0379](0379-the-page-of-a-person.md) items 31 to 39. "Credits" holds the field "Name" (item 93), the usual role, the fold of the credit names ([ADR 0379](0379-the-page-of-a-person.md) items 87 and 88) and **Add a Credit Name** ([ADR 0374](0374-interface-components.md)). The groups "Pictures", "Websites" and "Nostr keys" are in "Profile" (item 44, [ADR 0379](0379-the-page-of-a-person.md) items 16 to 24, [ADR 0373](0373-editor-pages-and-fields.md) item 65).
47. "Payment" has the default address on its own row ([ADR 0379](0379-the-page-of-a-person.md)), one group for each wallet, the `lud16` suggestion of item 24 with its lookup result, and **Add a Wallet** ([ADR 0379](0379-the-page-of-a-person.md)).
48. "Support links" has each link with **Remove** and **Edit**, and **Add a Support Link** ([ADR 0374](0374-interface-components.md) item 26).
49. "Change your feeds" holds one navigation row for each operation of item 26 except **Correct**. Each row has one line that says what the operation does. Its note is "Each operation shows the feeds and a review before Studio writes." The page has no operation button at its top, and no list of feeds with check boxes.
50. The last section has **Delete Person** (destructive) first, then **Merge with a Person** (normal) ([ADR 0374](0374-interface-components.md)).
51. **Delete Person** opens a confirmation sheet with the title "Delete {name} from People?" and the text "Studio deletes this person and its links. Studio changes no feed." The action button reads **Delete the Person**. The text is in `confirms.js`. After the delete, Studio opens the People page.
52. **Merge with a Person** opens the sheet "Merge with {name}", with the select menu "Person to merge", the links of the selected person, and the result. The merge follows items 31 and 32. These rules also apply:
    - The menu "Person to merge" starts on "Select a person". The links and the result show after a selection. **Merge the People** is disabled until the user selects a person.
    - Each row of a credit name tells where the name is a credit: the feed title and the role, for example "Credit name · Bloodshot Lies · Host". A name with credits in more than one feed tells the count, for example "Credit name · 3 feeds". The API gives these facts from the credits of the collection.
    - After a merge, the page of the person shows a notice "{other name} is merged into {name}." with the button **Undo**. The notice stays until the user leaves the page.
    - **Undo** puts back the other person, with its ID, and each row of the two persons that the merge moved, changed or deleted. The core does it in one transaction. An undo changes no feed (item 32).
    - The core keeps the undo data of the last merge only. It deletes the data at the next merge, and at each change of one of the two persons. An undo after that is refused with the text "Studio cannot undo this merge, because a person changed after it."
    - The undo data stays in the collection, so that it stays after a restart of Studio.
    - The undo omits the link to a feed that left the collection after the merge.
    - A merge and its undo also change the persons in the undo record of a removed feed. Thus the undo of the removal links the feed to the correct person, in each sequence of the two undo steps.
    - The migration of [ADR 0378](0378-credits-and-nostr-keys.md) items 46 and 47 and the step to schema version 77 ([ADR 0375](0375-undo-and-changed-fields.md) item 13) delete the undo data of the last merge. After such an update, Studio cannot undo a merge from before the update.

### More From Your Feeds

53. The section "More from your feeds" lists each item of the feeds that is not a link of a person and that matches this person:
    - a credit whose normal name is the name of the person or one of its credit names,
    - a credit whose `npub` is a key of the person,
    - a payee whose normal name is the name of the person or one of its credit names,
    - a payee whose wallet key is the wallet key of a wallet of the person.
54. A row gives the item, its feeds and the cause of the match. A credit row has the release as its title, or "N releases" for many releases, and then each line starts with the release. Each role has one line with its places, for example "Vocalist · track 3 "Night Song", track 5 "Low Tide"". The places give the first two places and "and N more". The name in the credit and the cause follow. A credit row with a Nostr key has the profile of the key as its title.
55. A credit row and a payee row have **Add to {name}** (action), which adds that one item as item 30 gives. `{name}` is the nickname of the person, else its name. On a narrow screen, the label can go to a second line ([ADR 0379](0379-the-page-of-a-person.md) item 89). A row with the key warning of item 58 has **Correct the Feeds**, which opens "Check your feeds", and **Add Anyway**, which adds the key. Both have the role action.
56. The section uses only the data of the collection: the index of the credits, the index of the recipients and the stored lookups. It makes no relay request.

### The Profiles Of The Keys

57. A Nostr key shows the profile name and the picture of its newest kind 0, and a copy button with the full `npub`. This applies in "Check: {name}", in "More from your feeds" and on the page of a person.
58. Studio compares the profile name of a key with the name of the person or of the suggestion, in the match form of item 39. When the profile name does not contain that name, the key has a warning. Such a key shows the warning "The profile name is not "{name}". Check this key." in the error color. A key with no profile shows no warning.

### Where This Person Is

59. The section "Where this person is" has one entry for each feed that pays or credits the person. One entry is open at a time ([ADR 0373](0373-editor-pages-and-fields.md)).
    - An entry can have a credit of the person with no key, and the person can have one or more keys. Then the entry has **Write the Key in N Credits…** (primary) before **Open the {release word}**. N is the number of credits of the person in that feed that have no key ([ADR 0379](0379-the-page-of-a-person.md) item 92).
    - The button opens the sheet "Correct the Feeds: {name}" of item 71 for that one feed. Only the change "Nostr key" starts selected. The review of the write stays ([ADR 0379](0379-the-page-of-a-person.md) item 92).
60. The summary line of an entry tells in words where the feed pays and credits the person, for example "Paid on the release and 12 tracks" or "Credited as vocalist on 2 tracks".
61. An open entry has one line for each place. The line names "Release" for the channel of a music feed ([ADR 0374](0374-interface-components.md) items 68 and 71), or the number and the title of the track. It gives the split of the person in that place, for example "15 % split", and the roles of the credits of the person in that place. The line of a place with a credit of the person that has no key ends with "no Nostr key" ([ADR 0379](0379-the-page-of-a-person.md) item 92).
62. The core gives the split of each place in percent, with the rule of musicindex ADR 0075 R-VALUE-5: each recipient gets its share in the total of the shares of all recipients, fee recipients included. The crate `musicindex-value` gives the arithmetic. When many addresses of the person are in one place, the split is their sum.
63. The row "Check your feeds" gives only the state of the check and the count of feeds: "N feeds need a correction" in the error color, or "Each feed is correct". It opens the page of item 64.

### Check Your Feeds

64. The page "Check your feeds" compares each feed of the person with the person. The core gives each feed a state and a list of findings:
    - A credit of the person has no Nostr key, or a key that is not a key of the person. The finding names the key, and the UI shows its profile name.
    - A credit of the person has a picture or an information address that differs from the value of the person. The core makes this check only when the person has the value.
    - A credit of the person has no role. Apps then show the credit as "Host".
    - A recipient of a wallet of the person does not use the default address. This finding is neutral, because the address pays the same wallet.
    - A recipient has the normal name of the person or of a credit name, but its wallet is not a wallet of the person.
65. A credit of the person has the normal name of the person or of one of its credit names. A credit with a key of the person is also a credit of the person, whatever its name ([ADR 0378](0378-credits-and-nostr-keys.md) item 39). The information address of the credit has no effect. Thus Studio finds a credit with a wrong key.
66. The page groups the feeds as "Needs a correction", "Not your default address" and "Correct". A finding, except the neutral one, shows in the error color.
67. A feed with a finding is a `details` entry ([ADR 0373](0373-editor-pages-and-fields.md)). A feed in "Correct" is a row that opens its editor page. The summary line of an entry gives the title, the type and the count, for example "Album · 2 credits differ". One entry is open at a time.
68. The open entry shows one block for each finding. A block gives:
    - The place: "Channel", or the title of each item with the credit, for example "Track 3 · Neon Diner". More than three places give the first two and "and N more".
    - The kind of the value and the role of the credit, for example "Credit · Vocals · information address".
    - Two lines: "In the {release word}" with the value of the feed, and the name of the person with the value of the person. An example is "In the release" ([ADR 0374](0374-interface-components.md) item 71). A missing value is "None".
69. The entry ends with **Use {name}'s Values** (primary) and **Open the {release word}**. The first button opens the sheet of item 71 for that one feed. The second button opens the editor page of the feed. The release word is "release", "playlist", "artist page" or "label page" ([ADR 0374](0374-interface-components.md) items 68 and 71).
70. The core gives each finding with its values and its places. The UI calculates no difference. The check uses only the data of the collection, and makes no request to a relay or to a wallet. The UI resolves the profile names of the shown keys, as item 57 gives.

### Correct The Feeds

71. The page has **Correct N Feeds** (primary), which opens the sheet "Correct the Feeds: {name}". The sheet lists the changes with check boxes, then each feed with its changes. The primary button reads **Review in N Feeds**. The sheet shows a change only when the core finds a place for it in the selected feeds. A change with no place has no row ([ADR 0379](0379-the-page-of-a-person.md) item 94). Each change has a line that names its action in neutral words, with no count ([ADR 0379](0379-the-page-of-a-person.md) item 95):
    - "Nostr key": "Put their Nostr key into each credit". Each credit of the person gets the key of the person. A person with more than one key gets the menu "Key".
    - "Payment address": "Pay their default address in each payment". Each recipient of a wallet of the person uses the default address, as **Use This Address** does.
    - "Picture": "Put their picture into each credit". A person with no picture has no row "Picture".
    - "Website": "Put their website into each credit".
    - "Role": "Give their usual role to each credit with no role". The credit gets the usual role and its group.
    - "Replace other addresses named "{name}"": each payee of the name gets the default address. The line gives the number of these payments and the default address. It ends with "Select this only when that address is yours too." This change starts not selected, because it changes who gets the payment.

    Operator choice (2026-12-11, finding 155, restated from [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) item 15): a feed is a selected feed until the user clears its row. A change thus keeps its row after the user clears the change. Item 94 of ADR 0379 gives the result of the core, and item 18 gives the key warning. Items 19 and 21 give the place lines of a feed row and the sheet with no change.
72. The correction is the operation **Correct** of item 26. A feed with no change after the selected corrections is not in the list.
73. The operation keeps the role of each credit that has a role, because one person can have a different role in each release.

### The Sheets Of The Operations

74. Each sheet of an operation lists the feeds of the person with check boxes, below its own fields. Each check box starts selected. A feed row shows the type and the places, the line "Pays {address}", and the line "Credited as {role}". Thus no operation button is disabled because no feed is selected.
75. **Use This Address** has the select menu "Address", with each address of each wallet of the person.
76. **Rename** has the field "Name", and the check boxes "Payment name" and "Credit name". Both start selected.
77. **Add to All Releases** starts with one line: "Studio adds {name} to each release of the artist or label that you select." Then it has:
    - The select menu "Artist or label".
    - The check boxes "As a payee", with the field "Percentage", "As a credit" and "Support link".
    - One line with the result, for example "10 releases · 7 get the payee · 7 get the credit · 3 have both already".
78. **Remove from Feeds** is the name of the button and the title of the sheet. The sheet has the check boxes "Payee" and "Credit".
79. The primary button of each sheet reads **Review in N Feeds**. The review keeps **Write N Feeds** and **Discard** at its top, and the bar keeps them visible at each scroll position.

### A Payee With No Person

80. The page of a wallet with no person has the section "Person", with the navigation row "Add to a Person". The row opens a sheet with the menu "Person", as item 38 gives, and item 97 gives its start state. The operations of the wallet are in a section "Change your feeds", as item 49 gives. In **Add to All Releases**, the recipient details are in one collapsed entry.

### The Words

81. A UI text says "changes" for a change set. Examples are "Changes to write", "Discard These Changes?" and "Discard the Changes".
82. A type menu has the items "LNURL Address" and "Node Address". A field that edits the custom value of a node is "Account". The custom key keeps its name "Custom key", with a hint.
83. A line of an address reads "LNURL address {address}", "{provider} node · account {value}", or "Node address {key}".
84. The hint of [ADR 0377](0377-recipients-wallets-and-splits.md) item 36 reads: "Studio found no payment details for this address at {domain}. Some apps cannot pay it."
85. No UI text shows an XML attribute, such as `method="lnaddress"`. The feed values do not change: a feed keeps `type="node"`, `type="lnaddress"` and `method="lnaddress"`.

### The Pickers

86. The sheet of a recipient has the layout of [ADR 0374](0374-interface-components.md) and [ADR 0377](0377-recipients-wallets-and-splits.md). Its lists are "Your people", then "Payees with no person". A person row shows the nickname or the name and the address that it adds, which is the default address. A selection fills the form. [ADR 0377](0377-recipients-wallets-and-splits.md) items 5 and 6 give the start split of an added recipient.
87. The sheet "Add a Credit" has a list of the people. A person row shows the usual role and the Nostr key. A selection fills the form with the name, the usual role and the usual group of the person. It also fills the default picture, the default website and the key.
88. The sheet "Add a Support Link" has a list of the support links of each person. A selection fills the form.

### The Suggestions Of A Linked Page

89. Each page suggestion has **Add**: the picture, the website, the Nostr key, each wallet that matches and each row of the fold "N other recipients". The suggestion of a picture and of a website shows the source line of [ADR 0379](0379-the-page-of-a-person.md) items 18 and 21, and its accessible name is "Add {value}". **Add** puts the picture or the website into the list of the person, and the default does not change ([ADR 0379](0379-the-page-of-a-person.md) items 20 and 68).
90. The button of [ADR 0379](0379-the-page-of-a-person.md) item 70 is **Add All Suggestions**. It stays below the rows of the linked pages.

### Add A Person

91. The sheet "Add a Person" follows [ADR 0379](0379-the-page-of-a-person.md) items 74 to 76. The field "Name" searches the list "Already in People" while the user types. The search starts after two characters. It finds the name, the nickname and the credit names of each person. With no match, the list has no row.

### The Nickname And The Name

92. The People list and the title bar of the page show the nickname. The pickers of items 86 to 88 also show it. With no nickname, they show the name.
93. The field "Name" in "Credits" is the official name. Its hint is "Studio puts this name in a new credit." Studio uses the name in each credit and in each payment name. The match of [ADR 0379](0379-the-page-of-a-person.md) item 61 also uses the name. Studio does not use the nickname for these.

### The Update Sheet

94. Each row of the sheet "Update from Linked Pages" shows the value that it adds. A picture shows a small picture and its address. A website and a wallet show their address. This applies [ADR 0379](0379-the-page-of-a-person.md) items 71 and 72. Items 71 and 73 of that ADR give one check box for each value, and its items 20, 72 and 73 give the source line of each value.

### The Fill Of An Open Credit

95. After **Fill From a Feed** fills fields of an open credit, a line below the row names the filled fields, for example "Filled from Music Index: Picture address". The line stays until the next edit of the credit. See [ADR 0378](0378-credits-and-nostr-keys.md) item 21.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.

### A Suggestion With No Person Selected

96. This item applies when the collection has one person or more. With "Select a person" in the menu "Person" of the sheet "Check: {name}", the sheet shows the menu and **Hide This Suggestion**. The primary button reads **Add the Items** and is disabled. The other fields show after a selection. With no person in the collection, the sheet opens as item 38 gives ([ADR 0379](0379-the-page-of-a-person.md) item 78).
97. The sheet "Add to a Person: {name}" of a payee (item 80) follows items 38, 39 and 96 ([ADR 0379](0379-the-page-of-a-person.md) item 78). Its primary button with no selection reads **Add the Wallet** and is disabled.

## Alternatives Considered

The archived ADRs keep the alternatives of each decision. This ADR adds none, because it makes no new decision.

- Keep ADR 0278 and add a fourth "Changed by" line. Not chosen: the global rule permits three.

From ADR 0278:

- Keep ADR 0270 and add a fourth "Changed by" line. Not chosen: the global rule permits three.
- Restate also the People rules of [ADR 0272](../archive/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) and [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md). Not chosen: each of those ADRs also states rules outside the items of ADR 0270, for example the fold "Credited as" of [ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md). This ADR restates each change to an item of ADR 0270 and names the ADR at that item.

From ADR 0270:

- Restate also the People rules of the ADRs of the "Uses" lines, for example [ADR 0112](../archive/adr/0112-a-credit-role-comes-from-a-list.md), [ADR 0192](../archive/adr/0192-add-a-person-has-the-layout-of-the-other-pickers.md), [ADR 0196](../archive/adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) and ADR 0217. Not chosen: each of those ADRs also states rules outside the People area, or it has fewer than four changes. This ADR names each one at its item. Item 52 restates ADR 0217 items 12 to 17, because ADR 0217 changed ADR 0203 item 52.

From ADR 0182:

- Keep **Use** and change "Not used". Not chosen by the operator: **Add** tells what the button does.
- One row of buttons below the head, with **Merge with a Person** and **Delete Person** (variant B of the mockup). Not chosen by the operator: a destructive button at the top is easy to click by mistake.
- One name only, with the pencil on the field "Name". Not chosen by the operator: the operator wants a short name in Studio and the official name in a credit.

From ADR 0218 (T6):

- Studio starts on a person that shares a wallet, a key or a website. Not selected. It needs new matching in the core, and a wrong guess adds items to the wrong person with no undo.
- A better note only. Not selected. The fastest path still makes a new person.

## Consequences

- One ADR gives the People area. A reader finds each item here, or at the item of a named current ADR.
- Each item keeps its number of ADR 0278, of ADR 0270 and, for items 1 to 88, of ADR 0203. A code comment that cites one of these ADRs with an item number cites that item of this ADR. The update of these comments is open.
- The core keeps a nickname for each person. The user sees the linked pages before the suggestions that they give (from ADR 0182).
- Each new person from a suggestion needs one more click when a person exists: the selection of "A new person" (from ADR 0218 and [ADR 0272](../archive/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) item 7).
- A key from each form goes into the one key list of the person ([ADR 0378](0378-credits-and-nostr-keys.md)). `GET /people/export` gives no key in a credit name.
- A subsequent change to People changes this ADR with a "Changes" line. After three changes, a new current ADR replaces this ADR.

## Non-Goals

- A link of a person across the collections of two users.
- An import of people from a file or from a different application.
- One credit entry with many roles.
- A display rule for the support links in musicindex.org and HitIt. Each of those apps needs its own decision, and a shared rule needs a record in `../musicindex`.

## How This Decision Is Checked

Mechanical. The tests of the archived ADRs enforce these items. The tests of ADR 0217, [ADR 0379](0379-the-page-of-a-person.md), [ADR 0374](0374-interface-components.md), [ADR 0378](0378-credits-and-nostr-keys.md) and [ADR 0373](0373-editor-pages-and-fields.md) also enforce them. This ADR adds no test:

- `crates/core/src/people.rs`: the migration, the wallet limit, the suggestions (items 13 to 22), the operations (items 26 to 29), and add, merge and delete (items 30 to 33). It also examines the merge undo (item 52), the check and the correction (items 64 to 73), and the places (items 6 and 62). The nickname saves and loads, a merge keeps the nickname of item 31, and the export gives the nickname (items 8, 31 and 34). It also examines the key list and the credit names (items 9 and 30, [ADR 0378](0378-credits-and-nostr-keys.md) items 39 to 42, 46, 47).
- `crates/core/src/collection.rs`: the migration gives each person an empty nickname (item 8), and an upgrade adds the table of the merge undo (item 52). The migration of [ADR 0378](0378-credits-and-nostr-keys.md) items 46 and 47 moves each key out of the credit names and deletes the undo data (items 9 and 52).
- `crates/api/src/tests.rs`: the export (items 34 and 35), the routes of the hidden suggestions and of **Show Again**, and the nickname of the API (item 8).
- `crates/api/ui-tests/people.test.mjs`: the sections of the People page (item 37), the rows, and the sheet "Check: {name}" with its start state (items 38, 39, 96 and 97). It also examines the lines of "Where this person is" and of "More from your feeds", and the words (items 81 to 85). It also examines the nickname and the name (items 45, 92 and 93) and the page suggestions (items 89 and 90). It also examines the list "Already in People" (item 91), the rows of the update sheet (item 94) and the line after a fill (item 95).
- `crates/api/ui-tests/people.test.mjs` also examines the changes of [ADR 0272](../archive/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) and [ADR 0374](0374-interface-components.md). It examines the sheet with no person (items 38 and 96), the rows of the tab Profile (item 44) and **Add to {name}** (item 55). It also examines **Write the Key in N Credits…**, "no Nostr key" (items 59 and 61) and the release word (items 60, 61 and 69).
- `crates/api/ui-tests/pages.test.mjs`: the sequence and the tiers of the page of a person (item 44).
- `crates/api/ui-tests/confirms.test.mjs`: the delete sheet (item 51).

Visual: no new visual check. The archived ADRs give the visual checks of their items.

Human: no new human check. The human check of ADR 0182 passed on 2026-11-12 (task 118). The operator linked a person to a page on Music Index and gave a nickname. A new credit got the official name. The human checks of [ADR 0272](../archive/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) and [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md) are in those ADRs.

## Item Map

The map gives the item of this ADR for each item of ADR 0278. "Changed" names the subsequent ADR that gave a change to the item. ADR 0278 has its own item map for ADR 0270.

| Old item | New item |
| --- | --- |
| ADR 0278 items 1 to 8 | 1 to 8 |
| ADR 0278 item 9 | 9 (changed: ADR 0279 item 1, a credit name is a name) |
| ADR 0278 items 10 to 29 | 10 to 29 |
| ADR 0278 item 30 | 30 (changed: ADR 0281 item 14, the selected websites, and ADR 0279 item 3, the name compare) |
| ADR 0278 items 31 to 43 | 31 to 43 |
| ADR 0278 item 44 | 44 (changed: ADR 0281 items 15 and 18, ADR 0294 item 1, the section "Profile" and its rows) |
| ADR 0278 item 45 | 45 (changed: ADR 0281 items 16 and 17, the head lists no key) |
| ADR 0278 item 46 | 46 (changed: ADR 0281 item 18, the contents of "Credits") |
| ADR 0278 items 47 to 64 | 47 to 64 |
| ADR 0278 item 65 | 65 (changed: ADR 0279 items 1 and 2, the match by name or key) |
| ADR 0278 items 66 to 70 | 66 to 70 |
| ADR 0278 item 71 | 71 (changed: ADR 0294 items 15 to 17, the changes with a place and their lines) |
| ADR 0278 items 72 to 97 | 72 to 97 |
| ADR 0278 Item Map | The rows of ADR 0270, ADR 0203, ADR 0182 and ADR 0218 resolve through the map of the archived ADR 0278 and the rows above |
