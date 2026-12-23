> Archived: superseded by [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) on 2026-12-23. ADR 0382 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0346: A Copy Finds The Fee Of The Source Host, A Hidden Feed Waits For No Read, And A Removed Feed Leaves No Folder

- Status: Superseded by ADR 0382
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-15 by the operator, through the questionnaire with drawings of findings 128, 188 and 192 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected the proposal of each finding.
- Technical choices: items 2, 6, 7, 10 and 11 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) item 7. Item 1 of this record adds a fourth value to its list.
- Changes: [ADR 0326](0326-feed-check.md) item 25. Items 4 to 7 of this record give the notice after a write of a hidden feed.
- Uses: [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 9 and 10 for the check boxes of the copy form. [ADR 0373](../../adr/0373-editor-pages-and-fields.md) item 31 for a hidden feed. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 12 to 14 and [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 15, 18 and 20 for the undo of a removal. [ADR 0385](../../adr/0385-collections-and-account-transfer.md) items 26 to 30 for the export. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the split of the core and the UI.
- Bar: crosses modules. The copy values, the announcement and the library are in `studio-core`, and the routes are in `studio-api`. The UI also changes.
- Bar: opposite choice by mistake. An agent can make the opposite choice by mistake. Without this record, an agent keeps the fee of the source host and sends a podping for each hidden feed. It also keeps the folder of a removed feed.

## Context

Three findings of the walks of 2026-12-06 and 2026-12-14 have one cause. Studio keeps a value or a state after a change that makes it unnecessary.

- Finding 128. The copy of a Wavlake release kept the fee "Wavlake" `wavlake@wavlake.com` 10 %. The copy form offered to leave out the website of the source host, but not the fee. [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) item 7 finds a recipient of the source host only when it has a different `customValue` in each track.
- Finding 192. A hidden feed showed "Music Index has not read your write" for nine days. Music Index does not read a hidden feed, so the notice cannot end. The core sends the podping also for a hidden feed.
- Finding 188. A removal from the collection keeps the release folder in the library. The export of task 329 takes only the folders of the feeds of the collection, but the folders stay on the disk.

## Decision

### The fee of the source host (finding 128)

1. The list of [ADR 0291](0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) item 7 gets a fourth value: a recipient whose address has the form `name@domain`, when `domain` is the host name of the source feed address or a domain above it. An example is `wavlake@wavlake.com` for the source `feeds.wavlake.com`.
2. The domain must have at least one dot. A recipient that item 7 already finds shows one time.
3. The form shows the recipient with the check box of ADR 0291 item 9, "Leave out the fee", with its name, its split and its address. The check box is selected at the start, as each check box of item 9.

### A hidden feed (finding 192)

4. A write of a hidden feed ([ADR 0373](../../adr/0373-editor-pages-and-fields.md) item 31) sends no podping and starts no read requests to Music Index. The feed page shows no notice "Music Index has not read your write" for it.
5. The Review of a hidden feed shows the line "This feed is hidden. Music Index and the apps do not list it."
6. One write is an exception: the write that changes a feed from not hidden to hidden sends the podping, so that Music Index reads the block. That write also shows no notice.
7. A stored write of a feed that is now hidden gives no notice. The notice of an earlier write of that feed goes away.
8. A write that changes a feed from hidden to not hidden sends the podping. It shows the notice of ADR 0326 item 25, as each other write does.

### The folder of a removed feed (finding 188)

9. The undo record of a removal from the collection ends as [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 13 and [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 15, 18 and 20 give. Then the core deletes the release folder of that feed in the library. A removal with no undo ([ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 12 and 14) deletes the folder at the removal.
10. A file in that folder that a feed of the collection still uses stays. The core then deletes only the other files.
11. Studio offers one time to delete the folders of the library that no feed of the collection uses. The tab **Data** of Studio Settings shows the line "{n} folders in the library belong to no feed." with **Delete Them…**. The sheet lists each folder with its size, and **Delete the Folders** deletes them. **Not Now** closes the sheet. The line then stays until a delete or **Dismiss**, and Studio does not show it again.
12. The delete of items 9 to 11 changes only the library on this computer or on the server. It does not change a file on a file host.

## Alternatives Considered

- Finding 128: keep the fee, and the artist removes it on the tab **Payments**. Not chosen by the operator: the artist must find the fee alone.
- Finding 192: send no podping also for the write that hides the feed. Not chosen by the main session: Music Index then keeps the last version that it read, and it continues to list the feed.
- Finding 188: keep the folders, and only the export leaves them out. Not chosen by the operator: the disk keeps the files of feeds that the user removed.

## Consequences

- A hosting service can take a fee with an address on its own domain. A copy from that service gives the artist the full split at the start.
- A domain above the host name can be a shared domain. A different person can have an address on that domain, and that recipient also shows in the group. The check box lets the user keep it.
- The user cannot get back a deleted library folder from Studio. The files on the file host stay.

## How This Decision Is Checked

Mechanical:

- A core test: a copy of a feed from `feeds.wavlake.com` with the recipient `wavlake@wavlake.com` in each track gives that recipient in the values of the source host. A recipient `artist@strike.me` is not in it (items 1 and 2).
- A Node test: the copy form model gives the check box "Leave out the fee", selected at the start, for the recipient of item 1 (item 3).
- A core test: a write of a hidden feed sends no podping. The write that hides the feed sends one (items 4 and 6).
- A Node test: `writeNotice` gives no notice for a feed that is hidden, also for a stored write with no reply (items 4 and 7).
- A core test: the end of the undo record of a removal deletes the release folder. A file that a different feed uses stays (items 9 and 10).
- A core test: the list of item 11 gives each library folder that no feed uses, and no folder of a feed.

Visual, from agent screenshots at 1280 px and 390 px in the dark and the light theme:

- The copy form of a Wavlake release shows "Leave out the fee" with the split and the address.
- The Review of a hidden feed shows the line of item 5, and its feed page shows no wait notice.
- The tab **Data** shows the line of item 11, and the sheet lists the folders.
