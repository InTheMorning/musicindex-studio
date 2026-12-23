# Studio v1 Task 278: A File Host For An Upload By Hand

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: the Sara Jade tutorial of 2026-12-02 and the operator request of 2026-12-03.
Decisions: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md). Each item number below is an item of the archived ADR 0293. The item map of ADR 0366 gives the new item.

Status: built. Each gap of the walks is closed. The operator check is a walk with a real Bandzoogle account: the upload of each file, the copy of its address, and whether a replaced file keeps its address.

- Packet 278a is built. The records of item 3 are the table `manual_host_files` in `collection.rs`. `ManualHost` refuses each read, list, stat, write and delete with the kind "unsupported", and `Connector::is_manual` gives the kind to the pipeline. Item 10 is not built, because the address of a feed is known only after packet 278b.
- Packet 278b is built. The session is in the core module `manual_upload.rs`, and the routes only call it. A review by `gpt-6-astra` found six defects, and the main session corrected each one:
  - The write read the known address again after the person replaced the file there. The write now uses the snapshot of item 13 as the live file.
  - A file larger than 5 MiB failed the check. `Web::hash_file` now reads a file in blocks and gives its size, SHA-256 and media type.
  - The session kept the raw draft, but the write applies `one_cover`. The session now keeps `pipeline::written_bytes`.
  - With `--hold-assets off`, the expiry could remove the local file of an open session or of an accepted file. `Collection::manual_upload_keeps` now stops that.
  - A second paste on a settled row did not change the draft. Each row now keeps `applied_address`, and the settle replaces it.
  - **Use It Anyway** recorded the local media type. It now records the media type of the answer.
- The main session also corrected these defects: the feed row gave **Save File** before each file row was checked, and the editor could not open a feed after a manual write, because `ManualHost::read` refused each read. `ManualHost::read` now reads the known public address of a path (item 2), with `ManualReads` in `HostEnv`.
- Item 25 (a draft with the bytes of the hosted file has no session) is not built. Packet 278c does not need it.
- Packet 278c is built. The main session corrected these defects of the ChatGPT diff:
  - The feed row showed **Review the Feed** before each file row was checked. The session answer now gives `files_done`, and the feed row has three states: it waits, it asks for Review, or it is ready.
  - **Save the Feed** sent the diff ID of the Review props. It now sends the approved diff ID of the session.
  - A verified upload did not end as a write does. It now clears the diff, loads the draft, calls `onWritten` with the feed row and closes Review.
  - The rows touched the left edge of their group (R-FIT-3). Each row now has the class `upload-row`.
- The walk of packet 278c found two defects in the core, and the main session corrected them in the same commit:
  - A copy to a `manual` file host kept the addresses of the source, because `reference_url` refused a placeholder. A move to a `manual` file host now gives each file its placeholder and adds no copy and no hold (item 33, first sentence).
  - A copied track has an OP3 prefix in front of its placeholder, and the sheet did not find it. `media::plain_address` keeps a placeholder, and the replace keeps the OP3 prefix in front of the pasted address (item 36).
- The walk of 278c: "Sink or Swim (EP)" copied to the file host "Bandzoogle" gives seven rows. A local web server serves the first track, and its row shows "✓ checked". The add form and the sheet pass the fit check at 390 px and 761 px.
- Packet 278d, steps 1, 2 and 6, is built: the warning of item 28, the move of item 29 (`manual_upload::use_new_address`) and the fill of item 32 (`pipeline::fill_feed_url`). A verified address replaces a different `feedUrl` of a link with the same `feedGuid`.
- Packet 278d, steps 3 to 5, is built:
  - Item 30: a change set writes each release before its pages. A feed on a `manual` file host opens the upload sheet in the change set and in the linked write of Review. No walk examined these two places. The Node test examines only the write order.
  - Item 33: Review of a move away from a `manual` file host shows the notice "The old files stay on {host}." with **Save the Pointer File**. `manual_upload::pointer_file` makes the file from the last verified write. The move deletes nothing on the host.
  - Items 34 and 35: the retire write is an upload of the feed file by hand. The delete sheet lists the addresses that `manual_upload::delete_addresses` gives, and **I Deleted These Files** reads each address with `manual_upload::check_deleted`.
  - The main session corrected these defects of the ChatGPT diff. The start of a draft on a `manual` file host did not read the hosted address (item 13). Now it reads it, and it uses the last verified write only when the address gives no file. The notice of item 33 did not say what to do with the pointer file. After a check, the delete sheet did not say that the listed files are still on the host. The addresses of the list broke inside words at 390 px.
  - The walk scripts `p278f` and `p278g` in `.studio-dev/sj-f46` examined the notice of item 33 and the save of the pointer file. They also examined the retire by hand, the list of item 35 before and after a check, and the deleted state after the person deleted the files. The fit is clean at 390 px and 761 px. The walk also corrected a break of the line "Announcement" of the feed facts at 761 px.
- Packet 278e: step 2 to step 7 of the Sara Jade tutorial page use Bandzoogle, with the screenshots of the walk below.
- The tutorial walk of packet 278e in `.studio-dev/sj-bz`, script `t1`, starts from empty data. It adds Bandzoogle as the first file host, makes the artist page and copies "Sink or Swim (EP)", both on Bandzoogle. The main session corrected these defects:
  - The card of a `manual` file host showed the fields of a folder on this computer and **Find Other Feeds**. It now shows "Upload by hand", the text of item 1 and the line "A replaced file", and its edit form has only the name.
  - After the upload of a release, Review closed and did not write the linked pages (item 30). Now Review continues with the pages after the upload. A page whose draft got the new address of the release (item 32) has a new change. Review then stops with the notice "The release is written. Its address is now in “{page}”, …" and the button **Open {page}**.
  - The public address of the write result broke inside a word at 390 px.
  - The walk then found a loop. Each upload put a new `feedUrl` into the other feed of a link, and Bandzoogle gives a new address at each upload. The operator amended ADR 0293 items 31 and 32: a link to a feed on a `manual` file host has only the `feedGuid` while the site does not keep an address on a replace. `manual_upload::link_url` gives the `feedUrl` of a link, and the links of `publisher.rs`, `credits.rs` and `playlist.rs` use it. The walk now uploads the release and the artist page one time each, and neither has a change after that.
  - The footer of Review said "No podping: this feed has no public address." for a first upload. It now says "Studio announces the address that you paste." (item 27).
  - The simplified Review showed a brought file as `pending:{folder}/{name}`. It now says "cover.jpg, at its address after the upload" (`pendingText` in `review.js`).
  - The closed sheet of the release and the sheet of the page had the same field ID, and the buttons of the feed row did not have the layout of a file row. Each field ID now has the feed ID.
  - Item 25 holds with no change: a draft that starts from the uploaded bytes has no change and no operation, so Review shows no write button. A core test guards it.
  - The delete list named only the last earlier address of the feed. Schema 61 adds the table `manual_feed_addresses`, and each verified upload records its address. The delete list names each one.
  - The walk `.studio-dev/sj-bz` script `t2` made a change set that renames the recipient of the release. **Write 1 Feed** opened the upload sheet, the new address showed "Before" and "Now", and **Use the New Address** wrote the feed. The change set then showed "Written", and the fit is clean.
- The full walk of packet 278e ran with a local server in place of Bandzoogle and a helper that uploads each file through its **Save File** ticket. The copy of "Sink or Swim (EP)" checked six files, asked for **Review the Feed**, and wrote the feed at `/files/1449863/sink-or-swim-ep-1.xml`. A second change at `/files/1449864/sink-or-swim-ep-2.xml` showed the warning of item 28, and **Use the New Address** recorded the move. The feed has a random version 4 GUID. The walk found two defects, and the main session corrected them:
  - A sheet that opened again after the file rows showed only an error, because Review still had the older diff. The sheet now shows the saved session, and its feed row offers **Review the Feed**.
  - At 390 px the warning of item 28 went past the sheet. Each row now has one column of `minmax(0, 1fr)`, and the address lines can break.

Read ADR 0293 first, with ADR 0007, ADR 0015, ADR 0255 items 5 to 12 and ADR 0283 items 108 to 116. The packets change the same files. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector kinds | extend | crates/core/src/connector.rs | The factory near line 556 makes a connector from its kind. Add the kind `manual`. |
| Write pipeline | extend | crates/core/src/pipeline.rs | `write_draft` near line 4802 checks the live file, keeps a snapshot, uploads and records. Add the verify step of item 20. |
| New feed | extend | crates/core/src/pipeline.rs | `new_feed_with` gives the GUID and the self link of a new feed. |
| Host records | extend | crates/core/src/inventory.rs | The inventory records the copies of a file on a host. Add the records of item 3. |
| Collection | extend | crates/core/src/collection.rs | The tables of connectors, files and sessions. Add the upload session of item 24. |
| Outside check | reuse | crates/core/src/outside.rs | `read_hosted` reads a public address. Use it for each read of a pasted address. |
| Links | extend | crates/core/src/publisher.rs | The links of ADR 0255. Add the link with no `feedUrl` and its fill (items 31 and 32). |
| Save to the computer | reuse | crates/api/src/media.rs | The media ticket and `/media/download` save a file in the browser and in the desktop app. `saveTicket` in `crates/api/ui/app.js` starts it. |
| Add a file host | extend | crates/api/ui/app.js | `AddHostForm` near line 1459 gives the types of file host. |
| Welcome step 2 | extend | crates/api/ui/welcome.js | `hostTypeOptions` gives the rows of step 2. |
| Retire and delete | extend | crates/api/ui/feeddelete.js | `retireSteps` and `deleteChoices` give the Retire block and the delete sheet. |
| Review | extend | crates/api/ui/editor.js | The Review sheet and its write button. |
| Sheet fit list | extend | tools/sheets.json | Each new sheet goes into this list in the commit that adds it (ADR 0214). |

## Packet 278a: The Kind `manual`, The GUID And The Self Link (Items 1 To 3 And 6 To 11)

Files: `crates/core/src/connector.rs`, `crates/core/src/pipeline.rs` (only `new_feed_with` and the self link), `crates/core/src/collection.rs` (only the connector config and a new table for item 3), `crates/core/src/inventory.rs`, tests in `crates/core`.

1. The connector kind `manual` with the config `{ "keeps_address_on_replace": false }`. It has no secret. Its read of a path, its list, its write and its delete give an error of the kind "unsupported". Its public address of a path is none.
2. A table for the files of a `manual` file host (item 3): the library file, the pasted address, the length, the media type and the SHA-256.
3. `new_feed_with` gives a feed on a `manual` file host a random version 4 GUID (item 6). A move keeps a GUID (item 7). A placeholder GUID that moves to a `manual` file host gets a random GUID, with the change of each `feedGuid` that names it (item 8, as ADR 0122 item 8 does).
4. The self link of a feed on a `manual` file host follows items 9 and 10.
5. Tests of the items "Items 6 to 8" and "Items 9 and 10" of "How This Decision Is Checked". Each failure message names ADR 0293 with its item and the fix.

## Packet 278b: The Upload Session In The Core And The API (Items 12 To 27)

Files: `crates/core/src/pipeline.rs` (the session and the verify step), `crates/core/src/collection.rs` (the session table), `crates/core/src/inventory.rs` and `crates/core/src/discover.rs` (only the skip of step 9), `crates/api/src/media.rs` (only the ticket of step 2), `crates/api/src/routes.rs`, `crates/api/src/lib.rs` (the routes), `crates/api/src/tests.rs`.

1. `POST /api/v1/feeds/{id}/upload-session` starts a session for the approved diff (item 13). It checks the live file and keeps the snapshot. It gives the rows of item 14 and the feed row.
2. `GET` of the session gives its rows, with a media ticket for **Save File** of each row (item 15). A file row gets a ticket for its library file. The feed row gets a ticket of a new target in `media.rs`: the approved feed of the session, with the ID of the feed and the ID of the approved diff and no bytes, as a file ticket holds only an ID (ADR 0109 item 5). `/media/download` with that ticket repeats the check of item 13 (item 19), asks the core for the bytes of the approved diff, and saves them with the name of the feed file. A ticket for a diff that is no longer approved gives an error. This is a choice of the main session.
3. `POST .../rows/{row}/address` with the pasted address reads the file and gives `checked`, `different` or `read_failed` (items 16 and 17). `POST .../rows/{row}/accept` is **Use It Anyway**.
4. When each file row is checked, the core puts the addresses into the draft and gives the new diff ID (item 18).
5. `POST .../feed/address` checks the live file again (item 19), reads the pasted address and compares the SHA-256 with the approved bytes. The same bytes record the write through `pipeline::write_draft` with the approved diff ID (item 20). A different address gives `new_address` with the two addresses (item 28). Different bytes give `different_file` (item 22). Design of the write (a choice of the main session): `write_draft` does not change. The route makes the `Hosts` of the write with a verified `ManualHost` in place of the `manual` connector of the feed. `ManualHost::verified(path, live, sha256)` holds the path of the feed, the live file that the check of item 19 read at the known address (`None` for a first upload), and the SHA-256 of the approved bytes. Its `read(path)` gives that live file, so the conflict check and the snapshot of `write_draft` work as for each host. Its `write(path, bytes, expected)` writes nothing. It gives a `Version` only when `path` is the feed path and the SHA-256 of `bytes` is the verified SHA-256, and else the error "unsupported" (item 20). A plain `ManualHost` keeps the behavior of packet 278a. The draft of a feed on a `manual` file host has no upload operation for a library file, because item 18 puts the pasted addresses into the draft. After the write, the core records the verified address as the feed address and in `manual_host_files`.
6. An edit of the draft ends the approval of the feed row (item 23). The session stays in the collection (item 24). A draft with the bytes of the hosted file has no session (item 25).
7. After the write: the announcement of the verified address (item 27) and the record of the bytes for the outside check (item 26).
8. Item 10: when the check box of item 1 is on and the feed has a verified address, the next upload has the self link with that address. The core sets it in the draft before the diff.
9. A `manual` file host has no file list. Each caller of `Connector::list` and `Connector::stat` (`inventory.rs` and `discover.rs`) and each refresh of the file host card must skip a `manual` file host, or use the records of item 3. A manual file host must not show an error for an unsupported list.
10. Tests: each API test of "How This Decision Is Checked" for items 2, 10, 13, 14, 16 to 20, 22 and 23, with a local web server. No test sends a request to a host outside the computer (ADR 0045).

### Corrections Of The First 278b Diff

The main session examined the first diff of packet 278b and asks for these corrections before the commit:

1. Move the session logic into a new core module `crates/core/src/manual_upload.rs`: the typed row and its status (an enum, not a text), the refresh of the rows, the check of a pasted file address, **Use It Anyway**, the settle of item 18, the live check of items 13 and 19, and the verify of item 20 with the verified `ManualHost` and `pipeline::write_draft`. The core reads each address with `outside::read_hosted`. Each route and `/media/download` only parse the request, call the core and make the JSON. The live check is one core function, used by the start, the feed ticket and the write.
2. Remove the record with `LibraryFileId(-feed_id)`. The address of the feed is `public_url` of the feed row after `set_feed_location`. `ensure_manual_self_link` reads it there. `manual_host_files` holds library files only.
3. Remove each `let _ = connector_id;` and each unused value.
4. Give each new public function and type a doc comment in Simplified Technical English.
5. Keep the tests, and move each test of the session logic to the core where it does not need HTTP. Keep the API tests of the routes.
6. The flow of item 18 needs the UI of packet 278c to start the session again with the new diff ID after **Review the Feed**. Keep this. Write it in the doc comment of the start function.
 The Upload Sheet And The Add Form (Items 1, 4, 5 And 12 To 25)

Files: `crates/api/ui/app.js` (only `AddHostForm` and the host card), `crates/api/ui/welcome.js`, `crates/api/ui/editor.js` (only Review and the new sheet), a new model module `crates/api/ui/manualupload.js` (`upload.js` is the import of music files), Node tests, `tools/sheets.json`.

1. "Upload by hand" in **Add a File Host** and in the Welcome step 2, with the text and the check box of item 1.
2. The write button of Review reads **Upload by Hand…** for a feed on a `manual` file host.
3. The sheet "Upload by hand · {host}" of items 14 to 22, with the words of the ADR. A model function gives the rows, the head "{done} of {n}" and each row text. The Preact code only renders it.
4. The sheet goes into `tools/sheets.json`.
5. Node tests of the row model. Each failure message names ADR 0293 with its item and the fix.

## Packet 278d: A New Address, Links, Moves And Retirement (Items 28 To 36)

Files: `crates/core/src/publisher.rs`, `crates/core/src/pipeline.rs` (only the move and the link fill), `crates/api/src/routes.rs`, `crates/api/ui/editor.js` (only the warning of item 28 and the move text), `crates/api/ui/feeddelete.js`, tests.

1. The warning of item 28 with **Paste Again** and **Use the New Address**, and the move of item 29.
2. A link to a feed with no known address has no `feedUrl` (item 31). The fill of item 32 after a verified address.
3. A change set with a feed on a `manual` file host shows **Upload by Hand…** for it, the release first (item 30).
4. The move away from a `manual` file host and **Save the Pointer File** (item 33). Packet 278c built the move to a `manual` file host.
5. The retire and the delete list of items 34 and 35.
6. Tests of items 28, 29, 31, 32 and 35 of "How This Decision Is Checked".

## Packet 278e: The Tutorial

The main session does this packet. It walks a copy of "Sink or Swim (EP)" to a `manual` file host named "Bandzoogle" with a local web server in place of Bandzoogle, and changes step 2 of the Sara Jade tutorial page.

## Constraints

- No feed rule in the UI (ADR 0065). The core reads the addresses, compares the bytes, sets the GUID, the self link and the links. The UI makes the words only.
- A write goes only through `pipeline::write_draft` with the ID of an approved diff (ADR 0007, ADR 0015).
- No secret goes into a log, an API answer or the collection database (ADR 0003). The kind `manual` has no secret.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each function works from the keyboard.
- No test sends a request to a host outside the computer (ADR 0045).
- Do not commit. Do not change a file outside the files of the packet. Keep each existing code comment. When an API answer changes its shape, change each UI reader of it. Leave the change in the working tree and report it.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0293 does not give, stop and report. Do not decide it.

## Mechanical Acceptance Criteria

- Each packet: `cargo test -p studio-core`, `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings` and `tools/node --test crates/api/ui-tests/*.test.mjs` pass, with the new tests of the packet.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px and with the sheet check at 390 px and 761 px. They are open until that check runs.

- Packet 278c: the add form with "Upload by hand", and the upload sheet with one checked row and one open row.
- Packet 278d: the warning of item 28.
- Packet 278e: a full walk from the copy to a verified upload of the feed file on the local web server.
