> Archived: superseded by [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) on 2026-12-23. ADR 0366 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0360: A Temporary Area With A Final Address, And The Feeds Below A Public Address

- Status: Superseded by ADR 0366
- Date: 2026-12-21
- Owner: operator
- Accepted: 2026-12-21 by the operator, for [finding 201](../../reviews/2026-11-23-ui-findings.md). The operator gave the direction of items 11 to 13 on 2026-12-21. The mockups a to d are in `.studio-dev/mockup-201/` (not in Git). After them, the operator gave the answers of items 1 to 8. Then the operator confirmed the reading of the main session.
- Technical choices: items 2, 5, 7, 9, 10, 14 to 18 are choices of the main session. The operator did not receive them as a question. The operator can change each of them. Items 11 and 12 also have technical choices of the main session, each with its date.
- Changes: [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 23, 27 and 28. A temporary area with a final public address has the steps of "Upload it yourself" (items 1 to 10). Studio finds a layout also from the addresses of the feeds (item 12).
- Uses: [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) items 5 to 10 for the temporary area and the placeholder GUID. [ADR 0352](../../adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) for the Warning of a missing file. [ADR 0327](../../adr/0327-publisher-feeds-announcements-and-show-grants.md) items 19 and 20 for the announcement. [ADR 0222](../../adr/0222-errors-give-a-step-terms-get-a-hint-and-the-first-run-has-two-stages.md) for the step of an error. [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) item 59 for the storage limit.
- Bar: crosses modules (the write pipeline, the connectors, the API routes of a file host and the File hosts page). It is also an opposite choice by mistake: without this record, an agent keeps the request to the final address after a write to the temporary area, and each such write fails.

## Context

- A tester on the server added two releases from Music Index. The tester gave the temporary area the final public address of the site that has these releases. Then a write of a new artist page failed, and each **Try Again** failed (finding 201a).
- The write put the feed file into the area. Then it requested the feed at the final address. The file is not there before the person uploads it.
- The error gave the step "Check the internet connection, then try again." for an address that answered 404 (201b).
- The base address linked no feed (201c). Studio links a feed to a file host only by the GUID of a file that the file host lists. The new page got a name that is not in the style of the site (201d).
- The person had no way to get from the temporary area to the upload of the files with small work.

## Decision

### A Write To A Temporary Area With A Final Public Address

1. A temporary area with a final public address is a private copy of the final place. Studio writes each file into the area at the path that its final address gives.
2. After the write puts the files, it makes no request to the final address. The write is complete when each file is in the area, as for a folder file host. Technical choice, 2026-12-22: before the first write of a feed that Studio linked by its address (item 11), the write reads the feed at the final address one time. Thus it finds a change from outside before it replaces the feed.
3. Review examines each address of the feed that is below the final address. Each such address must be a file in the area after the write, or a file that the site gives at that address at that time. An address with no file in the two places gets the Warning of ADR 0352 for a missing file. Thus the person knows before the upload that the feeds are correct when the files of the area replace the files of the site.
4. After the write, the sheet "Upload it yourself · {host}" opens with the parts of a site that keeps the names (ADR 0359 items 14 and 15): **Download as .zip**, the upload step and **Check**.
5. Studio announces nothing for a feed of the area before **Check** finds the feed file at its final address with the same bytes. Then Studio records the write, and the announcement choice of ADR 0327 item 19 applies.
6. A temporary area with no final public address does not change. Its feeds keep their placeholder GUIDs, and Studio announces nothing for them (ADR 0122 items 5 to 7).
7. The primary button of the card of a temporary area with a final public address is **Check the Upload**. With no final address, it stays **Move All Releases…** (ADR 0359 item 27).

### The Area Becomes A File Host Of "Upload It Yourself"

8. The ⋯ menu of the card of a temporary area with a final public address has **Keep This File Host**, after **Edit**. It changes the area into a file host of "Upload it yourself" that keeps the names. The final address becomes the public address of its folder.
9. The change opens one sheet with the name field of the file host and one button. Above the field, the sheet has two lines: "This area becomes a file host of the type "Upload it yourself". Studio does not remove its files after 7 days." and "Your feeds keep their addresses. You upload the files to your site as before." (choice of the main session, 2026-12-22). It changes no feed: each feed keeps its GUID, its address and the path of each file. Thus it needs no Review. After the change, the server does not delete the files after 7 days, and the storage limit of ADR 0204 item 43 applies. Technical choice, 2026-12-22: the changed file host keeps the folder of the area in the user folder, and its stored kind stays `temporary` with the mark `kept` in its configuration. With `--hold-assets off`, that folder holds the only copy of each audio file and each picture after a write, so a different place can lose a file. Each write, the upload sheet and **Check** work as before the change. The card and the form show the file host as "Upload it yourself", with no text about 7 days. A kept file host needs its public address, and **Edit** refuses an empty address. After the change, the account can add no new temporary area, because the limit of ADR 0122 item 9 counts the stored kind.
10. The text below the field "Final public address" is: "A feed works only at the address in it. Give the address where your files will be at the end. Studio writes no file to that address. You upload the files." With no address, the card has the line "Add the final public address to get your files for an upload." with **Edit**.

### The Feeds Below A Public Address

11. Studio links a feed of the collection that has no file host to a file host by its address. The condition is that the feed address is below the public address of one file host only, and that file host is one of these: a temporary area with a final public address, a file host of "Upload it yourself" that keeps the names, or a folder file host. Studio does this when the file host gets its public address and when a feed comes into the collection. A file host with an API keeps the link by the GUID of a file that it lists. Technical choices, 2026-12-22:
    - A folder file host gets the link only when its folder has a feed file at that path with the GUID of the feed. Thus the list of the feeds that stay read-only is correct ([ADR 0345](../../adr/0345-catalog-and-overview.md) item 114).
    - A temporary area gets the link with no file, also after **Keep This File Host**. Until the first write, the area does not have the feed. In that time, each read of the feed through the file host reads the public address, as a file host of "Upload it yourself" does ([ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) item 2). The first write puts the feed file into the area only when the area has no file at that path.
    - Studio makes no link for a feed that Studio deleted on its file host ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 117). A feed address with a query or a fragment gets no link. A feed whose draft has a move to a file host gets no link. A path that a different feed of the same file host has gets no link. The address that the file host gives for the path must be the feed address, character for character.
    - A temporary area gets no link for a feed with no GUID, and no link for a feed that Studio wrote before. Such a feed stays with no file host.
    - The area can have a feed file with the GUID of the feed at that path. Studio then reads and writes that file, as for a folder file host. When the area has a different file at that path before the first write, Studio starts no draft and writes nothing at that path. The error is "{path} is in this file host already, and Studio did not write it for this feed". Its step is "In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again."
    - The Files sheet permits the delete of that different file, because it is not the feed file. It does not permit a rename of that file. A draft that gets this error did not open, and the page says "Studio could not open the draft." ([ADR 0287](../../adr/0287-library-and-file-operations.md) item 5).
    - Until the first write, only the feed can get a file at its path. An upload of a different file to that path gets the error "{path} is the path of a feed on this file host". Its step is "Give the file a different name, then try again."
    - The public address of the file host can change before the first write. A linked feed whose address is not below the new address then loses the link. It keeps its address and its draft.
    - When a temporary area expires before the first write of a linked feed, the feed loses the link. It keeps its address and its draft ([ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) item 10). The feed keeps the link only when the area has the feed file with the GUID of the feed. A feed with no draft then gets a draft from that file.
    - The button **Use This File Host** of a feed uses these rules for a temporary area.
    - An address with `www.` and the same address with no `www.` are different sites for the link.
12. For a file host of item 11, Studio finds the layout of ADR 0359 item 23 from the addresses of its linked feeds and of their audio files. The path of a file is the part of its address after the public address of the file host. Technical choice, 2026-12-22: a linked release keeps the folder of its audio files for each new file, as ADR 0359 item 24 gives. The layout applies to a release with no such folder. The layout detection of a file host with an API does not change.
13. On a file host with a found layout, a new folder name and a new feed file name use the style of the names that exist there: the character between two words and the letter case. An example is `matt_finlay` on a site with the folder `kulture_collection`. When the names there have different styles, Studio uses its own style.
14. After Studio links feeds, the File hosts page shows one notice, for example: "Studio can now write 2 releases through {name}." The card shows the found layout. Technical choices, 2026-12-22: the name has the quotation marks of the other notices of the page, as in "Studio can now write 2 releases through “{name}”." The notice counts releases and pages, for example "1 release", "1 page" and "2 releases and 1 page". The notice shows after the add of a file host and after the save of a public address in a card.
15. In the form of a new file host, the field "Public address of the folder" starts with the common folder of the addresses of the feeds that have no file host, with the line "Studio found this address from your releases." The person can change it. With no such feed, or with no common folder below one site, the field starts empty. Technical choice, 2026-12-22: the field "Final public address" of a temporary area with no final public address starts in the same way, with the same line. On a server, the form of "Upload it yourself" has the field only when the site keeps the names. The line shows only while the field holds the found address.

### The Step Of An Error At A Public Address

16. When a public address gives an answer with an HTTP status that is not a success, the error names the address and the status. Its step is "Upload the file to that address, or correct the public address of the file host."
17. The step "Check the internet connection, then try again." shows only when no answer came.

### Not In This Record

18. The name of the temporary area, the type that the picker selects at the start and the place of a new artist page do not change. The section "Open Points" gives them.

## Alternatives Considered

- No field "Final public address", with the address only in **Move All Releases…** (mockup d). Not chosen by the operator: the field stays, and Studio treats the area as the final place.
- A move from the temporary area to a new file host of "Upload it yourself", with a Review of each feed. Not chosen: the feeds already have their final addresses, so no feed changes.
- A link of each feed below a public address also for a file host with an API. Not chosen: such a file host lists its files, and the GUID of a listed file is the better proof.
- A request for the feed at the final address after each write, with a Warning in the place of the failure. Not chosen: the file is never there before the upload, so the Warning shows at each write.

## Consequences

- A write to a temporary area with a final public address succeeds, and the person gets the files as one .zip file.
- A person with releases on a site gets these releases on the file host of that site with no search for a GUID.
- Studio can link a feed to a file host that does not hold the files of the feed yet. A write then puts only the changed files into the area or the folder. The Warning of item 3 does not show for a file that the site has.
- The read of item 3 makes one request for each address that is not a file in the area. On a server, the guard of ADR 0057 applies.

## Invariants

- Studio writes no file to the final address of a temporary area.
- Studio announces no feed that **Check** did not find at its public address.
- **Keep This File Host** changes no feed.

## Open Points

- The name of the temporary area. The recommendation of the main session is "Try it here (private)" (201g, mockup a).
- The place of a new artist page on a file host with a found layout. The recommendation is the folder of the artist, for example `matt_finlay/matt_finlay.xml`. Until a decision, ADR 0359 item 25 applies with the name style of item 13.
- The type that the picker selects at the start for a person with feeds from a site (201f).
- The 7 days of an area with a final public address. ADR 0122 item 10 counts from the last write. A person can lose the files before the upload when the person does not select **Keep This File Host**.
- A new temporary area after **Keep This File Host** (item 9). The account can add none, because the kept file host uses the one folder of the area. A new area needs a folder for each area.
- The files of a removed temporary area or of a removed kept file host. **Remove** deletes the record of the file host only when no feed uses it, and it leaves each file in the folder of the area. The confirm text says that the files do not change. A new temporary area then uses the same folder, and its 7 days also apply to the files from before. The recommendation of the main session is that **Remove** deletes the files of the folder and that the confirm text says so. The independent review of task 365 found this point, and the behavior is older than task 365.
- Item 13 for names with more than one style. No real site was examined other than the site of the tester. Studio reads the style only from the names that are a field of the found layout. A folder name that is no field, such as `music`, does not count.
- A move from a file host with an API to a temporary area with a final public address. Item 2 does not give this case. The file host from before gets a pointer to the new address only after a read of that address ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 41 and 45). Thus task 363 keeps that read, and the move is refused until the file is public. The other option holds the pointer until **Check** passes.
- The start value of item 15 for releases on a hosting service. When each feed with no file host is below one folder of a service such as Wavlake, the field starts with that folder. The person cannot upload there. One option shows the start value only for a site that is not a known hosting service.
- A `www.` difference between a feed address and the public address of a file host (item 11). Such a feed gets no link. [ADR 0291](../../adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) items 19 to 22 read a feed at the two addresses. The other option links such a feed and keeps its address.
- The notice of item 14 after a reviewed address change. A change of the public address that moves feeds goes through Review, and the File hosts page is closed in that time. The write that completes the change links the feeds and shows no notice. One option shows the notice on the page that is open after the write.

## Checks

Mechanical:

- A core test: a write of a feed that Studio made, to a temporary area with a final public address, succeeds with no request to that address, and each file is at the path that its address gives (items 1 and 2). No test did such a write before this record.
- A core test: Review gives the Warning for an address with no file in the area and no file on the site, and no Warning for a file that the site gives (item 3).
- A core test: no announcement before a full match of **Check**, and the announcement after it (item 5).
- A core test: the change of item 8 keeps the GUID, the address and each file path of each feed, and makes no draft change (item 9).
- A core test: the link of item 11 for one file host, no link for two file hosts with the address below the two, and no link for a file host with an API.
- A core test: the found layout from addresses (item 12), and the name of a new folder in the style of the names there (item 13).
- A Node test: the card model gives the primary button of item 7 and the menu item of item 8. The form model gives the start value of item 15. The error model gives the steps of items 16 and 17.

Visual:

- The card of the temporary area with and with no final address, the sheet of item 9 and the notice of item 14, at 1280 px and at 390 px.

Human:

- On the server, a write of a page to a temporary area with the final address of a real site, the upload of the .zip file and **Check**.
