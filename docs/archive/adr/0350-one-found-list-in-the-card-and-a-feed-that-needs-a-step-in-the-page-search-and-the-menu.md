> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0350: One Found List In The Card, And A Feed That Needs A Step In The Page Search And The Menu

- Status: Superseded by ADR 0381
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-15 by the operator, through the questionnaire with drawings of findings 135, 189a and 190 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected the drawings "In the card only", "Own group first" and "Section with a step".
- Technical choices: items 3, 6, 9, 10, 11 and 15 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0298](0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 2 and 4. Items 5 to 11 of this record give a new name to the group of the collection. They also add a row for a feed that needs a step.
- Changes: [ADR 0344](0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md) items 3 and 6. Items 12 to 15 of this record add the section "Needs a step first" to the menu.
- Uses: [ADR 0383](../../adr/0383-catalog-and-overview.md) items 142 to 145 for the deep folder notice and the found list. [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 29 for **Find Other Feeds**. [ADR 0383](../../adr/0383-catalog-and-overview.md) items 13, 114 and 115 for the Role field and the report after **Connect**. [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) items 19 to 21 for a feed with no file host.
- Uses: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) for the file host dropdown. [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 2 for a page that Studio can write.
- Bar: opposite choice by mistake. Without this record, an agent keeps two found lists after **Connect**. It also keeps a publisher feed of the collection with no file host out of the page search and out of the menu. Then the user does not know that the collection has the feed.

## Context

- Finding 135. After **Connect** of a folder, the File hosts page shows "Studio also found these feeds in this folder" at the top. **Find Other Feeds** on the card of that host shows a second list with the same feeds in the card. The first list stays. The deep folder notice of ADR 0322 item 2 shows above each list, thus two times.
- Finding 189a. In the sheet "Find an artist page", the search "elija" showed only a publisher feed of Music Index. The collection has the publisher feed "Elijah Lied" with no role and no file host. The sheet did not show it, because `addPageSearchGroups` in `crates/api/ui/addfeeds.js` takes only a feed with a file host.
- Finding 190. The menu of a group of "No artist yet" showed no artist page. The collection has three publisher feeds with no role and no file host. The menu did not show them and did not tell why.

## Decision

### One Found List (Finding 135)

1. After **Connect**, the found list shows in the card of the new host, below its other rows. The page does not show the list at the top. The found list is the heading "Studio also found these feeds in this folder", its rows and **Add {N} to Studio**. The notices of ADR 0322 items 2 and 3 show above it.
2. The page scrolls the card into view when the list shows.
3. The other notices of **Connect** stay at the top of the page. These are the notices of the public address of the folder and the section of ADR 0345 items 114 and 115.
4. **Find Other Feeds** on a card reads the folder again. Its result takes the place of the found list of that card. A card has a maximum of one found list. ADR 0322 item 4 stays: the notice is part of the result of the last search.

### The Group Of The Collection In A Page Search (Finding 189a)

5. Group 2 of ADR 0298 item 2 has the name "In your collection". It is the first group, as before.
6. The group holds each publisher feed of the collection whose title has the typed text. Its role set must be empty or have the role of the form. This includes a feed with no file host. A feed with a different role does not show. This changes ADR 0298 item 4: a publisher feed of the collection with no file host now shows in the group.
7. A row of a feed that Studio can write shows the title and the type, as ADR 0298 item 2 gives. A selection opens that page.
8. A row of a feed with no role or no file host shows the title and the state line, for example "No role · No file host". The row has the button **Make It a {Role} Page…**, for example **Make It an Artist Page…**.
9. The button opens the sheet "Make {title} a {role} page". The sheet has one line for each missing part. With no role, the line is "Studio gives this feed the role {role}." With no file host, the sheet has the file host dropdown of ADR 0337. The selection of a host follows ADR 0299 item 21. The last item of the dropdown is **Connect the File Host of This File**, which follows ADR 0299 item 20.
10. The button of the sheet is **Make It a {Role} Page**. It puts the role and the file host into the draft of that feed. The Role field rule of ADR 0345 item 13 gives the role set. Then the row acts as the row of item 7. The write of the draft follows the Review of that feed, as for each other change of a page.
11. A row of Music Index with the GUID of a feed of the collection does not show in the group "Publisher feeds on Music Index". The API marks that row with `in_studio_id`, and this rule stays. The task of this record examines the data of finding 189a. When the two rows have the same GUID, the task corrects the mark. When the two GUIDs are different, the two rows are different feeds, and each one shows.

### The Section "Needs A Step First" (Finding 190)

12. The menu **Add to an Artist Page** of ADR 0344 has the section "Needs a step first". The section comes after the writable artist pages of ADR 0344 items 2 and 3. It comes before the separator and **Make an Artist Page**.
13. The section holds each publisher feed of the collection with the role artist or no role. Studio cannot use such a feed as a writable artist page. Each item shows the title and the state line of item 8, and the mark ›.
14. A selection opens the sheet of items 9 and 10 with the role artist. After **Make It an Artist Page**, the feed is the artist of each release of the group, as ADR 0344 item 5 gives. The change goes into the open change set of the Catalog.
15. With no page item and no item of the section, the menu shows the line "No artist page that Studio can write." above **Make an Artist Page**. This changes ADR 0344 item 6, which gave only **Make an Artist Page**.

## Alternatives Considered

- Finding 135: keep the list at the top and let **Find Other Feeds** scroll to it. Not chosen by the operator: the list is far from the card of its host.
- Finding 189a: show the feed of the collection as a mark on the row of Music Index. Not chosen by the operator: the row of Music Index can be a different feed.
- Finding 190: one line "Your publisher feeds need a role or a file host" with a link to Catalog. Not chosen by the operator: the user leaves the menu and loses the group.

## Consequences

- A search result shows one time, next to its host.
- A publisher feed of the collection with no file host shows in the page search and in the menu. The user sees that the collection has it and what step makes it usable.
- The step sheet writes a role and a file host. That is a change of a page, so the Review of that page shows it before the write.

## How This Decision Is Checked

Mechanical:

- A Node test: the view model of the File hosts page after **Connect** gives the found list to the card of the new host. It gives no found list to the top of the page.
- A Node test: `addPageSearchGroups` gives the first group with the title "In your collection". A publisher feed with no role and no file host gives a row with the state line "No role · No file host". The row has the button **Make It an Artist Page…**. A feed with the role label does not show in the Artist form.
- A Node test: a row of Music Index with `in_studio_id` does not show.
- A Node test: the step model of a feed with no role and no file host gives the role line and the file host dropdown. The last item of the dropdown is **Connect the File Host of This File**.
- A Node test: the menu model of ADR 0344 with two such feeds gives the section "Needs a step first" after the writable pages and before the separator. Each item has the state line.
- A Node test: the menu model with no page item and no item of the section gives the line "No artist page that Studio can write."

Visual, from agent screenshots at 1280 px in the dark and the light theme, and at 390 px:

- After **Connect** of a folder with other feeds, one found list shows in the card, and the deep folder notice shows one time.
- The sheet "Find an artist page" with the search "elija" in the collection tj shows "In your collection" first, with the row of Elijah Lied.
- The open menu **Add to an Artist Page** in the collection tj shows the section "Needs a step first" with three feeds.
- The sheet "Make Elijah Lied an artist page" shows the role line and the file host dropdown.
