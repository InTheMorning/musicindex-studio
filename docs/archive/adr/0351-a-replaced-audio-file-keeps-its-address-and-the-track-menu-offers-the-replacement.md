> Archived: superseded by [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) on 2026-12-23. ADR 0371 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0351: A Replaced Audio File Keeps Its Address, And The Track Menu Offers The Replacement

- Status: Superseded by ADR 0371
- Date: 2026-12-17
- Owner: operator
- Accepted: 2026-12-17 by the operator, through the questionnaire with drawings. The operator selected "Add a menu item" and "Same address".
- Technical choices: items 4 to 6 and 9 to 13 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0040](0040-replace-the-audio-of-a-track.md) item 3, item 6, the alternative "Write the new bytes over the file from before" and the invariant "A replacement does not write over a file in the release folder or on a host". Items 3 to 13 of this record give the new rules.
- Uses: [ADR 0372](../../adr/0372-artwork-and-file-fields.md) for the file sheet. [ADR 0033](0033-a-lossless-import-gives-an-mp3-enclosure.md) for a lossless file. [ADR 0287](../../adr/0287-library-and-file-operations.md) items 31 and 32 for a deletion and a hash name. [ADR 0365](../../adr/0365-file-host-connectors.md) for the confirmation of a new file. [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md) for a `manual` file host.
- Bar: difficult to change later, and opposite choice by mistake. ADR 0040 forbids a write over a file on a host. Without this record, an agent keeps that rule and gives a new address to each replaced file.

## Context

The operator wants to put a new master of a track over the old MP3 file. ADR 0040 already replaces the audio of a track from the track page: **Choose…** on the field "Audio file address", or a drop on that field. The track list of a release does not show this function. Thus the operator did not find it.

ADR 0040 gives the new file a hash name when the release folder has a different file with the same name. The address of the track then changes, and the write deletes the old copy. A new master usually has the same file name. Thus the address changes at almost each replacement.

The local folder and the SFTP connector write a temporary file and then rename it. An S3 upload changes the object in one step. Thus a conditional write over the old file does not show a part of a file. A Blossom host gives each file an address from its SHA-256, so a new file always gets a new address.

## Decision

### The Track Menu

1. The menu **More** of each track row of a release has the first item "Replace the Audio File…". A separator follows it, and then the moves of [ADR 0374](../../adr/0374-interface-components.md).
2. "Replace the Audio File…" opens the file sheet of the field "Audio file address" of that track ([ADR 0372](../../adr/0372-artwork-and-file-fields.md)). The result is the same as **Choose…** on the track page. The track page keeps **Choose…** and the drop.
3. A live item has no "Replace the Audio File…" ([ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md)).

### The Same Address

4. A replacement keeps the address of the old file when all of these conditions are true:
   - The old address is a file of a file host of the release, and the inventory knows its path and its stamp.
   - The connector keeps file names, and it does not give an address from the bytes. Thus Blossom and a `manual` file host give a new address (items 10 and 11).
   - The new file has the same file extension as the old file.
   - No other enclosure or alternative enclosure of a feed of the collection uses the old address. This includes the drafts. A write over a shared file changes the audio of each track that uses it. Thus a shared address gets a new address (operator choice of the main session, 2026-12-17).
5. The new file goes into the release folder with the hash name of [ADR 0287](../../adr/0287-library-and-file-operations.md) item 32 at the selection. The old file stays in the release folder until the write. Thus a discard of the draft keeps the old master. The new file then stays in the release folder as ADR 0040 says.
6. The draft keeps the address of the old file in the enclosure. It changes the length, the media type and the duration from the new file. The draft keeps a mark of the replacement on that path.
7. The write uploads the new bytes to the path of the old file before the feed. The upload is a conditional write with the stamp of the old file from the inventory. When the file on the host changed after the scan, the write stops before the feed, and the file on the host does not change.
8. The confirmation of [ADR 0365](../../adr/0365-file-host-connectors.md) reads the file at that path and compares its SHA-256 with the new file. The feed write starts only after this confirmation.
9. After the feed write, the new file takes the name of the old file in the release folder. The old file leaves the release folder. The Files page then shows one file at that name.
10. When a condition of item 4 is false, the rules of ADR 0040 apply: the new file gets a new address, and the write deletes the old copy after the feed.
11. A `manual` file host keeps the upload sheet of [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md). The sheet names the old file and tells the person to upload the new file in its place when the site can do that. Studio verifies the bytes at the pasted address.

### A Lossless File

12. A WAV or FLAC file gives an MP3 file and a FLAC file ([ADR 0033](0033-a-lossless-import-gives-an-mp3-enclosure.md)). Items 4 to 10 apply to each file separately. The MP3 file keeps the address of the old enclosure. The FLAC file keeps the address of the old FLAC alternative enclosure when the track has one. Each other new file gets a new address.

### Review

13. Review shows a row for each file that keeps its address: "Replaces the audio file at the same address: {path}". The row has the level Warning and this text: "Apps and caches can play the old audio for some time. A write to a file host has no undo."

## Alternatives Considered

- Keep the rule of ADR 0040: a new address at each replacement. Not chosen by the operator.
- Write the new file over the old file in the release folder at the selection. Rejected: a discard of the draft then loses the old master.
- Upload to a temporary name on the host and then move the file. Rejected: the connector interface has no move, and the local folder and SFTP connectors already write through a temporary file.

## Consequences

- The track list gets one menu item, and a user finds the replacement without the track page.
- Apps and podcast indexes keep the address of the track. OP3 counts and links to the file keep working.
- A cache can give the old audio after the write. The Review warning tells the user.
- After the write, the release folder has no copy of the old master.

## Invariants

- A replacement does not change the item GUID ([ADR 0368](../../adr/0368-feed-types-and-feed-identity.md)).
- A write over a file on a host is conditional on the stamp of the inventory, and the feed write follows the confirmation of the new bytes.
- The release folder keeps the old master until the write.

## Checks

Mechanical:

- A Node test: the track row menu model gives "Replace the Audio File…" first for a track, and no such item for a live item (items 1 and 3).
- A Rust test in the core: a replacement of an MP3 on a local folder host keeps the enclosure address. The write puts the new bytes at that path before the feed, and the release folder then has the new bytes at the old name (items 4 to 9).
- A Rust test: a file on the host that changed after the scan stops the write before the feed, and the file on the host keeps its bytes (item 7).
- A Rust test: a new file with a different extension, and a replacement on a Blossom host, give a new address and a deletion of the old copy (items 4 and 10).
- A Rust test: a discard after the selection keeps the old file in the release folder (item 5).

Visual:

- The open menu **More** of a track row at 1280 px and at 390 px.
- The Review row of item 13 at 1280 px and at 390 px.
