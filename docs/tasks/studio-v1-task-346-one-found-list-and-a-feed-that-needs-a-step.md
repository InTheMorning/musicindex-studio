# Studio v1 Task 346: One Found List, And A Feed That Needs A Step

Source: findings 135, 189a and 190 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0350](../adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 1 to 15.

Priority: after task 345, because both tasks change `crates/api/ui/app.js`. Do part a first, then part b. The main session reviews and commits each part before the next part starts.

Status: done.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Found list | reuse | crates/api/ui/app.js | `FolderFeeds` near line 3243. Do not change its content. |
| Host card | extend | crates/api/ui/app.js | `HostCard` near line 3575 renders `FolderFeeds` near line 3795 after **Find Other Feeds**. |
| File hosts page | extend | crates/api/ui/app.js | `Hosts` renders `FolderFeeds` near line 3880 after **Connect**. `Hosts.added` near line 3830 sets `linked`. |
| Page search groups | extend | crates/api/ui/addfeeds.js | `addPageSearchGroups` near line 54. |
| Page search sheet | extend | crates/api/ui/app.js | `AddFindSheet` near line 1744 and its `pick` near line 1819. |
| Artist menu model | extend | crates/api/ui/shell.js | `artistMenuItems` near line 1133 and `artistNameGroups`. `GroupPage` in `app.js` near line 4740 shows the menu. |
| Role of a feed | reuse | crates/api/ui/editor.js | `putRoles` near line 5337 sends `PUT /feeds/{id}/role`. |
| File host of a feed | reuse | crates/api/ui/editor.js | `setHost` near line 2133 sends `PUT /feeds/{id}/feed-host`. **Connect the File Host of This File** near line 2637 opens File hosts. |
| File host dropdown | reuse | crates/api/ui/hostpicker.js | `HostPicker` near line 25 with `hostPickerGroups('hosts', targets)`. |
| Row marks of Music Index | reuse | crates/api/src/people.rs | `mark_lookup_rows` near line 894 sets `in_studio_id` by GUID. |

## Rules

1. Read `AGENTS.md` and ADR 0350. Read ADR 0298 items 1 to 6 and ADR 0344. Read ADR 0322 items 2 to 7 and ADR 0299 items 19 to 21.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Part a: One Found List (Items 1 To 4)

1. Add a model function that gives the place of the found list: the ID of the host card after **Connect**, and no list at the top of the page.
2. After **Connect**, `Hosts` does not render `FolderFeeds` at the top. The card of the new host renders it, as after **Find Other Feeds**. The page scrolls the card into view.
3. The other notices of **Connect** stay at the top: the notices of the public address and the section of ADR 0345 items 114 and 115.
4. **Find Other Feeds** on a card that shows the list gives a new key to `FolderFeeds`. The new result then takes the place of the list. A card has one list only.

## Part b: A Feed That Needs A Step (Items 5 To 15)

1. In `addPageSearchGroups`, the first group has the title "In your collection". It holds each publisher feed of the collection whose title has the typed text. The role set of the feed must be empty or have the role of the form. This includes a feed with no file host.
2. A row of a feed that Studio can write stays as now. A row of a feed with no role or no file host has the state line, for example "No role · No file host". It has the action `make-page-step` with the button **Make It a {Role} Page…**.
3. Add a model function for the step sheet "Make {title} a {role} page". With no role, it gives the line "Studio gives this feed the role {role}." With no file host, it gives the file host dropdown. The last item of the dropdown is **Connect the File Host of This File**.
4. The button of the sheet is **Make It a {Role} Page**. It sends the role with `PUT /feeds/{id}/role` when the feed has no role. It sends the host with `PUT /feeds/{id}/feed-host` when the feed has no host. **Connect the File Host of This File** closes the sheet and opens File hosts.
5. After the button, the row acts as a row of a writable page.
6. In `artistMenuItems`, add the section "Needs a step first" after the page items and before the separator. Each item has the title, the state line and the mark ›. The section takes each publisher feed of the collection with the role artist or no role that is not a writable artist page.
7. A section item opens the step sheet with the role artist. After the button, the releases of the group get that page as their artist, as a page item does.
8. With no page item and no section item, the menu shows the line "No artist page that Studio can write." above **Make an Artist Page**.
9. Examine the data of finding 189a in the collection tj. Compare the GUID of the Music Index row "Elijah Lied" with the GUID `83685084-baf9-5932-ba75-08453d6eedc1`. When the two are the same, find why `in_studio_id` was not set, and correct it. When they are different, report it, and change nothing.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Part a. A Node test: the model of the found list place gives the card of the new host after **Connect**, and no list at the top.
- Part b. A Node test: `addPageSearchGroups` gives the first group "In your collection". A publisher feed with no role and no file host gives a row with the state line "No role · No file host" and **Make It an Artist Page…**. A feed with the role label does not show in the Artist form.
- Part b. A Node test: a row of Music Index with `in_studio_id` does not show.
- Part b. A Node test: the step model of a feed with no role and no file host gives the role line and the dropdown. The last item of the dropdown is **Connect the File Host of This File**.
- Part b. A Node test: `artistMenuItems` with two such feeds gives the section "Needs a step first" after the page items and before the separator.
- Part b. A Node test: `artistMenuItems` with no page and no such feed gives the line "No artist page that Studio can write."

`bash tools/gate.sh` passes after each part.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- Part a. After **Connect** of a folder with other feeds, one found list shows in the card, and the deep folder notice shows one time.
- Part b. The sheet "Find an artist page" with the search "elija" in a copy of the collection tj shows "In your collection" first, with the row of Elijah Lied.
- Part b. The open menu **Add to an Artist Page** in that copy shows the section "Needs a step first" with three feeds.
- Part b. The sheet "Make Elijah Lied an artist page" shows the role line and the file host dropdown.

## Implementation Record

Date: 2026-12-16.

- The `foundListPlace` model puts the found list in the new file host card. The card scrolls into view.
- The other Connect notices stay above the cards. Find Other Feeds replaces the list through a new component key.
- The page search includes each matching collection publisher feed with no role or the selected role. The first group is "In your collection".
- A feed with no role or file host shows its condition. The shared step sheet supplies each missing part.
- The step sheet uses `HostPicker` and the existing role and file host API routes. The draft needs **Review** before a write.
- The artist menu has the section "Needs a step first". Its step sheet assigns the page to the releases through the existing Catalog change set.
- The role API accepts a draft of a publisher feed with no file host. The feed list reports a selected draft host.
- The core accepts that selected host for an artist page before its write. The search and menu then show the page as usable.
- The empty artist menu gives the cause above Make an Artist Page. `tools/sheets.json` records the new sheet.

189a:

- The tj copy has Elijah Lied at feed ID 2, with GUID `83685084-baf9-5932-ba75-08453d6eedc1`.
- Music Index returned the same GUID from `/v1/search?type=publisher&q=elija` on 2026-12-16.
- That collection feed has no draft or snapshot. `feed_marks` read only drafts and snapshots, so its GUID was empty.
- The API uses the stored collection GUID when no draft or snapshot exists. An existing draft or snapshot supplies its GUID.
- The local search API returns `in_studio_id: 2` for Elijah Lied. A Rust regression test covers a feed with no draft or snapshot.

Checks:

- The four changed UI files passed `tools/node --check` as `.mjs` copies.
- All 1,364 Node tests passed.
- The GUID regression test passed.
- The API step test passed. It sets the role and draft host, then adds a writable release without a hosted write.
- Headless Chromium showed one found list and one deep folder notice after Connect and after Find Other Feeds.
- The tj copy showed Elijah Lied first in the collection search group. The artist menu showed its three feeds in "Needs a step first".
- The host card, search, menu and step sheet passed visual inspection in the dark and light themes, at 1280 px and 390 px.
- The search and step sheet passed the sheet checks at 390 px and 761 px. **Connect the File Host of This File** closed the sheets and opened File hosts.
- The shared STE checker examined the added prose.
- `bash tools/gate.sh` passed all checks.

The assignment keeps the release requirement of ADR 0322 item 20. Each release must have a connected file host.

No ADR changed. The main session read the diff and ran the gate, and it passed. The visual checks come only from the report of the delegate.

Main session check on 2026-12-16: the screenshots agree with the visual criteria. They use the dark theme at 1280 px and the light theme at 390 px. `$edges()` gave `[]`. The main session made two corrections:

- The found list had the class `panel` from an earlier layout. Thus it had a second inner space in the card. Its heading, its notice and its button now start at the same left edge.
- The empty file host dropdown showed centered text with no ⌄ mark. The shared picker now shows "Select a file host" at the left in a muted color, with the ⌄ mark at the right.
