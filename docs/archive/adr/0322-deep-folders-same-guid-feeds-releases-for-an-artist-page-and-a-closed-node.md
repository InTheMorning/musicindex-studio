> Archived: superseded by [ADR 0383](../../adr/0383-catalog-and-overview.md) on 2026-12-23. ADR 0383 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0322: Deep Folders, Feeds With The Same GUID, Releases For An Artist Page And A Closed Node

- Status: Superseded by ADR 0383
- Date: 2026-12-06
- Owner: operator
- Accepted: 2026-12-06 by the operator. The walk of the Thunder Road Media tutorial gave findings 130 to 134 of the [UI findings](../../reviews/2026-11-23-ui-findings.md). In the questionnaire with drawings, the operator selected "Depth 6 and a notice" (finding 130), "Both" (findings 131 and 132) and "When adding, and Overview" (finding 133). For finding 134, the operator asked for direct words: the getalby.com node is no longer available, and the artist needs a wallet to get the payments.
- Technical choices: items 1, 2, 5, 6, 9, 10, 13, 14, 15, 17, 18, 19, 20 and 21 give details that the drawings did not show. They are choices of the main agent session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0321](0321-catalog-and-overview.md) items 29, 43 and 71. Overview has a notice row for feed files with the same GUID (items 9 and 10). The list page "No artist yet" groups its rows by artist name (item 14). **＋ Add release** on an artist page opens a sheet with the releases of the collection (item 17). [ADR 0290](0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) item 15: a change of the artist of a release is a change of its place (item 22).
- Changed by: [ADR 0344](0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md) items 1 to 6, on 2026-12-15. Item 16: one button **Add to an Artist Page** opens one menu in place of the two actions of a group heading.
- Uses: [ADR 0345](0345-catalog-and-overview.md) item 116 for the depth limit, items 114 and 115 for the report of a folder search, and item 91 for the open change set of the Catalog. [ADR 0365](../../adr/0365-file-host-connectors.md) item 13 for the candidates of a folder. [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 2 and 8 for the field Artist of a release. [ADR 0261](../../adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 3 for the release form, and item 6 for the words of a sheet title. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 11, 12, 14 for the confirmation of Remove from Collection. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 12 and 13, 17 and 22 for **Undo**. [ADR 0332](../../adr/0332-people.md) item 83 for the line of a node address. musicindex ADR 0026 R-NOTICE-1 for a notice that stays.
- Bar: opposite choice by mistake and a change across the core, the API and the UI. Without this record, an agent can make the depth larger. An agent can also add two files of one feed with no mark, or set the artist of each release one at a time.

## Context

The tutorial walk for Thunder Road Media used copies of 102 public feeds on one WordPress site. It found five problems:

- With the site folder as the root, Studio found 100 of 102 feeds. The path of two feeds has more than 6 parts below the root, and Studio skips such a file with no notice (finding 130).
- 97 releases have no artist page. The user must set **Artist** on each release one at a time (finding 131).
- **＋ Add release** on an artist page makes only a new, empty release. It cannot put an existing release on the page (finding 132).
- Two pairs of files have the same feed GUID. Studio adds each file as a different feed with no notice. An app uses only one file of a GUID, so a change to the other file has no effect in the apps (finding 133).
- Many feeds pay accounts on the getalby.com node `030a58…` with the custom key 696969. In the lookups of 2026-12-06, none of its 25 accounts resolves to this node. The operator states that this node is no longer available (finding 134).

Each connector (local, SFTP, S3, nsite and Blossom) reads a file only when its path below the root has a maximum of 6 parts. The file name is the last part. Thus a file can be in a maximum of 5 folders below the root. The list sets `truncated` when the depth makes it skip a file or a folder. It does not keep the names of the folders.

The API marks a candidate as "in the collection" when its path or its GUID is in the collection. The list of found feeds does not show such a candidate. Two candidates of one search are not compared, and two collection feeds are not compared. The route `PUT /feeds/{id}/credits` sets the artist of one release. The table `SHARED_NODES` in `crates/core/src/keysend.rs` names the provider of a shared node, but it has no state.

## Decision

### Folders Deeper Than The Limit

1. The depth limit stays (ADR 0345 item 116). A deep folder is a folder whose path below the root has 6 parts. Each connector list keeps the path of each deep folder that it met. The local and SFTP lists meet a deep folder when they do not open it. The S3, nsite and Blossom lists meet it when they skip a file below it. The path is relative to the root of the connector.

    A hidden folder, and a folder below a hidden folder, is not counted, because it stays out of the list. `FileList` has the deep folder paths in the sorted sequence, with a maximum of 20 paths, and the number of all deep folders.
2. When a folder search has one or more deep folders, the report of the search (ADR 0345 items 114 and 115) says:

    "Studio did not look in {N} folders, because they are too deep below the start folder:"

    Below this line, each path shows on its own line. A long path breaks, and it does not go past the edge of the page. With more than 20 folders, a last line says "and {M} more". The next line says "To see the feeds in them, select **＋ Add a File Host** and give the folder that holds the feeds." **Edit** of a host cannot change its folder, so a new host on the deeper folder is the next step. With one folder and no file limit, the first line says "because it is too deep" and the last line says "in it".
3. When the file limit stopped the list, the count can be too small. Then the first line says "Studio did not look in {N} or more folders, because they are too deep below the start folder:".
4. The notice of item 2 shows after **Connect** and after **Find Other Feeds**. It is part of the result of that search. It stays until the user leaves the page or starts a new search, and the new search gives its own notice.

### Two Feeds With The Same GUID

5. The API compares the GUIDs of the candidates of one search. Two or more candidates with the same `podcast:guid` are one group. The comparison ignores capital letters. A candidate with no `podcast:guid` is in no group. Each row of a group shows the mark "Same GUID" and the line "An app uses only one of these files."
6. At the start, Studio selects the candidate of a group with the first path in the sorted sequence. The other candidates of the group are not selected. The user can select a different candidate of the group. A group has a maximum of one selected candidate: the selection of a row clears the other rows of its group.
7. A candidate with the path or the GUID of a feed in the collection does not show in the list (ADR 0019 item 5). Thus a search cannot add a second file of a GUID that is in the collection. Items 5 and 6 do not change this.
8. The core gives the groups of collection feeds with the same `podcast:guid`, with the comparison of item 5. The API gives these groups to Overview.

### The Notice Row On Overview

9. The notice row of the feed files with the same GUID follows the notice rows of ADR 0345 item 29. It has the same style. It shows only when its count is more than zero.
10. The text is "{n} feed files have the same GUID as another feed file."

    The count is the number of collection feeds in a group of item 8. The row opens the sheet "Files with the same GUID".
11. The sheet says at the top: "An app uses only one file of a GUID. Keep the file that apps use, and remove the other files from Studio. Studio does not delete a file from your host." Then each group shows each feed with its title, its address and its file host. Each feed row has **Remove from Collection**.
12. **Remove from Collection** in this sheet is the same operation as on the feed page. Its confirmation sheet stays (ADR 0227 item 14). When the removal can be undone, the bar shows **Undo** (ADR 0320 item 1). When the feed has pending files or pending host operations, the confirmation says "This cannot be undone." and no **Undo** shows (ADR 0227 item 17). When a group has one feed, the group goes from the sheet.

### Releases With No Artist

13. The core gives the releases with no artist. A release has no artist when its credits give no artist: no artist page in the collection and no outside artist link. The list page "No artist yet", the groups of item 14 and the sheet of item 16 use this set. The UI does not compute it.
14. The list page "No artist yet" groups its rows by artist name. The artist name of a release is its author. Two names are the same when the core function `normal_name` (`crates/core/src/people.rs`) gives the same value.

    Each group has a heading with an author name and the count. The name is the author of the first release of the group, with the titles in the sequence A to Z. An example is "Mike Epting · 7 releases". The groups go in the sequence A to Z. The group "No artist name" holds the releases with an empty author, and it is the last group. This changes ADR 0321 item 43 for this list page only.
15. The search of ADR 0345 item 30 stays. With a search, a group shows only its rows that agree with the search, and a group with no such row does not show. The count of a heading and the action of a heading use only the rows that show.
16. The heading of a group has two actions:
    - **Make an Artist Page** opens the sheet "Make a new artist page" with the name of the heading. **Make the Page** makes the page, then sets it as the artist of each release of the group.
    - The select menu "Use an artist page" lists the artist pages of the collection that Studio can write (ADR 0257 item 2). A page in the menu sets that page as the artist of each release of the group.

    A writable artist page of the collection can have the name of the group, with the comparison of item 14. Then the heading shows **Use {page name}** in place of **Make an Artist Page**. The group "No artist name" has only the select menu.

### Releases For An Artist Page

17. **＋ Add release** on an artist page that Studio can write opens the sheet "Add releases to {artist}". This changes ADR 0321 item 71. The sheet has, in this sequence:
    - The search field "Name".
    - The group "Same artist name": each release with no artist (item 13) whose author has the name of the artist page, with the comparison of item 14. These releases are selected at the start.
    - The group "In your collection": each other release with no artist. These releases are not selected at the start.
    - The row **＋ Make a new release**. It opens the release form with that artist as the parent (ADR 0261 item 3).
    - The text "The selected releases go on {artist}.", then **Cancel** and **Add {n} Releases**. **Add {n} Releases** is not available when no release is selected.
18. A release that has an artist is not in the sheet. The user changes it with the field Artist of the release (ADR 0257).
19. When the collection has no release with no artist, **＋ Add release** opens the release form at once, as before.

### One Step For Many Releases

20. The API has one route for item 16 and item 17: `POST /feeds/{artist}/releases` with the body `{"releases": [ID, …]}`. The core does the step in one operation. First it checks each release. The route refuses the full step, and changes nothing, in these conditions:
    - The feed `{artist}` is not an artist page, or Studio cannot write it.
    - A release is not a release of the collection, or Studio cannot write it.
    - A release has an artist that is not `{artist}`.

    A release that has `{artist}` already is not changed, and it is not an error. The answer gives the IDs of the changed releases and the IDs of the releases that had this artist already.
21. For each changed release, the core makes the same change as the field Artist of that release (ADR 0257 item 8). This change can also set the author, the following publisher and the links of the two sides. The step goes into the open change set of the Catalog (ADR 0345 item 91) as one step, with one undo snapshot. **Undo** in the bar puts back each release of the step as it was before the step (ADR 0320 item 4).
22. In the Review of the Catalog, a release whose artist changes has a changed place. The place comparison of the core includes the artist page, as well as the labels and the publishers. This changes ADR 0290 item 15.

### A Node That Is No Longer Available

23. Each node of `SHARED_NODES` has a state: open or closed. The getalby.com node `030a58b8653d32b99200a2334cfe913e51dc7d155aa0116c176657a4f1722677a3` is closed. The evidence is the statement of the operator on 2026-12-06. The lookups of 2026-12-06 agree with it: none of the 25 accounts on this node resolves to this node.
24. A wallet on a closed node shows a warning line in three places: its row in "Payees with no person", the person page and the top of its wallet page. The text is: "This {provider} node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments." The warning has the style of a warning and it stays (musicindex ADR 0026 R-NOTICE-1).
25. On a wallet of a closed node, the sheet of Use the LNURL Address shows the same warning and the line "Use **Change Address** with the new address of the artist." The line of the address keeps the form of ADR 0332 item 83.

### Points That Stay Open

26. Studio does not tell which file of a GUID the apps use. A read of Podcast Index for the GUID can give it. This stays open.
27. A Feed check finding for a feed that pays a closed node stays open.

## Consequences

- The core owns the deep folder paths, the GUID groups of the collection, the set of releases with no artist, the comparison of artist names, the step of many releases and the state of a node. The API owns the GUID groups of one search. The UI reads these values and does not compute them.
- A user with a feed in a deep folder knows where it is, but Studio still does not read it.
- A collection that has two files of one GUID from an earlier version keeps them. The notice row on Overview shows them.
- The words of item 24 are a statement of the operator. If the node becomes available again, a subsequent decision changes item 23.

## How Checked

Mechanical:

- Core tests in each connector (local, SFTP, S3, nsite, Blossom): a file with 7 path parts is not in the list, and its folder of 6 parts is in the deep folder paths. A hidden deep folder is not counted (item 1).
- API test: `GET /connectors/{id}/feeds` gives the deep folders, their count and the file limit flag (items 1 and 3).
- UI model test: the report text of items 2 and 3, with "and {M} more" after 20 paths.
- API test: two found candidates with the same GUID are one group, and a GUID with other capital letters is the same GUID (item 5).
- UI model test: the first sorted path is selected at the start, and the selection of a second row of a group clears the first row (item 6).
- Core test: the groups of collection feeds with the same GUID (item 8). UI model test: the notice text and count of item 10.
- UI model test: the sheet row action calls the same removal as the feed page, with the confirmation (item 12).
- Core test: a release with an outside artist link is not in the set of item 13. Core test: `normal_name` groups "Matt the Tall" and "Matt  The Tall" (item 14).
- UI model test: the groups, their headings, their sequence and the group "No artist name" (item 14). The count and the action scope with a search (item 15). **Use {page name}** when a writable page has the name, and no read-only page in the menu (item 16).
- UI model test: the sheet of item 17 gives the two groups, the start selection and the count on **Add {n} Releases**. Item 19: no sheet when no release has no artist.
- API tests for `POST /feeds/{artist}/releases` (items 20 and 21):
  - It refuses a feed that is not an artist page, a read-only page, a read-only release and a release with a different artist, and it changes nothing.
  - A release with this artist already is in the answer and is not changed.
  - All changes go into one change set as one step.
  - **Undo** of the step puts back the artist, the author, the following publisher and the links of each release.
- Core test: the place comparison gives a changed place when only the artist of a release changes (item 22).
- Core test: the node of item 23 is closed. UI model test: the warning text of item 24 on a wallet of that node, and no warning on a wallet of an open node.

Visual, by a person or by the agent screenshot walk:

- The deep folder notice after **Connect**, with a long path, at 1280 px and at 390 px.
- The mark "Same GUID" in the list of found feeds, and the sheet "Files with the same GUID".
- The groups of "No artist yet" with their heading actions, at 1280 px and at 390 px, in Light and in Dark.
- The sheet "Add releases to {artist}".
- The warning of a closed node on a payee row and on the wallet page.
