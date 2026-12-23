# ADR 0374: Interface Components

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0010](../archive/adr/0010-studio-uses-the-afterglow-direction.md), Afterglow.
- Supersedes: [ADR 0037](../archive/adr/0037-button-roles.md), Button roles.
- Supersedes: [ADR 0081](../archive/adr/0081-a-position-menu-sets-the-sequence-of-a-list.md), Position menu.
- Supersedes: [ADR 0123](../archive/adr/0123-one-type-of-value-has-one-picker.md), Shared pickers.
- Supersedes: [ADR 0134](../archive/adr/0134-a-ui-scale-and-larger-release-tiles.md), UI scale and release tiles.
- Supersedes: [ADR 0145](../archive/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md), Picker sheet layout.
- Supersedes: [ADR 0151](../archive/adr/0151-the-search-fields-read-the-shared-query-text.md), Shared query text.
- Supersedes: [ADR 0152](../archive/adr/0152-text-names-the-product-music-index.md), Music Index name.
- Supersedes: [ADR 0153](../archive/adr/0153-the-people-list-has-a-sort-and-names-sort-with-numbers.md), People sort and name sequence.
- Supersedes: [ADR 0154](../archive/adr/0154-the-search-fields-have-a-field-list.md), Search field list.
- Supersedes: [ADR 0155](../archive/adr/0155-the-sort-menu-names-both-directions.md), Sort directions.
- Supersedes: [ADR 0160](../archive/adr/0160-the-field-list-shows-the-placeholder-of-a-text-field.md), Search placeholders.
- Supersedes: [ADR 0168](../archive/adr/0168-a-search-sheet-keeps-its-field-still.md), Stable search field.
- Supersedes: [ADR 0171](../archive/adr/0171-a-closed-fold-is-a-row-and-enter-closes-the-field-list.md), Fold rows and Enter.
- Supersedes: [ADR 0172](../archive/adr/0172-a-list-is-one-tab-stop.md), Keyboard access to lists.
- Supersedes: [ADR 0193](../archive/adr/0193-a-destructive-button-is-the-first-button-of-its-row.md), Destructive button sequence.
- Supersedes: [ADR 0274](../archive/adr/0274-a-text-names-a-music-feed-a-release.md), Release text.

## Context

Studio uses the same interface components in its desktop and server shells. Users edit values, search for feeds, move through lists and confirm actions with these components. Studio follows the shared Music Index interface rules and specifies the behavior of its own screens.

## Decision

### Appearance and scale

1. Studio uses the Afterglow direction of musicindex ADR 0156 items 19 to 49. It uses the one-color logo mark, the light and dark themes, the blue accent and the sidebar layout. The detail hero uses glow and grain. The feed editor uses the compact header of [ADR 0305](0305-shell-and-navigation.md) item 54.
2. The shared rules apply to Studio directly. A change to a shared rule requires a superseding record in `../musicindex`. See musicindex ADR 0021, ADR 0022, ADR 0026, ADR 0028, ADR 0068, ADR 0080 and ADR 0085.
3. Studio uses the system font on Apple devices and self-hosted Figtree on other systems (musicindex ADR 0068 R-TYPE-1 item 4). Studio copies the brand files, fonts, Lucide icons and `tokens/tokens.json` from `../musicindex-assets` without changes (musicindex ADR 0022 and ADR 0032 R-DOT-2). The editor uses the same tokens as the other screens.
4. Musicindex ADR 0156 items 38 to 49 give the entity colors. Studio uses them only for entity types, and uses red as an entity color only for "live now". Studio also identifies the type by a sign other than color. For the error token, see [ADR 0362](0362-vault-and-keys.md) and musicindex ADR 0080 R-TOKEN-1.

   The Detailed view of Review uses the XML colors of musicindex ADR 0108 R-CODE-1 to R-CODE-4. The groups of Payments are "Recipients" and "Fees" (musicindex ADR 0085 R-WORD-2 item 2). For the **Payments** tab and page name, see [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 1 and 2.
5. Each function works from the keyboard. The profiles and target sizes follow musicindex ADR 0068 R-PROFILE-1, R-SCALE-4 and R-TARGET-1. Desktop has a default of 28 px and a minimum of 20 px. Touch has a default of 44 px and a minimum of 28 px.

   The keyboard focus ring is 2 px wide. A control with an accent fill or a focus fill has a 2 px gap that shows the page background. A check box keeps this gap in each state. The standard offset for other controls is 0 px (musicindex ADR 0073 R-FOCUS-2).
6. In each shell, Settings has the select menu "UI scale" with a mouse. The levels are "Extra small" (0.85), "Small" (0.92), "Medium" (1.0), "Large" (1.12) and "Extra large" (1.25). Medium is the default.
7. With touch, Studio hides "UI scale" and applies no scale factor. "Appearance" shows the check box of [ADR 0305](0305-shell-and-navigation.md) item 37.
8. The browser stores the level locally, as it stores the theme. Account data and exports exclude the level. CSS scales the full page. The page has no Tauri command for this (see [ADR 0305](0305-shell-and-navigation.md) item 134).

   The selected scale shows immediately. **Save** stores it on this computer. **Discard** or leaving Settings without a save restores the saved scale. See [ADR 0305](0305-shell-and-navigation.md) items 78 and 84.
9. Before the scale factor applies, Overview tiles have a minimum width of 140 px. Other release tiles have a minimum width of 200 px.

### Button roles and destructive actions

10. Each button with a text label has one role. Its class gives the role. Buttons, menu items, menu titles, tabs, segments, search scopes and window titles use title case. Other text uses sentence case. A name keeps its own form (musicindex ADR 0085 R-CASE-1).

    | Role | Class | Look | Use |
    | --- | --- | --- | --- |
    | Primary | `button primary` | Accent fill with an `--on-accent` label. The label color is `#0b0d13` in the dark theme and `#ffffff` in the light theme. | The most likely action. A sheet or page has at most one. Examples are **Write to the File Host** and **＋ Add 2 Tracks**. |
    | Action | `button action` | `--accent-on-tint` label on `--accent-tint` (musicindex ADR 0130 R-ACT-13) | Each other action that adds or changes something. Examples are **Copy to {host}**, **Use This Copy**, **Import Files** and **Scan the File Hosts**. |
    | Normal | `button` | Text label on a neutral fill | A selection with no change, such as **Cancel**, **Examine the Changes** or **Continue**. |
    | Destructive | `button destructive` | `--error` label on `--error-tint` | An action that removes or deletes. Examples are **Delete**, **Remove**, **Remove the Track** and **Discard the Draft**. |

    In a page header with a glow, the primary button uses `color.text` for the fill and `color.background` for the label (musicindex ADR 0045 R-ACT-7).

    For normal removal buttons on a person page, see [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md) item 4 and [ADR 0272](0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 2 and 3. For **Cancel the Delete** and **Discard the Draft** in deletion reviews, see [ADR 0299](0299-feed-moves-and-retirement.md) items 120 and 131.

    Text in the accent color uses `--accent-on-tint`. This includes text links, add rows, the collection row, the Review control "more" and the write state.
11. A destructive button cannot have the primary role. A button fill differs from the surface fill at each background level, subject to item 12. See [ADR 0305](0305-shell-and-navigation.md) items 55 to 60. Only an icon button can use the fill-free class `button quiet`. The class `button link` is for a link in text.
12. The accent and error tints have a light and a dark value. A destructive button uses a tint plate on a row, in a drop area, in a notice and in a page header with a glow.

    A tinted button or tag has an opaque plate in the plain surface color on a highlighted row. This includes a row below the pointer, a selected or changed row, a drop area during a drag and a notice with a fill. Musicindex ADR 0131 R-ACT-14 items 1 and 4 to 6 give the plate and its color.

    On a selected row or in a drop area during a drag, the tint can match the highlight. Only the text of the button or tag then shows.
13. Hover and press change only the alpha of the destructive tint, through `--error-tint-hover` and `--error-tint-pressed`. The alpha values are .10 at rest, .08 on hover and .07 during a press in the dark theme. In the light theme they are .06, .07 and .08. Studio uses no filter, which would change the label color. An alpha of .12 in the dark theme gives the label only 4.50:1 on `--level-3`.
14. In any horizontal row with a destructive button and other buttons, the destructive button comes first. When the row has a safe action, that action is the last button. This includes footers, bars, page and form `actions` rows, and list entries (musicindex ADR 0064 R-ACT-8). Text and select menus do not count as buttons. A narrow layout can move the text of a `.link-row` above its `.actions`, whose buttons remain in one horizontal row.
15. The space after the destructive button is 12 px larger than the space between the other buttons. In a sheet or dialog footer, the destructive button is at the left edge. The other buttons are at the right edge.
16. **Discard** in the Settings or person save bar follows the destructive order and keeps its normal role and color. See [ADR 0305](0305-shell-and-navigation.md) item 79, [ADR 0116](0116-the-page-of-a-person-has-save-and-discard.md) item 2 and musicindex ADR 0059 R-SET-3 item 2.
17. A destructive confirmation puts **Cancel** or **Keep Editing** last and gives it the first focus (musicindex ADR 0064 R-ACT-9 item 1). A primary confirmation, such as "Download this file first?", puts **Cancel** first and the action last. A pure function in `crates/api/ui/confirms.js` gives the order and first focus. `ConfirmHost` uses its result.
18. A destructive button has no `submit` type. Enter activates the focused button. In a destructive dialog or sheet, Enter starts the safe action when no button has focus (musicindex ADR 0064 R-ACT-9 item 2).

    Escape first closes an open field list or menu. A menu returns focus to its button. When the `dialog` element receives Escape, the sheet or dialog closes without an action (musicindex ADR 0064 R-ACT-9 item 3).
19. A destructive collection sheet puts the action first, then **Export First…**, then **Cancel**, which gets the first focus. The actions are **Replace Collection** and **Delete Collection**. See [ADR 0385](0385-collections-and-account-transfer.md) item 20 for the confirmation sheets. Enter in a field does not start the action.
20. Account deletion requires a typed confirmation and activation of **Yes, Delete the Account**. Enter in the confirmation field does not delete the account.
21. A row with two or more buttons, all destructive, shows one **Remove…** button. It opens a menu of those actions. A single destructive button alone in a row stays there (musicindex ADR 0064 R-ACT-10). R-ACT-11 covers vertical groups. R-ACT-12 covers buttons that replace saved choices.

    The menu rule is musicindex ADR 0080 R-ACT-3 item 2. Settings has no **Use Defaults** control. For the native quit dialog, see [ADR 0305](0305-shell-and-navigation.md) item 120.

### Reuse and layout of pickers

22. Each location that edits a value uses the picker for its type when Studio has one. A picker uses a search, lookup or list of choices to give a value. The core owns feed rules (see [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)).
23. For a Nostr key, `crates/api/ui/editor.js` exports `NostrRow`, `NostrKeyRow` and `NostrSheet`. `RoleMenu` in `crates/api/ui/app.js` uses the role list from the core (see [ADR 0378](0378-credits-and-nostr-keys.md) items 14 and 15). The recipient, credit and support link pickers use the People lists of [ADR 0332](0332-people.md) items 86 to 88. Date and time use `DateTimeField` ([ADR 0093](0093-dates-and-times-use-a-picker-in-local-time.md)). Duration uses `DurationField` ([ADR 0094](0094-a-duration-is-edited-as-minutes-and-seconds.md)).
24. If a location lacks the context that a picker needs, it uses its own field. The record of the location gives the reason. For example, the file picker needs the release folder, which the picture field of a person lacks. See [ADR 0372](0372-artwork-and-file-fields.md) item 20.
25. On the page of a person, **Add a Nostr Key** opens "Find a Nostr profile". A selection adds the key through `POST /people/{id}/keys`. The sheet hides the choices that put the profile name and picture in a feed. In "Add a Credit Name", the row "Nostr key" uses the same picker to set the form value. See [ADR 0378](0378-credits-and-nostr-keys.md) items 33, 35 and 39 to 40.

    In `peoplepages.js`, the credit name form uses `NostrKeyRow` and `NostrSheet`, the two parts of `NostrRow`. A link form of a person has no plain Nostr key field.
26. `PickerLayout` in `crates/api/ui/pickers.js` gives the layout of "Add a Recipient", "Add a Wallet", "Add a Credit" and "Add a Support Link". It also gives the layout of "Add a Credit Name" and "Add a Support Link" on a person page. The form comes first, then the row under "From Music Index", then the lists of values. Above 760 px, the form stays in view when the list scrolls. At 760 px or less, the form scrolls with the list.

    "Add a Person" uses this layout. See [ADR 0192](0192-add-a-person-has-the-layout-of-the-other-pickers.md) items 1 to 7. In a new feed form, the search row comes first. For a release, the search row comes after the parent card. See [ADR 0297](0297-find-on-music-index-in-an-add-form.md) item 2.
27. Each value list folds and shows its count. It starts closed with 6 rows or more.

    A selection replaces only the values that it supplies. This includes values that the user typed. Other fields keep their values. The selection adds nothing and keeps the sheet open. At 760 px or less, the sheet scrolls to the form.
28. Credits and support links each have one add row, "Add a credit" and "Add a support link". A new entry starts in its sheet. An open credit has no **Fill from a Person**. **Fill From a Feed** fills empty fields and offers **Replace** for different existing values. See [ADR 0378](0378-credits-and-nostr-keys.md) items 20 to 23.
29. **Copy from a Feed** in "Add a Recipient" selects multiple recipients and adds multiple rows. "Change the Address" uses **Fill From a Feed** to fill one form. **Add to People** in these pickers is only for a recipient, because the other sheets hold no payee. On Payments, "＋ Add a recipient" comes after the fees and the fee line.
30. The two routes for a search without a person are `GET /musicindex/search` and `GET /musicindex/values/{guid}`. **Fill From a Feed** and **Copy from a Feed** use the same search. It shows artist and label feeds first, then other feeds, through `SearchResults` in `crates/api/ui/pickers.js`. For the shared result row, see [ADR 0298](0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 16 and 17.
31. In an add form, one feed selection in **Fill From a Feed** fills the form. The user then adds the values. If the feed has multiple payment addresses, the sheet asks for one. If it has no value for the sheet, the sheet gives a notice and keeps the form values. Examples are "This feed has no payment address.", "This feed has no website." and "Music Index has no values of this feed."
32. In "Add a Credit", an artist or label feed fills "Name", "Picture address", "Website" and "Nostr". Another feed gives only the name of its artist and its picture. For the "Website" label, see [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) item 10. For the additional credit choices, see [ADR 0146](0146-link-words-already-marks-and-credit-edits.md) item 8. In "Add a Support Link", a feed gives its website address.
33. "Find a Nostr profile" keeps its own search and shows **Fill From a Feed** under "From Music Index". A selection uses the Nostr key of the feed. With no key it gives "This feed has no Nostr key." Its list "Your people" folds. See [ADR 0378](0378-credits-and-nostr-keys.md) items 33 to 35.
34. In **Copy from a Feed**, a recipient row gives a short address on one line. A known shared node gives the provider and the account, for example "fountain.fm node". The core derives the provider from its table and lookups (see [ADR 0207](0207-recipients-change-sets-and-wallets.md) items 49 to 51). Each row shows the share of the recipient in the source feed. Studio does not write the provider name into the feed. A new recipient gets no split from the source row (see [ADR 0207](0207-recipients-change-sets-and-wallets.md) item 7).
35. A recipient already in the list has no check box. For its full row, gray text and "Already in this list" tag with a check mark, see [ADR 0146](0146-link-words-already-marks-and-credit-edits.md) items 3 and 4.
36. In **Copy from a Feed**, the search runs as the user types and keeps its field in view. A feed result shows the picture, type word and artist. A fold for the tracks of the feed goes above the recipients. The footer shows the selection count only above 0.
37. Each search button and sheet title names its job. Each search of Music Index uses the shared result row. Each Music Index search row in an Add form, `PickerLayout` or the Nostr picker shows the `search` icon before its text. For page search results, see [ADR 0298](0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 1 to 12. For the group "In your collection" and pages that need a step, see [ADR 0350](0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 5 to 11.

    | Place | Button or row | Sheet title |
    | --- | --- | --- |
    | Copy recipients | Copy from a Feed | Copy from a Feed on Music Index |
    | Add or open a credit | Fill From a Feed | Fill this credit from a feed |
    | Add a support link in the editor or on a person page | Fill From a Feed | Fill this support link from a feed |
    | Nostr key | Fill From a Feed | Fill this Nostr key from a feed |
    | Recipient address | Fill From a Feed | Fill this recipient from a feed |
    | Wallet form of a person | Fill From a Feed | Fill this wallet from a feed |
    | Credit name of a person | Fill From a Feed | Fill this credit name from a feed |
    | Add a person | Fill From a Feed | Fill this person from a feed |
    | New release | Find a Release to Copy | Find a release to copy |
    | New artist page | Find an Artist Page | Find an artist page |
    | New label page | Find a Label Page | Find a label page |
    | New publisher page with role `hosting` | Find a Publisher Page | Find a publisher page |
    | New feed of type `publisher` with no role | Find an Artist or Label Page | Find an artist or label page |
    | New show | Find a Show to Copy | Find a show to copy |
    | New playlist | Find a Playlist to Copy | Find a playlist to copy |
    | Person without a linked page | Find a Page for {name} | Find a page for {name} |
    | Linked pages of a person | Link to Their Artist or Label Page | Link {name} to a page |
    | Search from the link step | Find a Page for {name} | Find a page for {name} |
    | Playlist tracks | Find Tracks to Add | Find tracks to add |
    | Recommended music | ＋ Find Music to Recommend | Find music to recommend |

    The role line of a person with a linked page uses **Find Another Page**. The search from the link step opens in the same sheet. See [ADR 0163](0163-one-sheet-finds-and-links-a-page-on-music-index.md) item 1 and [ADR 0294](0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) items 3 to 7.

    The embedded Add search has no title. When a separate `AddFindSheet` opens, the field "Name or feed address" (`add-find-query`) gets focus.

    In Recommended music, the filter can remove all feeds from a collection that has feeds. Then "My Releases" shows "Your collection has no other feed with a feed GUID."

### Search text, field list and sheets

38. The fields below read the shared query text of musicindex ADR 0049. That record gives the query rules and the rules for a field that an app cannot apply.

    | Search | Route | Start text |
    | --- | --- | --- |
    | The common form for **Fill From a Feed** | `/musicindex/search` | A value from the form, when supplied |
    | The recipient search **Copy from a Feed** | `/musicindex/search` | None |
    | First visit, "Or search Music Index by name" | `/search` | None |
    | Add form search | `/musicindex/search` | None |
    | Playlist and Recommended music picker, "Search Music Index" | `/search` | None |
    | **Find a Page for {name}** on the page of a person | `/people/{id}/musicindex` | The person's stored name |

39. Studio reads start text as plain words, even if a name includes a colon. The first edit makes it query text, even if the edit restores the start text. People list search and Nostr relay search always use plain text. The local People store and the relay do not have the query fields. See [ADR 0378](0378-credits-and-nostr-keys.md) item 33 for the Nostr search.
40. The core reads the text with `musicindex-search` and gives the result to the UI. The UI has no parser and loads no external script (see [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)).
41. Each field shows the message for a field error. A field error sends no index request. If a different cause prevents the request, Studio shows the note from the crate and gives no rows. It shows the note without the error style (musicindex ADR 0118 R-QUERY-8). A response that Studio cannot decode gives an error. Searches keep the relevance order from the index and send no sort, subject to the specified result groups.
42. The search of the page of a person searches artist and label feeds. Its field list excludes fields that give no request for that scope. When those fields prevent a request, the note names each field. A message that says no feed has the name requires a request with no rows. See [ADR 0163](0163-one-sheet-finds-and-links-a-page-on-music-index.md) item 1 for the sheet.
43. Each query field has the field list of musicindex ADR 0118 R-QUERY-7. The core uses `Library::Absent`, so `is:`, `playlist:`, `has:` and `in:` have no rows. `GET /musicindex/fields` takes the text and the cursor in UTF-16 code units. The core returns ranges in UTF-16 code units, and the UI replaces the specified range.
44. After the search pause, `artist:` gets names by prefix from `GET /musicindex/artist-names`, which uses `GET /v1/artist-names`. `release:` gets titles by prefix from `GET /musicindex/release-titles`, which uses `GET /v1/feeds/by-name`. The rows say "Artist on Music Index" or "Release on Music Index". For host and role capabilities, see musicindex ADR 0118 R-QUERY-7 items 2 and 6.
45. The list opens only when typed text gives a row. This can be the start of a field name, a value after `name:` or a field error. Focus, a click, a cursor move, an empty field and a term with no letters do not open it. Studio reads the rows again after a click or cursor move in an open list.
46. Each row has one line, with an ellipsis where text does not fit. The message of a field error or a failed request can wrap. The field uses the ARIA combobox pattern with a list box, options and an active descendant. The error is an option that cannot be selected. The field refers to the list box only when it shows. The list scrolls to keep the selected row in view.
47. The list opens with no selected row. Up and Down move the selection. A typed key or cursor move clears it. Tab or Enter inserts the selected row. Escape closes the list. With no selected row, Enter closes the list and starts the search or submits the form.

    The next letter opens the list again if the text gives a row.
48. The core supplies each field row with its placeholder if it has one. That row shows the values text followed by the example in the placeholder color. Other rows keep their examples. A click, Enter or Tab on a text field row inserts the token and its quoted placeholder. Studio selects the text between the quotes and starts no search until the next edit.

    The field list has no example queries from the index. Studio has no search help surface (musicindex ADR 0118 R-QUERY-11 and R-QUERY-21).
49. A search sheet opens at full height. Its top edge stays in place during typing, field list changes and result changes. The search field stays at the top of the body. The field list and the results scroll in the sheet. The floating field list can open above the field when there is less space below it. See [ADR 0163](0163-one-sheet-finds-and-links-a-page-on-music-index.md) items 12 to 14.

    This applies to each search sheet. Examples are "Find a page for {name}", "Link {name} to a page", "Copy from a Feed on Music Index" and "Find a Nostr profile".
50. The empty message appears only after a search for the current text completes with no rows. The feed search says "No feed on Music Index has this name." The person page search says "No artist or label feed on Music Index has this name." Enter can start the search. Typing can also start it. The message stays hidden while the field list is open.

### Folds and keyboard access to lists

51. The fold header follows musicindex ADR 0060 R-FOLD-1 and R-FOLD-2, with the chevron at the start (R-FOLD-3 item 1). The headers include all `PickFold` headers in `crates/api/ui/pickers.js`, such as "Payees with no person" and "Hidden suggestions". They include other `details.disclosure` headers that name parts of a page, such as "Feed facts", "Advanced", "Identity" and "Properties". One style in `crates/api/ui/styles.css` gives the form of each header.
52. Credit and value rows (`entry-row`) and recipient rows are expandable. The rows of "Where this person is" are also expandable. An expandable row has the chevron at the start. The left panel and the folders of the file picker are trees. A tree row has no trailing `›`.

    A row that opens a different page ends in `›`. A menu control ends in `⌄` (musicindex ADR 0060 R-FOLD-3).

    In a Catalog row, the drag handle follows the toggle column and comes directly before the art. The indentation moves the toggle, the handle and the row together.
53. Each applicable list and tree is one Tab stop. Musicindex ADR 0061 R-LISTKEY-1 gives the keys, and R-LISTKEY-2 gives the roles. This applies to the trees and expandable rows of item 52. The shared keys and roles also apply to `ListRow` lists on People and person pages. They apply to `PickFold` lists, the Add feeds list, `SearchResults` and release lists.
54. Each release tile grid that acts as a list uses the keys of musicindex ADR 0078 R-GRIDKEY-1. The key module reads the lines of tiles from the layout on each key press. Up on the first line and Down on the last line do not move. For the view of Overview, see [ADR 0345](0345-catalog-and-overview.md) items 29 and 35.
55. Fold headers, segmented controls, select menus and search field lists keep their own keys. See [ADR 0157](0157-the-page-tabs-are-a-segmented-control.md) item 5 for the segmented control.
56. The shared module `crates/api/ui/listkeys.js` gives the keys of the lists and trees. A list remembers its current row. When Tab returns to the list, focus goes to that row.

### List sort and position

57. The People list has "A to Z" (the default), "Z to A", "Newest" and "Oldest". "Newest" uses the time when the user added the person, from the core. The list has no view icons because its rows have no art.
58. The People sort control is at the right end of the row with **Add a Person** and **Export People**. In the fold "People", "A to Z" shows the letter bar. "Z to A" shows the letters in reverse order. The session navigation record keeps the sort and direction. The address keeps neither value.
59. A sort menu gives named directions, with the usual direction of each sort immediately before its reverse. Its trigger names the current entry. Only that entry has the check mark. Each Studio list with a sort control has two or more sorts. Studio uses no reverse icon or **Reverse** toggle. For the names "Page Order" and "Page Order, Reversed", see [ADR 0287](0287-library-and-file-operations.md) item 100.

    A click or tap outside an open `MenuControl` closes its menu. The focus does not return to the menu button. For menu keys, see [ADR 0337](0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) item 8.
60. Each name sort in the UI and core uses the order key of musicindex-lib (Stophammer ADR 0090 and musicindex ADR 0117 R-CORE-1). It ignores diacritics and compares numbers by numeric value. After normalization, a name that starts with a character outside A to Z goes in "#". That group is first in "A to Z" and last in "Z to A". It applies to release lists, the left panel and people and feed menus. It also applies to the release menu for a new release, the file picker and Files lists.
61. Payees with no person sort by name. Payees with no name follow the named payees and sort by the address that the row shows. "Add a Wallet" uses the same order.
62. Tracks, releases that a page lists, recipients, credits, suggestions and picker results keep their specified order and have no sort control. The same rule applies to person page lists, file hosts, collections, change sets and versions. For Overview and the Releases group of a page, see [ADR 0345](0345-catalog-and-overview.md) items 35, 72 and 78.
63. Each row on the Tracks page of a playlist has a position menu. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 6 for playlist tracks. A track page has the same menu in the field "Position". It is a select menu for positions 1 to N, with the accessible name "Position of TITLE". One selection moves the entry and shifts intervening entries one position. The menu changes only the sequence.

    Each row of "Recommended music" uses the position menu and **Remove**. The position menu serves each move direction.
64. For a track row of a release, see [ADR 0296](0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md) items 27 to 31. For release moves on a publisher page and the positions of other entries, see [ADR 0345](0345-catalog-and-overview.md) items 72 to 74. The list "Linked artist and label pages" of a playlist or a show feed keeps **Move Up** and **Move Down**. A release uses **Artist**, **Label** and **Publisher**. See [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 17 and 20. These move buttons also stay on the expandable entry lists that permit reordering (see [ADR 0028](0028-summary-lines-and-one-open-entry.md)).
65. `crates/api/ui/order.js` gives the move model without Preact (see [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md)). The position menu sets no track number. The core sets both track numbers after a change of sequence, as specified in [ADR 0024](0024-track-numbers-follow-the-track-sequence.md) and [ADR 0079](0079-the-core-writes-both-track-numbers.md).

### Words in the interface

66. User text names the product "Music Index" (musicindex ADR 0085 R-WORD-8). This applies to the UI, API errors, user guide, release notes for the next candidate and labels in current records. The words of past versions and quotations of other records stay exact.
67. Code names keep their form, including crate, module, type, route, file, field, command option, domain and URL names. Examples are `MusicIndex`, `/musicindex/search`, `--musicindex` and `musicindex.org`. The repository name `../musicindex` and its citations also keep their form.
68. User text calls a music feed a "release" and multiple music feeds "releases". This applies to sentences, hints, buttons, menu options and confirmations. Code names such as `album` in `pages.js`, `AlbumPage` and the `album` value of "Use for" keep their form. The "album title" field of a feed and the glossary rows keep their terms.
69. The release kind shows as a property above the title, in "Kind" and in a summary line. In Catalog it shows below the title. For example, the summary can say "Single · 2 credits differ". The type label comes from `kind_shown` through `feedKind`. The labels are "Album", "EP" and "Single". A music feed with neither a saved kind nor a known track count has no type label (musicindex ADR 0080 R-WORD-1 items 1, 2 and 7).
70. Track and live show text uses "release" for inherited values. For the cover, the track uses "Uses the release cover" and **Use the Release Cover**. For credits, it uses "Use the release credits" and "This track uses the release credits." For the support link menu, see [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) item 7. Its hint is "This track uses the release support links." The Payments text includes "This track uses the release recipients.", "These recipients replace the release recipients for this track only." and **Use the Release Recipients**. The confirmations for removing track credits, support links and recipients end with "of the release".
71. A person page uses **Open the Release**, "In the release" and, for example, "Credited as vocalist on the release". For the Profile rows, see [ADR 0294](0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) item 1. Its where line uses "Release" for the channel, for example "Paid on the release and 12 tracks". See [ADR 0332](0332-people.md) items 61, 68 and 69.
72. File import uses "Cover image", the first term of its glossary row, in "Use for". When the user selects only a cover, the action is **＋ Add the Cover Image**. The menu "Type of this feed" uses "Release (music)".
73. Welcome and the first steps use "Your releases go on it.", "Find your artist or releases, and bring them into Studio.", "Their releases go on it.", "Add your first release" and "makes the release page". See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) for the current steps.
74. The notice on a feed that Studio does not edit follows [ADR 0345](0345-catalog-and-overview.md) item 64.

## Rejected Options

- Quiet styling for labeled list actions obscures what the actions do.
- Solid red on a destructive button makes accidental selection more likely.
- Accent fill on all action buttons removes the distinction of the primary action.
- Different destructive button orders across footers, bars and list rows make the order harder to learn and check.
- Destructive styling for **Discard** of a save bar would depart from musicindex ADR 0059 R-SET-3 item 2.
- Drag as the only move control prevents keyboard use.
- Drag in the outline has small targets and conflicts with opening a track.
- A typed position can be outside the list and makes the user find the other positions.
- A dedicated search or input for the same value in another form duplicates the picker.
- Zoom of the Tauri window would require a Tauri command for the page.
- A scale factor of 2.0 is outside the five shared HitIt levels.
- Check boxes in "Add a Wallet" would add values before the form shows them.
- Leaving out the Music Index row in "Add a Support Link" would make its layout different.
- Searching only artist and label feeds in every picker would miss payment addresses that exist only on releases.
- Treating all text in a prefilled field as plain words prevents field queries after an edit.
- Treating the start text as a query can show a field error for a stored name.
- Limiting query text to pickers would give typed searches different rules.
- A parser in the UI would duplicate the parser that the core uses for index requests.
- Using the release kind in every text duplicates the type label and makes the terms harder to learn.
- Using "album" for all music feeds gives the wrong name to an EP or a single.

## Open Points

- The notice for a feed that Studio does not edit still says "Studio edits albums, playlists, and artist and label feeds". A change needs a decision on [ADR 0345](0345-catalog-and-overview.md) item 64.
- Host suggestions and stale field rows during a fast selection remain open in [UI finding 225](../reviews/2026-11-23-ui-findings.md#finding-225-four-older-defects-of-the-field-list).
- The shared rule does not say whether a sheet heading is a heading or a window title. See [UI finding 209](../reviews/2026-11-23-ui-findings.md#finding-209-the-headings-of-the-sheets-use-two-styles-of-capital-letters).
- The operator can reverse the destructive tint choices in items 12 and 13. The operator also decides whether a tinted control can lose its visible shape over a matching highlight. See [UI findings 224 and 226](../reviews/2026-11-23-ui-findings.md).
- The UI scale and AppImage keyboard checks remain open, with the iPhone and server checks below.

## How This Decision Is Checked

- `crates/api/ui-tests/uiscale.test.mjs` checks the levels, CSS factors and window units. `crates/api/ui-tests/pages.test.mjs` checks the Settings section.
- `crates/api/ui-tests/text-styles.test.mjs` checks desktop and touch text sizes. `crates/api/ui-tests/type-dot.test.mjs` checks entity colors, dot dimensions, code colors, accent text and the live state. It also checks tint plates and contrast across states, surfaces and themes. `crates/api/ui-tests/focus-ring.test.mjs` checks the offset token and its use on primary buttons and check boxes.
- `crates/api/ui-tests/casing.test.mjs` checks button label case. `each_quiet_button_is_an_icon_button` in `crates/api/src/tests.rs` requires `icon-button` in literal class attributes that start with `button quiet`. It excludes vendor scripts.
- `crates/api/ui-tests/confirms.test.mjs` checks destructive button order, safe focus, button type, rows with only destructive buttons and track confirmation text. Each failure message for the order, focus, `submit` and row checks names musicindex ADR 0064 and gives the correction.
- `crates/api/ui-tests/order.test.mjs` checks moves and fixed slots for other entries. `crates/api/ui-tests/shell.test.mjs` checks named directions, natural name order and the channel sequence of publisher releases. `crates/api/ui-tests/people.test.mjs` checks People sort, letters, payee order and the words for releases. `crates/core/src/people.rs` checks the time a person was added.
- `crates/api/ui-tests/people.test.mjs` checks picker values, fold start and the finished search required for an empty message. It also checks that link forms have no plain key field. `crates/api/ui-tests/pickers.test.mjs` checks which picker rows get a button. `crates/api/ui-tests/find-names.test.mjs` checks search button and sheet names. `crates/api/src/tests.rs` checks the feed search and values routes and the shared node provider.
- `crates/api/ui-tests/searchresults.test.mjs` checks that UI modules with a matching `/musicindex/search` or `/search?q=` request contain `SearchResults` markup.
- `crates/core/src/musicindex.rs` checks query text, scope notes, decode errors, UTF-16 ranges and field rows. `crates/api/src/tests.rs` checks query and field routes, including access and name prefixes. `crates/api/ui-tests/fieldlist.test.mjs` checks key actions, insertion ranges and placeholder selection. It checks that the search keeps the previous query until the user changes the inserted text.
- `crates/api/ui-tests/listkeys.test.mjs` checks list and tree navigation, retention of the current row after Tab and the 11 shared grid cases. It also checks the calculation of grid lines from tile positions. A browser drive checks one Tab stop per list, focus return and the tree and expandable row roles.
- The browser drive checks that each fold header uses the body text size and has no uppercase transformation. Its height meets the minimum of musicindex ADR 0068 R-TARGET-1. Enter with no selected field row closes the list and shows the results.
- `crates/api/ui-tests/artwork.test.mjs` checks the inherited track cover text. `crates/api/ui-tests/welcome.test.mjs` checks Welcome text.
- In Chromium and the Tauri window, examine each UI scale level and the shell height. The operator checks scale in the desktop app.
- In each theme, use Tab at 1280 px with a mouse and at 390 px with touch. Examine the focus ring. The offset is 2 px on **Review** and 0 px on **Versions**.
- Use each theme at 1100 px and at 390 px with touch. On a person page, search by name and add the selected Nostr key. The same sheet sets the key in "Add a Credit Name".
- At 1280 px, examine each picker sheet of items 26 to 36 with a local Music Index stub. Also examine "Add a Credit" at 390 px with touch. Use `$edges()`, `$fieldText()` and `$overflow()`.
- At 1280 px and 390 px with touch, examine the product name in buttons, headings and notes. Check People in "A to Z", "Newest" and "Oldest". No list shows a reverse icon. Examine the letter bar and payee sequence. On Files, check that "2.mp3" comes before "15.mp3".
- Use each theme at 1280 px and 390 px. Examine the search labels for a new release, a credit, a person without a linked page and a playlist. The search button labels fit on one line at 390 px.
- At 1280 px and 390 px with touch, examine each query field with its list open. Check that each ordinary row has one line and that the list scrolls to the selected row. A start name, an empty field and a click in a closed field show no list.
- Examine a text field placeholder in each theme at those widths. At 390 px in "Add from Music Index", the title stays in view. The operator checks a recipient result, a field error and a first visit field query.
- Use each theme at 1100 px and 390 px with touch. Measure the top of the field before the list opens and after it opens. Measure it again after two letters and after the results. The four readings must be equal. Record a screenshot at each step at each width.
- Check "Find a page for {name}", the artist or label link, **Copy from a Feed** and "Find a Nostr profile". Check scrolling below the field, `$edges()` and `$overflow()`.
- Use both themes at desktop width and 390 px. Examine closed and open folds on People, a feed page and a sheet. At desktop width, check the focus ring on the current row of each list and tree.
- At 1280 px and 390 px, examine "Leave without saving?". **Discard Changes** is at the left edge, with a larger space after it. **Keep Editing** is at the right edge and gets the first focus. Enter keeps the page open. The desktop operator check passed on 2026-11-12.
- At both widths, check the change set bar, the last person row, feed actions and account actions. `$edges()` and `$overflow()` give no findings.
- Examine a new control that uses R-ACT-11 or R-ACT-12. Add a test for that control.
- Use both themes at 1280 px and 390 px. On a single, examine the Credits menu, Support links menu, Payments hint and Artwork row. Check the "Single" type label. Check **Open the Release** and "on the release" on the person page.
- On the iPhone, find a Nostr key by name and add it from Profile. Open and close page folds. Do the same four search sheet measurement steps with the keyboard open.
- On the iPhone, touch the empty field in "Add from Music Index". The list stays closed. Type "art". One "artist:" row shows, and the title stays in view.
- With a real keyboard in the AppImage, check the left panel and Credits.
- After the deploy, examine tinted controls and tags on the server in each theme. Check that tag text stays easy to read on hovered and selected recipient rows. On the selected row, the tag has the row color. During an artwork file drag, only the text of **Select a File** shows. At rest, no button or tag has a box of a different color around it.
- Add a website to a person with no website and leave the change pending. Move the pointer away from the row. Check that the row has a teal tint. **Remove**, **Edit** and "Default" have no teal tint and their text stays easy to read. Select **Discard**. See [Operator human checks](../runbooks/operator-human-checks.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0010 | 1: 1, 3, 4. 2: 3, 4. Shared rules: 2–5, 10. Consequences and invariants: 3–5. |
| ADR 0037 | 1: 10. 2: 11. 3: 10, 12, 13. 4: 11. 5: 11. 6: 11. Invariants: 11. |
| ADR 0081 | 1: 63, 64. 2: 63. 3: 64. 4: 63. 5: 64. 6: 65. 7: 65. Consequences and invariants: 63, 64. |
| ADR 0123 | 1: 22. 2: 22, 23. 3: 24. 4: 25. 5: 25. Consequences and invariants: 22, 25. Non-goals: 24. |
| ADR 0134 | 1: 6. 2: 6. 3: 6, 7. 4: 8. 5: 8. 6: 9. |
| ADR 0145 | 1: 26. 2: 27. 3: 30, 31, 37. 4: 31. 5: 32. 6: 29, 37. 7: 27. 8: 28. 9: 34. 10: 35. 11: 34. 12: 34, 36, 49. 13: 36. 14: 26. 15: 33, 37. Consequences: 27–30, 42. |
| ADR 0151 | 1: 38. 2: 38. 3: 39. 4: 40. 5: 41. 6: 41. 7: 41. 8: 41. 9: 42, 50. 10: 39. Search table: 38. Consequences: 39, 42. |
| ADR 0152 | 1: 66. 2: 67. 3: 66. 4: 67. |
| ADR 0153 | 1: 57, 59. 2: 58. 3: 58, 62. 4: 60. 5: 61. 6: 62. 7: 59, 62. |
| ADR 0154 | 1: 37, 38, 43. 2: 43. 3: 40, 43. 4: 44. 5: 42. 6: 45, 46. 7: 47. 8: 47. 9: 46. 10: 48. |
| ADR 0155 | 1: 57, 59. 2: 59. 3: 59, 62. 4: 58, 62. 5: removed with the view icons. |
| ADR 0160 | 1: 48. 2: 48. 3: 48. 4: 48. |
| ADR 0168 | 1: 49. 2: 49. 3: 50. 4: 37, 49, 50. |
| ADR 0171 | 1: 51. 2: 51. 3: 52. 4: 52. 5: 52. 6: 51. 7: 47. 8: 43, 47. 9: 47. |
| ADR 0172 | 1: 53. 2: 52, 53. 3: 54. 4: 55. 5: 56. 6: 56. |
| ADR 0193 | 1: 14. 2: 14. 3: 16. 4: 15. 5: 17. 6: 17. 7: 18. 8: 18. 9: 19. 10: 20. 11: 14. 12: 21. 13: 14, 21. 14: 21. Out of scope: 21. Consequences: 14. |
| ADR 0274 | 1: 68. 2: 70. 3: 69. 4: 71. 5: 72. 6: 72. 7: 73. 8: 71. Consequences and non-goals: 68, 74. |
