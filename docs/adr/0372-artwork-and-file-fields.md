# ADR 0372: Artwork And File Fields

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0025](../archive/adr/0025-studio-serves-cover-art.md), Cover art in the editor.
- Supersedes: [ADR 0060](../archive/adr/0060-the-album-cover-keeps-the-form-of-its-feed.md), Cover tags and feed form.
- Supersedes: [ADR 0062](../archive/adr/0062-a-file-picker-for-each-file-field.md), The file picker.
- Supersedes: [ADR 0070](../archive/adr/0070-a-cover-opens-the-artwork-sheet.md), The Artwork sheet.
- Supersedes: [ADR 0076](../archive/adr/0076-an-op3-switch-on-feed-settings.md), OP3 statistics.
- Supersedes: [ADR 0109](../archive/adr/0109-images-and-audio-load-from-their-hosts.md), Media from file hosts.
- Supersedes: [ADR 0125](../archive/adr/0125-each-file-target-shows-that-it-takes-a-drop.md), File drop targets.
- Supersedes: [ADR 0147](../archive/adr/0147-the-nostr-and-artwork-rows-show-a-preview.md), Previews in rows.
- Supersedes: [ADR 0202](../archive/adr/0202-an-http-image-shows-from-its-https-address.md), HTTPS previews of HTTP images.

## Context

Studio shows and edits artwork and file addresses in feed drafts. A file field accepts an address, a file selection, an upload or a drop. Studio uses the feed's cover tags and shows each track's audio facts. The browser loads hosted media from its file host. Studio supplies previews and playback for files that only the library holds. The OP3 switch controls download statistics for a release.

## Decision

### Cover Tags

1. The core models the channel RSS `<image>` with the children `url`, `title`, `link` and `description`. The editor changes only `url`, and the writer preserves the other children. The `url` is an address field under [ADR 0371](0371-tracks-audio-files-and-dates.md) item 1. Host operations change it as they change `itunes:image`. See [ADR 0384](0384-library-and-file-operations.md) item 17.
2. Each channel has one field, "Cover image address". It shows the `href` of `itunes:image` first, or the RSS `<image><url>` if the channel has no `itunes:image`. The same rules apply to release, publisher and playlist channels.
3. An edit, a file selection or an upload preserves the cover tags in use. The UI sends the address in `image`. The core applies `keep_cover_form` at draft save. The step makes a change only when the sent `image` differs from the draft `image`. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 15, 17 and 22.
   - A channel with only RSS `<image>` changes only its `url`. This preserves the DeMu form.
   - A channel with only `itunes:image` changes only its `href`.
   - A channel with the two tags gets the address in each. The diff shows each changed element.
   - A channel without a cover tag gets `itunes:image`.
   - After the save, the UI shows the cover that the core returned. If the user changed the cover during the save, the UI keeps that edit. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 15.
4. To remove the cover, the UI sends empty text in `image`. When this changes `image` under item 3, the core removes each cover tag. It removes the full RSS `<image>`, because that element requires a `url`.
5. When the two tags have different addresses, the editor shows the RSS address below the field. The note reads "The RSS image tag has a different address: {address}. A write gives it the address of this field." **Use This Address** sets each tag to the RSS address. An edit sets each tag to the new address. Until then, the draft keeps the two addresses.
6. For a write through Review, the diff and the write give the RSS `<url>` the `itunes:image` address if the addresses differ. The diff shows the change before the write. For a granted write, the scope of [ADR 0364](0364-connected-apps-and-grants.md) items 47 and 48 applies.
7. The editor shows the track's `itunes:image` when it has one. An item without one shows the channel cover. This fallback is for display. The writer does not copy the channel cover into the item. In the track list, the release cover has the opacity of a disabled control. See [ADR 0383](0383-catalog-and-overview.md) item 138.

### Artwork Sheet And Row Previews

8. Each cover in an editor page header is a button. Click, Enter or Space opens the Artwork sheet for that cover. On a track page, the release cover opens the release sheet and the track cover opens the track sheet.
9. The accessible name is "Artwork of" followed by the title. The tooltip is "Change the artwork". The cover has the usual button hover and focus styles and a pointer cursor. It has no badge or new marker.
10. The cover in the outline head follows the navigation action of [ADR 0376](0376-shell-navigation-and-page-fit.md) item 40. It opens the first tab of the feed.
11. The Artwork sheet uses the shared sheet dialog, `useSheet`. The title is "Artwork · {title}". The sheet has these parts in sequence.
    1. A large image preview in the shape of musicindex ADR 0021 R-ART-4.
    2. "Cover image address" for a feed or "Track image address" for a track, with the file picker.
    3. The RSS address note for a feed with different cover addresses.
    4. "More artwork" for a release and for a track. See [ADR 0373](0373-editor-pages-and-fields.md) item 42.
12. A track without its own image shows the release cover with "Uses the release cover". For a track with its own image, **Use the Release Cover** removes the track image from the draft.
13. Each edit goes into the draft immediately. The sheet footer has one button, **Done**. It closes the sheet. Escape also closes the sheet. The write follows [ADR 0369](0369-review-and-write.md) items 1 to 4.
14. Each artwork field is in its item's sheet only. The page gives one "Artwork" row to open the same sheet. Its summary gives the image and the number of other images. Examples include "Cover · 2 more images", "No cover", "Own image · 1 more image" and "Uses the release cover". See [ADR 0373](0373-editor-pages-and-fields.md) item 15 for the row position.
15. The "Artwork" row shows the same image as its page header. It uses the release cover for a track with no image. If the address is empty, the row has no preview. During an image load and after a load failure, the preview tile has the background `--level-3`. It shows the Studio mark in the color of the kind.
16. A preview is 32 px and comes before the row label. A person picture is circular. An artwork image has small rounded corners. An Artwork row with an image address and a Nostr row with a valid key keep space for the picture.
17. The "Nostr profile" row of a feed, the "Nostr" row of a credit and a person's key row request the profile when shown. The request is `POST /nostr/resolve`. The server sends the relay request in server mode. The relays receive the key. An invalid key makes no request.
18. The short key shows while the request runs and if the request fails or finds no profile. A name from the feed or the form takes precedence over the profile name. A profile with a name and no picture shows the initials.
19. Studio stores no profile result from this request.

### File Picker And Replacement

20. The file picker needs the release folder of a feed. A location without that folder keeps its own field. See [ADR 0374](0374-interface-components.md) item 24.
    - Each field that uses the picker keeps its text field for typing or pasting. The adjacent **Choose…** action button opens the picker. See [ADR 0374](0374-interface-components.md) item 10.
    - Image fields include the release, publisher and playlist covers, the track and live show images, and the "More artwork" addresses. The music podcast channel also has the cover field. Its episodes have no edit controls in phase 1. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) items 12 and 15.
    - The audio field is "Audio file address" on a track. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 24 for live shows.
    - Lyrics fields use this picker under [ADR 0373](0373-editor-pages-and-fields.md) items 39 to 41.
    - When a missing file has an applicable picker and no library bytes, **Choose a File…** opens that picker. See [ADR 0384](0384-library-and-file-operations.md) items 127 and 128.
    - For the move question and **Undo**, the old address is the value when the field gets focus. See [ADR 0384](0384-library-and-file-operations.md) items 130 and 133.
21. One sheet has these sources in sequence. **This Release** lists this release's files. **File Hosts** lists files as item 25 gives. **This Computer** uploads one file. The sheet closes after a selection or after the upload completes.
22. Each source shows only files of the type that the field accepts. The image and audio formats follow [ADR 0381](0381-the-start-and-the-add-pages.md) item 37. Each file list filters by extension. An audio upload or drop also accepts WAV, which Studio converts under [ADR 0371](0371-tracks-audio-files-and-dates.md).
23. Each image in the picker has a small preview that follows the media loading rules below. An audio file in **This Release** shows its duration if the library records it.
24. **This Release** lists only the files of this release folder and their hosted copies. A selection uses the public address. A remote file keeps its source address. A local file with no hosted copy uses its planned address. The write uploads it before the feed, subject to the `manual` host rule in item 27. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 27 and 28.
25. **File Hosts** shows a tree for each connected host that supports a file list. A host without folders has a flat list. A `manual` connector cannot list files on the site. A partial list gives the notice "The list stops at the limit of Studio. The file host has more files." See [ADR 0365](0365-file-host-connectors.md) items 4 and 12.
26. The user can select a host file only when it has a public address. An unavailable row shows "This file has no public address". A selection puts the address in the field with no copy or upload. The library records the reference without bytes after the next write.
27. **This Computer** sends the file in parts to the release folder. See [ADR 0371](0371-tracks-audio-files-and-dates.md). The field gets the planned host address. The upload to that host waits for the diff and write under [ADR 0371](0371-tracks-audio-files-and-dates.md) items 26 to 28.
    - For a `manual` file host, the user uploads the files. Studio verifies the uploaded files when their public addresses are available. If the site assigns file names, the user supplies the addresses after the upload. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 6, 7, 9, 10, 13 to 16, 20 to 24 and 45.
28. If an upload gives a file of the wrong kind, Studio removes the new library file if it has no hosted copy. The sheet shows "Select an image file", "Select an audio file" or "Select a lyrics file". For `unsupported_media`, the sheet shows the reason and the correction from the core.
29. **Choose…** is the only upload button beside the track audio field and on the publisher cover field. The track menu action **Replace the Audio File…** opens the same picker. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 35 to 44 for the menu and replacement address. An uploaded lossless file gives an MP3 file and a FLAC file under [ADR 0371](0371-tracks-audio-files-and-dates.md).
30. A track that gets new audio keeps its GUID, title, track number and other values under [ADR 0371](0371-tracks-audio-files-and-dates.md) item 36. A selection from **This Release** or **File Hosts** supplies one enclosure. Studio removes the alternate audio enclosures and preserves the other alternate enclosures.
31. For an audio selection, the size comes from the library or the host list. The media type comes from the extension. If the size is unknown, Studio uses `POST /api/v1/media/facts`. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 4.
32. For an audio selection from the release or host list, the library supplies no duration. The player reads the metadata before the user selects **Play** and sets the track duration. That read makes no library download. If that read gives no value after **Replace the Audio File…**, the track row names each fact that Studio could not read.

    If the metadata gives no duration, the value stays empty. "Properties" opens. If only the duration read failed, the notice is "Studio could not read the duration. To type a value, select Advanced." When other facts also fail, the notice names them. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 10 and 11.
33. Studio proposes deletion of a hosted copy only when its address no longer occurs in the draft. A reference in another feed of the collection also prevents the proposal. This includes references in drafts. A host file that the draft used and removed before its first write needs no deletion. The same-address replacement follows item 29. See [ADR 0384](0384-library-and-file-operations.md) items 31 and 33.
    - Studio cannot delete files on a `manual` file host. See [ADR 0365](0365-file-host-connectors.md) item 4.
34. **Undo** in Review removes a proposed deletion. For a replacement at a new address, the previous file stays in the release folder. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 39, 41, 42.

### File Drops

35. Each file field of item 20 accepts a drop of one file of the applicable type. The drop uses the same upload as **This Computer**. A drop of more than one file shows "Drop one file only" and changes nothing. A drop of the wrong kind gives the applicable error of item 28 and changes nothing.
36. With a mouse, each file field of item 20 shows "or drop a file here" after **Choose…**. With touch, only the button shows.
37. "Add tracks", **This Computer** in the file picker, "Add from MSP 2.0 Backups" and "Import an account" have a dashed drop area with text. With touch, only the button shows. The start sheet also takes one image in the row "Picture (optional)". The empty row shows **Choose a Picture…** and, with a mouse, "or drop a picture here". When the user selects a picture, the row shows the preview, the file name and **Remove**. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 5, 6 and 11.
38. Each reachable target shows a light outline during a file drag over the window. The target below the pointer shows the active drop state. A file field then shows "Drop the file here to send it." The outlines go five seconds after the last drag event, because a browser can omit the end event. A busy target accepts no file. A text drag does not start the file drag state.
39. "Add tracks" and "Add from MSP 2.0 Backups" accept more than one file. Each other target accepts one. An unsupported file gives an error and changes nothing. "Add tracks" adds the other files it accepts. "Import an account" accepts one `.tar` archive. Its drop errors are "Drop one account file only" and "Select a .tar account file".
40. An unaccepted file drag shows a refusal at the pointer and changes nothing. The browser does not open the file or put its address in a text box. **Add the File Again** has no drop target because it expects one exact file for a row.
41. Both shells use the same UI code for file drops. In a browser on WebKitGTK, the button is the only method. [WebKit bug 323277](https://bugs.webkit.org/show_bug.cgi?id=323277). On Linux, the app gives the page the bytes of all files for a target that accepts multiple files. The page keeps those bytes in memory until it sends them. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 124 to 126.
42. A drop stages a file. The host write goes through Review under [ADR 0369](0369-review-and-write.md) items 1 to 4.
    - The start sheet keeps its selected picture and its `data:` preview in memory until Studio creates the first page. Studio then sends the picture to that page's release folder and sets its channel image. Only the first page gets the picture. A retry skips completed steps.

### Audio Player And Properties

43. The track audio section shows "Audio file address" with **Choose…**, then "Player", then "Properties". The "Properties" summary gives size, media type and duration. An example is "3.8 MB · MP3 · 2:57". For a file without a duration field, the summary gives only the size and type. "Properties" starts closed. It opens when size or type is missing or invalid, or when a duration read fails.
44. "Properties" shows the size in bytes, media type and duration as text. An empty value shows "Missing". A notice names each missing or incorrect value and points to **Advanced**. Editing requires **Advanced**. See [ADR 0371](0371-tracks-audio-files-and-dates.md) items 9 to 11.
45. The player plays the file of the address field, including a file in the release folder before the write. It has **Play** and **Pause**, a position bar that the user can move, the current position and the duration. The player reads no audio before **Play**, apart from the metadata read of item 32.
    - The fill and the cursor of the position bar use one position value.
    - During the first 400 ms of startup, the button shows the **Play** icon. If the wait continues, the button shows a waiting animation. The time display shows "Starting…" during that animation. When playback starts, the button shows **Pause** and the player clears any error.

### Media Sources And Access

46. The browser loads hosted images and audio from their HTTPS addresses. This also applies on the desktop's loopback HTTP page. Studio does not relay hosted media for display or playback. For an explicit download, see [ADR 0384](0384-library-and-file-operations.md) item 79.
47. For an HTTP image, the UI changes `http://` to `https://` for display only. The saved address, the address text and the feed keep the HTTP address. If Studio holds the file for that HTTPS address, the UI uses the held file.
48. If an image cannot load, the editor continues and shows empty art. The tooltip of a cover preview that cannot load gives the address. The "Artwork" row uses the fallback of item 15.
49. HTTP audio does not load in the player. The notice is "This file uses http. Studio cannot play it here." Studio does not relay it.
50. Studio supplies files that it holds and that have no host copy. See [ADR 0384](0384-library-and-file-operations.md) items 73 and 77 for server files. This also applies to library files on the desktop.
    - A file with a `pending:` address still loads from the library after a write to a host without a public address. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 20 and 21.
    - `GET /api/v1/media/held` lists held files. `GET /api/v1/images?file=ID` requires a library file ID of the user. An address cannot identify a file for this route.
    - The UI can use a `data:` address for a held image or a picture selected for upload. Studio has no workspace cache for hosted images.
51. For held audio, the UI sends `{"file": ID}` to `POST /api/v1/media/tickets` with the usual API access. This applies to the two shells. The request requires a library file ID of the user and refuses an address.
    - A ticket holds one library file ID for one user. It consists of 16 random bytes in hexadecimal. Studio keeps it only in memory for one hour.
    - The player sends `GET /media/audio?ticket=TICKET` without the API access header. The server requires the user's session. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 10 for local access.
52. The audio route streams only held audio. The player uses byte ranges to seek. One valid `Range` gives HTTP 206 and `Content-Range`. No range gives HTTP 200. An invalid or unsatisfiable range gives HTTP 416.
53. The page uses this Content Security Policy. Scripts, styles, fonts and frames can load only from Studio. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 9.

    ```text
    default-src 'self'; img-src 'self' data: https:; media-src 'self' https:; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
    ```

54. Each response has `Referrer-Policy: no-referrer`. A media host sees the browser's address and request time, including for a Nostr profile picture. It does not receive the Studio address in a referrer.
55. The core reads the host for operations such as audio facts, moves and lossless conversion. These reads follow the network guard of [ADR 0363](0363-the-server-sign-in-and-sessions.md) for requests and redirects. The core web image reader accepts HTTP or HTTPS. It follows redirects and requires an `image/` media type. Its limit is 10 MiB. See [ADR 0381](0381-the-start-and-the-add-pages.md) item 38.
56. The reverse proxy access log omits the query, which can contain a media ticket. See the [server runbook](../runbooks/studio-server.md#the-access-log).

### OP3 Statistics

57. One core function gives the plain enclosure address. It removes `https://op3.dev/e`, the optional `,pg=…` and the following `/`. It adds `https://` if the remaining address has no scheme. An address without a prefix stays as it is.
58. Each comparison of a feed address with a file address uses the plain address. This includes confirmation, inventory, file moves and deletion checks.
59. Studio uses the plain address for each read of an enclosure. This includes audio facts, playback, metadata and downloads. These reads do not count as OP3 downloads. A file move changes the plain part and keeps the prefix.
60. "Feed settings" has the "OP3 statistics" switch for a release. The core starts it on only if the release has one or more tracks and every track enclosure has an OP3 prefix. For a mixed set, the switch is off and shows the count, for example "2 of 9 tracks use OP3".
61. The UI sends only the switch value. At draft save with the switch on, the core gives the prefix to each track enclosure that has none. This includes a new track and a replaced audio file. The core removes the prefixes only when the switch changes from on to off. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 15.
    - A sent `true` adds a prefix to each track enclosure that lacks one. This includes a track that the user adds while the switch is on.
    - A sent `false` over `true` removes each track enclosure prefix. **Undo** of the switch sends the earlier addresses, and the core keeps them. Thus a mixed set gets its earlier prefixes back.
    - A sent `false` over `false` changes no address.
    - The core adds or removes an OP3 prefix only if the user changes the switch or adds a track while it is on.
    - Placeholder addresses follow [ADR 0381](0381-the-start-and-the-add-pages.md) item 20.
62. The new prefix is `https://op3.dev/e,pg=GUID/`, with the feed's `podcast:guid`. The address after the prefix keeps `http://` for HTTP and omits `https://` for HTTPS. When the switch adds prefixes, the core keeps each existing prefix.

    The switch changes only the main track enclosures. Alternate enclosures, images and live items keep their addresses. The diff shows each address that the switch changes. A feed copy uses the new feed GUID in each OP3 prefix. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 180.
63. When the switch is on, the page gives the **OP3 Statistics** link to `https://op3.dev/show/GUID`. Statistics stay on the OP3 page. The switch supports OP3 only.

## Rejected Options

- Add a second cover tag to a feed with one tag. This changes the feed form.
- Read the RSS cover first. Most apps show `itunes:image` first.
- Set both cover addresses at each draft save. This changes an address without a cover edit.
- Refuse every write with different cover addresses. Review can show the correction before the write.
- Copy the channel cover into tracks with no image. This adds a value that the feed author did not give.
- Give artwork its own page. This adds a page to the outline.
- Scroll to the image field and give it focus. The other artwork fields would stay on a different page.
- Duplicate the artwork fields on the page and in the sheet. The two controls would edit the same field.
- Put a pencil badge on the cover. No shared artwork rule gives that marker.
- List other releases' files. A deletion in one release could break another release.
- Give each file source its own button. One picker gives the field one place for file selection.
- Copy or download the entire chosen host file to read its metadata. The selection needs only its address and media facts.
- Keep each unused file on its host. These files use space, and Review gives the user a choice.
- Show a dashed box on every file field at rest. The short hint keeps the field compact.
- Mark only the target below the pointer or give no hint. The user must be able to find a target.
- Use a 44 px preview at the end of the row. It leaves less room for the name at 390 px.
- Read a Nostr profile only from People or store a snapshot in the collection. Some keys have no person, and a stored profile can become old.
- Relay hosted images or audio, including HTTP media. Relay traffic uses Studio bandwidth and can expose media tickets in logs.
- Save the HTTPS form of an HTTP image address. This changes the address from its source.
- Set `upgrade-insecure-requests`. It can affect requests to the desktop's loopback HTTP page.
- Prefix only new tracks. The statistics also cover existing tracks.
- Set OP3 on by default for a mixed set. A draft save could then add prefixes without a user selection.
- Add OP3 prefixes only at write time. The diff must show the addresses that the write uses.
- Put the OP3 switch in general Settings. The switch applies to one release.

## Open Points

- One save can hold a switch-off of "OP3 statistics" and a typed address with no prefix. If that address is the plain form of the earlier address of the same track, the core reads the save as an **Undo**. The other tracks then keep their prefixes. A mixed set also keeps its earlier prefixes when the user switches on and off during one save. Decide whether the UI must send the **Undo** as a separate value.
- On the server, turn on "OP3 statistics" for a test release and write the feed. Play a track in an app and open the OP3 link. See step B1 in the [operator human checks](../runbooks/operator-human-checks.md#older-checks).
- Drop a file on each target in Firefox and Safari on a computer. See task 089 in the [operator human checks](../runbooks/operator-human-checks.md#older-checks).
- In both themes, drag an image over the **This Computer** area and examine **Select a File**. Confirm that the label stays readable. Confirm whether the label alone is sufficient while the area and button have the same color. See findings 224 and 226 in the [operator human checks](../runbooks/operator-human-checks.md).
- Decide whether the Artwork sheet should show both the large preview and the preview beside the address. See the [review of task 044](../reviews/2026-10-27-tasks-044-046-review-checklist.md).
- Check whether identical `pending:` addresses on two file hosts can cause the player to select the wrong file. See [UI finding 229, task 086](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- Finding 229 reports that missing podcast episode files have no picker or **Choose a File…**. Check the report against the phase 1 limit in item 20. See [UI finding 229, task 351](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- Check whether a second address edit after **Keep It There** omits **Move the File**. See [UI finding 229, task 353](../reviews/2026-11-23-ui-findings.md#finding-229-the-open-points-of-the-closed-task-files).
- On a release with an S3, R2, SFTP or folder file host, open **More** for a track. Select **Replace the Audio File…**. Select an MP3 from this computer. Check that Review shows "Replaces the audio file at the same address".

  Select **Write**. Open the old address in a browser. Check that it plays the new audio. See task 348 in the [operator human checks](../runbooks/operator-human-checks.md).
- On the desktop and on the server, make an artist page with a picture. Confirm that the new page shows the picture. Write the page through Review. Check that the hosted feed gives the picture address on the file host. Check that the picture opens. See task 326 in the [operator human checks](../runbooks/operator-human-checks.md).
- The visual check of a person with an HTTP picture at 1280 px in Light needs a walk that can reach the image host.

## How This Decision Is Checked

- `crates/core/tests/corpus.rs` checks byte-for-byte round trips. `crates/core/tests/edits.rs` checks RSS image reading, address validation and XML edits and removal. `crates/core/tests/pipeline.rs` checks the cover forms, clearing, address conflicts, OP3 switch behavior, upload planning, inventory and deletion protection.
- `crates/core/src/media.rs` checks plain addresses and preservation of the OP3 prefix during address replacement. `crates/core/src/web.rs` checks the core image reader's type and size limits.
- `crates/api/src/tests.rs` checks file lists, remote references, deletion proposals, media facts, the page policy, held image access, media tickets, audio ranges and profile lookup. `crates/server/src/tests.rs` checks that the server audio route requires a session and refuses an unknown ticket. `crates/api/src/dropped.rs` checks token access and one read per dropped file ID.
- The Node files `cover.test.mjs`, `artwork.test.mjs`, `pages.test.mjs`, `shell.test.mjs` and `nostrkey.test.mjs` check the cover values, row locations, summaries and previews. `picker.test.mjs` and `filedrop.test.mjs` check the picker sources, file kinds and drop rules. `audio.test.mjs`, `media.test.mjs` and `op3.test.mjs` check the Properties model, metadata selection, media sources and OP3 display.
- `cover.test.mjs` checks that the UI uses the saved cover and keeps a cover edit during the save. `picker.test.mjs` checks that `editor.js` contains neither "Replace the Audio File" nor "Import Image". `welcome.test.mjs` checks the picture upload sequence, the channel image, rejection of the wrong file kind and retries after a failure.
- `filedrop.test.mjs` checks that a file drag marks the root. It checks that the mark clears when `dragover` events stop or the drag leaves the window.
- The page policy test permits `https:` only in `img-src` and `media-src`. It rejects `unsafe`. Change this test in the same commit as the policy.
- `media.test.mjs` checks the `direct` and `held` sources of the HTTPS form of an HTTP image. It checks that HTTP audio gives `reason: 'http'` and the player notice. Rust formatting, Clippy, Rust tests and Node tests must pass. See [ADR 0387](0387-process-packages-and-releases.md) item 2.
- `crates/api/src/tests.rs` checks that `/api/v1/media/facts` reads the plain address of a prefixed enclosure. `media.test.mjs` checks that the OP3 prefix does not change the player source.
- Open the TestAlbum feed in both themes and at 390 px. Check that "Cover image address" shows `https://files.heycitizen.xyz/Songs/Albums/TestAlbum/test.png`. Check that the editor shows that image. Open a feed with different cover addresses. Check that the second address and **Use This Address** show below the field.
- Click the cover on the release page and both covers on the track page. Check that each opens the correct Artwork sheet. Check that Tab reaches each cover and that its focus ring shows. Check that Enter and Space open the sheet. Check that Escape closes it. Check the Artwork sheet sequence at desktop width and 390 px.
- Open the release cover picker in both themes and at 390 px. Check its three sources.
- Start with a track that has no image. Add an image from **This Computer** with the button and with a drop. Check the upload in Review. Select a host image. Check that Review has no upload.
- Replace a track image. Check the proposed deletion in Review. Select **Undo**. Confirm that the host keeps the previous image.
- Replace the track audio from **This Release**. Then select replacement audio that only the file host holds. Before **Play**, check that the track duration changes to the duration of the new file.
- Walk playback, seeking and the closed Properties summary. Check that a slow start shows "Starting…" and that the cursor agrees with the fill. Check automatic opening with a missing media type. Use Light and Dark at 390 px.
- Check hosted covers and track playback with `--hold-assets off` at 1100 px and at 390 px with touch. On `studio.musicindex.org`, play a track. Check in the browser's Network panel that the audio request goes directly to the file host. The completed B10 check used a local test host. See the [older checks on 2026-12-11](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- In Chromium, check that each target shows its hint or dashed area before the drag. Drag a real file onto each target. Check the light outline and the active state. At 390 px with touch, check that the hints and dashed outlines are hidden.
- Drop a real file on each target in the desktop app and in a browser on the server. Check a drop of multiple files on "Add tracks" in the Linux app on Xvfb. The completed checks are in the [desktop walk](../reviews/2026-11-23-desktop-check-walk.md) and the [older checks](../reviews/2026-12-11-agent-checks-of-older-steps.md).
- Check three states of the OP3 switch. Check off, on with its link, and off with a mixed count. Use both themes at desktop width and 390 px. Check that `$edges()` of `tools/drive-ui.mjs` finds no content at a group edge.
- Walk the start sheet picture field empty, with a preview and with a rejected file. Use both themes at 1280 px and 390 px.
- Open the Nostr and Artwork rows before and after their images load. Check that the rows keep space for those pictures.
- On a person with an HTTP picture, check display from HTTPS at 1280 px in Light when the host is reachable. The desktop check of "Strange Love" passed on 2026-11-14. The picture showed and its row kept the HTTP address.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0025 | 1 → 2, 7 · 2 → 46, 50 · 3 → 55 for the core web image reader · 4 → 15, 48 · Consequences → 55. |
| ADR 0060 | 1 → 1 · 2 → 2 · 3 → 3 · 4 → 5, 6 · 5 → 4 · 6 → 1–6 · 7 → 7 · 8 → 5, 6. |
| ADR 0062 | 1 → 20 · 2 → 21, 24–27 · 3 → 22 · 4 → 23 · 5 → 20 · 6 → 24 · 7 → 24 · 8 → 25 · 9 → 26 · 10 → 26 · 11 → 27 · 12 → 29, 30 · 13 → 28, 29 · 14 → 30 · 15 → 31 · 16 → 32, 45, 46 · 17 → 33 · 18 → 33 · 19 → 34 · 20 → 35, 42 · 21 → 36, 38 · 22 → 3 · 23 → 43 · 24 → 43, 44 · 25 → 43, 44 · 26 → 45, 46, 50 · 27 → 46, 50, 52 · 28 → 45 · 29 → 51. |
| ADR 0070 | 1 → 8 · 2 → 9 · 3 → 9 · 4 → 10 · 5 → 11 · 6 → 12 · 7 → 13 · 8 → 14 · 9 → 14 · 10 → 14. |
| ADR 0076 | 1 → 57 · 2 → 58 · 3 → 59 · 4 → 59 · 5 → 60 · 6 → 60 · 7 → 60 · 8 → 61 · 9 → 62 · 10 → 62 · 11 → 63 · 12 → 61. |
| ADR 0109 | 1 → 46, 53 · 2 → 53 · 3 → 54 · 4 → 47–49 · 5 → 50, 51 · 6 → 46, 52 · 7 → 55 · 8 → 46 · Consequences → 46, 50, 51, 54, 56 and checks. |
| ADR 0125 | 1 → 36 · 2 → 37 · 3 → 38 · 4 → 35, 39 · 5 → 40 · 6 → 40 · 7 → 41 · Consequences → 41 · Invariants → 42. |
| ADR 0147 | 1 → 16 · 2 → 15 · 3 → 17 · 4 → 17, 18 · 5 → 18 · 6 → 19 · Consequences → 15–17. |
| ADR 0202 | 1 → 47 · 2 → 15, 48 · 3 → 47 · 4 → 47, 50 · 5 → 49 · 6 → 53. |
