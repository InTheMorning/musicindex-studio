> Archived: superseded by [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) on 2026-12-23. ADR 0366 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0348: A File Host Edit Moves The Folder Or The Public Address Of Its Feeds

- Status: Superseded by ADR 0366
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-13 and 2026-12-15 by the operator, through the questionnaires with drawings of finding 167 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). On 2026-12-13 the operator selected "Count + Show list" for the folder and "Build the move now" for the public address. On 2026-12-15 the operator selected "Pointer file + all hosts".
- Technical choices: items 3, 4, 9, 11 and 12 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Uses: [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 7 for the address of a feed on a folder file host. ADR 0299 items 64 and 68 for `itunes:new-feed-url` and the pointer file, and item 168 for a redirect. [ADR 0336](../../adr/0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 15 and 19 to 21 for the path of a feed in a folder, **Write to the Folder** and **Check the Addresses**. [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 7 and 29 for **Choose Folder…** and **Edit**. [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) item 8 for a first public address.
- Bar: crosses modules (the connector routes in `studio-api`, the move plan in `studio-core`, and the File hosts UI). An agent can also make the opposite choice by mistake. Without this record, an agent keeps the save of a new public address with no move, as the route does now.

## Context

Finding 167. **Edit** of a folder file host shows only Name and "Public address of the folder". The folder does not show. The route `update_connector` saves a new public address with no warning. Each feed of the file host then has a different address in the collection, but no file and no app knows it.

The folder is the copy on this computer that the user uploads. The public address of the folder gives the address of each feed ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 7). Thus a new folder changes no public address, and a new public address moves each feed.

## Decision

### A new folder

1. On the desktop, **Edit** of a folder file host has the field Folder with **Choose Folder…**. The form of a new folder file host has the same field ([ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 7). On a server, the field is a text field.
2. The user can select a different folder when the file host has files. Then the field shows "Studio moves {n} files to this folder. The public addresses stay the same." Below the line, the closed row "Show the {n} files" opens the list of the paths. With no files, the line is "The folder has no files. Nothing moves."
3. **Save** moves each file to the same path below the new folder. Studio copies each file, compares the copy, and then deletes the file in the earlier folder. When a copy fails, Studio deletes no file, and the file host keeps the earlier folder.
4. When the new folder has a different file at one of the paths, **Save** moves nothing. The sheet names that file.

### A new public address

5. A file host with no public address can get one, as now ([ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) item 8).
6. The user can change an existing public address when the file host has a feed that Studio wrote. Then the form shows "{n} feeds get a new address." **Save** then opens the Review of the move of each of those feeds. The draft of each feed gets its new self link and `itunes:new-feed-url` with the new address ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 64).
7. After that Review, a folder file host uses **Write to the Folder** and the sheet of **Check the Addresses** ([ADR 0336](../../adr/0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 19 to 21). Studio announces only each feed that the check finds at its new address.
8. For each feed, the Review offers **Save the Pointer File**, as [ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 68 does. The pointer file is the last written feed with an `itunes:new-feed-url` that names the new address. The user uploads it at the old address.
9. The sheet of **Check the Addresses** also lists each pointer file with its old address. It shows "✓ Points to the new address" when the file at the old address names the new address.
10. Items 6 to 9 also apply to the public address of an SFTP file host and of an S3 file host.
11. On an SFTP or S3 file host, the old address and the new address can name the same stored file. Then Studio writes each feed at its path with the new self link and `itunes:new-feed-url`, and it writes no separate pointer file. The Review says "Apps that use the old address find the new address only while the old address gives these files."
12. A feed that Studio did not write to the file host gets the new address with no Review. It has no public file at the old address.

## Alternatives Considered

- Show the folder as text that the user cannot change. Not chosen by the operator: the user cannot use a different folder.
- No pointer file. Review tells only that apps with the old address lose the feed. Not chosen by the operator.
- Pointer files only for a folder file host. Not chosen by the operator.

## Consequences

- A change of the public address is a move of each written feed, with one Review and one upload.
- The user must upload the pointer files at the old site. Studio cannot write there.
- A redirect from the old address stays out of scope ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 168).

## How This Decision Is Checked

Mechanical:

- An API test: a new folder moves each file to the same path, and the public address of each feed stays the same (items 2 and 3).
- An API test: a new folder with a different file at a path moves nothing and names the file (item 4).
- An API test: a new public address with a written feed gives the count of item 6 and a move draft with the new self link and `itunes:new-feed-url`. The connector does not change before the Review (item 6).
- A core test: the pointer file of item 8 names the new address in `itunes:new-feed-url`.
- A Node test: the model of the sheet of **Check the Addresses** gives "✓ Points to the new address" for a pointer file that names the new address (item 9).
- An API test: the same change on an SFTP file host and on an S3 file host gives the move draft (item 10). With one stored file for the two addresses, it gives no pointer file (item 11).
- An API test: a feed with no write gets the new address with no move draft (item 12).

Visual, from agent screenshots at 1280 px and 390 px in the dark and the light theme:

- **Edit** of a folder file host shows the Folder field with **Choose Folder…**, the line of item 2 and the open row "Show the {n} files".
- **Edit** with a new public address shows "{n} feeds get a new address."
