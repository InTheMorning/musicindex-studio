# ADR 0371: Tracks, Audio Files And Dates

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0023](../archive/adr/0023-web-addresses-and-audio-file-facts.md), Web Addresses and Audio File Facts.
- Supersedes: [ADR 0024](../archive/adr/0024-track-numbers-follow-the-track-sequence.md), Track Numbers and Sequence.
- Supersedes: [ADR 0026](../archive/adr/0026-import-music-files-through-the-draft.md), Import Through the Draft.
- Supersedes: [ADR 0033](../archive/adr/0033-a-lossless-import-gives-an-mp3-enclosure.md), Lossless Imports.
- Supersedes: [ADR 0034](../archive/adr/0034-an-import-reuses-the-same-file-on-the-host.md), Reuse of Hosted Files.
- Supersedes: [ADR 0040](../archive/adr/0040-replace-the-audio-of-a-track.md), Track Audio Replacement.
- Supersedes: [ADR 0059](../archive/adr/0059-uploads-in-parts-and-the-home-screen-app.md), Upload Parts and the Home Screen App.
- Supersedes: [ADR 0079](../archive/adr/0079-the-core-writes-both-track-numbers.md), Track Number Elements.
- Supersedes: [ADR 0080](../archive/adr/0080-the-season-of-a-track-is-an-experimental-disc-setting.md), Experimental Disc Setting.
- Supersedes: [ADR 0093](../archive/adr/0093-dates-and-times-use-a-picker-in-local-time.md), Local Date and Time.
- Supersedes: [ADR 0094](../archive/adr/0094-a-duration-is-edited-as-minutes-and-seconds.md), Duration.
- Supersedes: [ADR 0130](../archive/adr/0130-the-facts-of-an-audio-file-stay-locked.md), Locked Audio Facts.
- Supersedes: [ADR 0304](../archive/adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md), Track Dates, Date Checks and Show End Times.
- Supersedes: [ADR 0310](../archive/adr/0310-the-time-of-a-date-field-is-two-select-menus.md), Time Menus.
- Supersedes: [ADR 0351](../archive/adr/0351-a-replaced-audio-file-keeps-its-address-and-the-track-menu-offers-the-replacement.md), Replacement Menu and Same Address.

## Context

Studio edits the tracks of a release and the audio files that they use. A track can use an audio file from an address or from an import. Its sequence, publication date and audio facts affect how listener apps show and play it. Studio also uses the date and time field for live shows. The feed check reports dates that can cause different results across apps.

## Decision

### Web Addresses And Audio Facts

1. The core validates these address fields:
   - Channel fields include `link`, `itunes:image` and `podcast:image` `href`, and `podcast:license` `url`. See [ADR 0372](0372-artwork-and-file-fields.md) item 1 for RSS `image` `url`.
   - In the channel and each item, it validates `podcast:person` `img` and `href`, and `podcast:funding` `url`.
   - In each item, it also validates `enclosure` `url`, `itunes:image` and `podcast:image` `href`, and `podcast:transcript` and `podcast:license` `url`.
   - See [ADR 0369](0369-review-and-write.md) item 42 for the picture and information addresses in People.
2. A web address starts with `http://` or `https://`, has a host name, and contains no space. An empty field supplies no address. A support link requires an address. For a missing, empty or blank `url`, see [ADR 0373](0373-editor-pages-and-fields.md) items 49 and 50. See [ADR 0381](0381-the-start-and-the-add-pages.md) items 20 and 21 for placeholder file addresses.
3. The core refuses a write if an address field of the draft has an incorrect address. This includes fields that the user did not change. The refusal gives 422 `bad_address` with each place in words.

   The draft saves. Each `bad_addresses` entry in the draft response gives `field`, `place` and `value`. The UI shows an error below the field with `--error`. The UI prevents the user from starting a write while an address field is incorrect.

   See [ADR 0369](0369-review-and-write.md) items 38 to 42 for **Add https://** and for the stop in Review. For the dot in the host and the field path of a short-address repair, see [ADR 0388](0388-feed-check.md) item 11.
4. For a track from an address, Studio reads `Content-Length` and `Content-Type` with `HEAD`. If the response has no length, Studio sends `GET` with `Range: bytes=0-0` and reads the total from `Content-Range`. Studio follows redirects and reads no full file. The shell network policy applies. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) for the server network guard and [ADR 0372](0372-artwork-and-file-fields.md) items 31, 55 and 59 for file reads.
5. Each track that the editor adds has an enclosure with `url`, `length` and `type`. The sheet "Add a track from an address" requires an address, a size in bytes and a media type before **Add the Track**. Studio fills the facts that it finds. The user can supply or change them through **Advanced**. See [ADR 0381](0381-the-start-and-the-add-pages.md) item 36 for the add sheets.
6. A request encodes each space in its address as `%20`. The request preserves the source address text in the feed and the collection. A space makes an address field incorrect.
7. The list of releases of a feed identifies each release address with a space. It matches a release when its GUID or address is the same. One address gives "1 address has a space. Apps can fail on it." and **Correct the Address**. More than one gives "{count} addresses have a space. Apps can fail on them." and **Correct All {count}**.

   The button calls `POST /api/v1/feeds/{id}/draft/encode-link-spaces`. The core replaces the spaces with `%20` in the draft. The user reviews the change. Studio makes this repair only after the button.

### Locked Properties And Duration

8. The track page and "Add a track from an address" use the same "Properties" component. The rows for alternative enclosures are read-only and offer **Remove**. See [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 24 for the show page.
9. The closed "Properties" row shows the size, type and duration, for example "3.8 MB · MP3 · 2:57". If there is no duration field, the summary gives the size and type. When the row opens, it shows the values as text and then **Advanced**. An empty value shows "Missing". The row shows unreadable source text.
10. A missing or incorrect size or type gives a notice that names it and points to **Advanced**. A missing duration gives this notice only after Studio could not read it. The finding `no_duration` of [ADR 0388](0388-feed-check.md) item 11 names each missing duration. "Properties" opens when the size or type is missing or has an error. It also opens when Studio fails to read the duration. See [ADR 0372](0372-artwork-and-file-fields.md) item 32 for the duration read after a file selection.
11. **Advanced** opens the confirmation sheet "Edit these values by hand?" It explains the risk of an incorrect value. **Edit Values** shows the boxes, also for missing values. The boxes stay until the user selects **Lock Values** or leaves the page.

    **Lock Values** closes the boxes without a warning or a value change. An edit stays in the draft. A file selection supplies the facts without a warning. The lock is an edit aid. See musicindex ADR 0085 R-CONFIRM-1 and [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 13 and 14.
12. The core reads `itunes:duration` into the item JSON field `duration_seconds`. It reads seconds, fractional seconds, `M:SS`, `MM:SS`, `H:MM:SS` and `HH:MM:SS`. It rounds down a fraction. Other text gives null.
13. At draft save, the core compares the sent `duration_seconds` with the value from the current `itunes:duration`. An equal value preserves the source bytes. A different number gives `HH:MM:SS`. A sent null over a readable value removes the element. A new item with null has no duration element. The core ignores the sent `duration`.
14. The field "Duration" shows `M:SS`, or `H:MM:SS` from one hour. After **Edit Values**, the user can type a value such as `4:21`, `1:02:03` or `261`. The edit aid in `crates/api/ui/duration.js` gives seconds. Incorrect text keeps the model value and shows "Type the duration as minutes and seconds, for example 4:21." An unreadable source value leaves the field empty, with the source text in its hint.
15. The audio player, the file picker and the import set `duration_seconds`. These components do not set `duration`. `audio.js` has no `durationFromSeconds` function. The core alone formats the feed value.

### Track Sequence And Disc

16. The core models the text of `podcast:episode` and `itunes:episode`. The writer preserves their attributes. An example is `display` on `podcast:episode`.
17. On a release, a move, add, or removal changes the track sequence. The core sets each track number to its position from 1. It adds each missing number element. The diff shows each new and changed number. Tracks keep their dates. When the sequence stays the same, each number element keeps its source value.
18. The release editor shows one read-only track number. It explains that the sequence sets the two elements. It uses `podcast:episode` when the item has it. If the item has no `podcast:episode`, the editor uses `itunes:episode`. The editor keeps its copy of each item between saves. After a save, the editor takes the two numbers from the saved draft.
19. On a release, "Identity" shows the track number and track GUID first. The summary is "Track N", or "Track N · Disc D" for a track with a season.
20. Below the number and GUID, the closed entry "Disc" has the Experimental badge of musicindex ADR 0034 R-EXPERIMENT-1. It holds "Disc number" and "Disc name". The hint says "Studio writes this as `podcast:season`. The Podcasting 2.0 namespace defines it for the seasons of a podcast, so apps can show it as a season." [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) items 12 to 16 give the rules for episodes.
21. The fields set `podcast:season` and its `name` attribute. Studio adds the element only when the user sets it. See [ADR 0368](0368-feed-types-and-feed-identity.md) for preservation on a read and write with no edit.
22. The UI token `--warning` is `#ff9f0a` in the dark theme and `#a05a00` in the light theme. See musicindex ADR 0068 R-STATUS-1.

### Import And Lossless Audio

23. The user can select audio and image files from the computer. Studio makes one track for each selected audio file. An image can become the release cover or the art of a track. See [ADR 0384](0384-library-and-file-operations.md) items 120, 122 and 123 for image selection and the "Name" field.
24. Studio reads the title, track number and duration from the audio file tags. It reads the size and media type from the file. The user can edit the title and the audio facts in the track editor. Items 8 to 18 govern these edits and the track numbers. See [ADR 0381](0381-the-start-and-the-add-pages.md) item 37 for formats and tag reading.
25. The import puts tracks in order by their track numbers from the file tags. Files with no number go last, in selection order. The core assigns track numbers from the resulting sequence.
26. Studio puts imported files in the release folder on import. The draft refers to the files that the user adds. Imports make no host write. See [ADR 0384](0384-library-and-file-operations.md) items 15 to 22 and 107 for library copies and planned addresses. See [ADR 0381](0381-the-start-and-the-add-pages.md) item 20 for files with no public address. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 59 for server storage.

    With `--hold-assets off`, the server removes the local bytes of imported assets after a write sends them and Studio confirms them. The server removes the bytes of pending assets 7 days after import. See [ADR 0384](0384-library-and-file-operations.md) items 66 to 76.
27. The diff lists the files to send to the host with their paths and sizes. For a lossless pair, it lists both files that need an upload. An enclosure, an image or a `podcast:source` address can refer to a file.

    The approved write sends the files that the draft names through the feed's connector before it writes the feed. An ordinary import writes only to a free path. See [ADR 0384](0384-library-and-file-operations.md) items 17, 30 to 32, 120, 121 and 123 and [ADR 0365](0365-file-host-connectors.md) items 16 to 20 for checks and file operations. After a partial upload, a new write sends the remaining files. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) for a manual upload.

    If a file appears at the approved path after the inventory scan, Studio compares the SHA-256 values at write. If the values agree, Studio uses the hosted file. Different values give 409 `file_exists` before the feed changes. The hosted file stays unchanged.
28. If the inventory has a file at the intended path, Studio compares the file sizes first. It compares the SHA-256 values only when the sizes agree. If the inventory has no stored SHA-256, the connector supplies it or Studio reads the hosted file.

    If the bytes agree, Studio uses the hosted file. The upload response marks it with `on_host: true`. Studio creates no pending upload for that path. For different bytes, Studio selects a new name as specified in [ADR 0384](0384-library-and-file-operations.md) items 32, 109, 120, 121 and 123.
29. Studio compares the MP3 and FLAC files separately. One can use the hosted copy while the other needs an upload. The same input and encoder settings produce the same MP3 bytes. The sheet shows "On the file host already" for a reused file. **Cancel** and **Remove** skip pending-file removal for that file.
30. A WAV or FLAC import supplies an MP3 file and a FLAC file. WAV converts to FLAC, and a FLAC source keeps its bytes. Studio sends no WAV to the host. An imported MP3, M4A or Ogg file supplies one file. The lossless pair shares a stem with the extensions `.mp3` and `.flac`. See [ADR 0384](0384-library-and-file-operations.md) items 32, 120, 121 and 123 for the import name.
31. Studio uses LAME at variable bitrate quality V0. The MP3 gets an ID3v2 tag with the source title, artist, album and track number.

    `mp3lame-encoder` uses `mp3lame-sys` to compile bundled LAME 3.100. The build needs a C compiler and, on Unix, `make` and `sh`. The Windows desktop build also needs the C toolchain for `mp3lame-sys`. Studio needs no external LAME library at run time.

    LAME's LGPL license agrees with [ADR 0011](0011-agpl-license.md). The FLAC decoder for MP3 encoding is pure Rust. Both files use space on the host, and MP3 encoding adds time to the import.
32. The MP3 is the main `enclosure`. The core supplies two `podcast:alternateEnclosure` entries:
    - MP3 with `type="audio/mpeg"`, its `length`, `title="Standard (MP3)"` and `default="true"`.
    - FLAC with `type="audio/flac"`, its `length` and `title="Maximum fidelity (lossless)"`.
    - Each has one `podcast:source` with the file's public address. The MP3 comes first. With no existing alternative enclosure and no hosted position, the new elements go directly after `enclosure`. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 20 and 28 for creation and placement.
33. An item with a `podcast:alternateEnclosure` has an `enclosure`. The track page shows each alternative enclosure as one summary line with its title and a **Remove** button. The writer preserves other attributes, such as `height` and `timeOffset`, on an existing entry. It also preserves existing titles such as "MP3" and "Lossless (FLAC)". See [ADR 0373](0373-editor-pages-and-fields.md) for summary lines.
34. The import sheet uses a notice without the `--error` color for each lossless source:
    - WAV: "Studio converts this WAV file to MP3 and FLAC. Each app plays the MP3 file. An app that offers a choice can also play the lossless FLAC file."
    - FLAC: "Studio makes an MP3 file from this FLAC file. Each app plays the MP3 file. An app that offers a choice can also play the lossless FLAC file."

### Audio Replacement

35. In a release, the first item in **More** of a track row is "Replace the Audio File…". A separator comes before the moves of [ADR 0383](0383-catalog-and-overview.md) item 137. The item opens the track's "Audio file address" sheet for one file. A live item has no replacement action. **Choose…** on the track page opens the same sheet, and the field accepts a drop. See [ADR 0372](0372-artwork-and-file-fields.md) items 29 and 30 and [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 22.
36. An uploaded replacement uses the same import and lossless conversion as an add. It changes only the enclosure address, length and media type, the audio alternative enclosures, and the duration. The length, media type and duration come from the new file. The new set has two audio alternatives for a lossless upload and none for an MP3 upload. Other alternative enclosures stay.

    The track keeps its GUID, title, number and other values. New file tags do not set the track title or number. The upload carries a replacement mark that an ordinary import does not send.
37. A replacement keeps the address when all these conditions apply and no exception of item 38 applies:
    - The old address belongs to a file host of the release. Its inventory gives the path and stamp.
    - The connector keeps file names and gives addresses independent of the bytes. Blossom and `manual` file hosts use a new address.
    - The new file has the same extension as the old file.
    - The old address belongs only to the track that gets the replacement. Studio checks enclosures and alternative enclosures across the collection, including drafts and their base files. The track's own default MP3 alternative can refer to the same file.
38. Studio gives the replacement a new address if it cannot confirm the old path or exclusive use. It also uses a new address in these cases:
    - The draft has a pending feed move, or the draft is missing.
    - The old enclosure has no unique track with a GUID, or the track has more than one FLAC source for a FLAC replacement.
    - More than one library file names the old host path, or an unrelated file occupies the proposed library name.
    - Studio cannot read a collection feed from its draft, its recorded copy or its host.
    - A different pending replacement uses the selected library file.
39. For a replacement at the same address, Studio puts the new file in the release folder with the hash name of [ADR 0384](0384-library-and-file-operations.md) items 32, 120, 121 and 123. The old master stays until the write. The draft keeps the address, sets the new facts and marks the path for replacement. This mark makes a draft with unchanged feed facts a changed draft. After a discard, the old and new files stay in the release folder. The Files page shows the unused replacement.
40. At write, Studio uploads the replacement to the old path before the feed. It checks the inventory stamp and uses a conditional write. If the hosted file changed after the scan, Studio stops before writing the feed and leaves the host file as it found it. If the address became shared since selection, Studio stops before the replacement. A retry can use the bytes that the same replacement already uploaded.
41. Studio reads the new bytes at that path and compares their SHA-256 with the new file. The feed write starts only after confirmation. After the feed write, the new file takes the old name in the release folder. The old master leaves the release folder, and Files shows one file at that name.
42. If the release folder has a different file with the same name, Studio gives the replacement a hash name. See [ADR 0384](0384-library-and-file-operations.md) items 32, 120, 121 and 123. An ordinary import gives 409 `file_exists` in this case.

    For a replacement at a new address, the draft proposes deletion of each previous hosted copy that no feed or draft uses. A hosted file that the draft used and removed before its first write needs no deletion. Studio cannot delete a file on a `manual` file host. The write deletes an approved copy only after it writes the feed and confirms the new files. **Undo** in Review removes the proposed deletion.

    The previous file stays in the release folder and appears on the Files page. The replacement file also stays after a discard. See [ADR 0384](0384-library-and-file-operations.md) items 31 to 33, 120, 121 and 123 and [ADR 0372](0372-artwork-and-file-fields.md) items 33 and 34.
43. On a `manual` file host, the upload sheet names the old file. It asks the person to upload the new file in its place if the site can do that. Studio verifies the bytes at the pasted address. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) for the upload sheet.
44. For a WAV or FLAC replacement, apply the address rules separately to the MP3 and the FLAC. The MP3 can keep the old enclosure address. The FLAC can keep the address of the old FLAC alternative enclosure. Each file without a qualifying old address gets a new address.
45. Review gives a Warning for each file that keeps its address. The row says "Replaces the audio file at the same address: {path}". It also says "Apps and caches can play the old audio for some time. A write to a file host has no undo."

### Upload Parts And The Home Screen App

46. Each shell uses these upload routes:
    - `POST /api/v1/feeds/{id}/uploads` takes `name`, `size`, `replace` and the optional `replaces`. For an audio replacement, `replace` is `true` and `replaces` gives the previous enclosure address. The response gives `upload` and `part_size`. The part size is 8 MiB.
    - `PUT /api/v1/uploads/{upload}/parts/{n}` sends part `n`, from 0. All parts before the last are 8 MiB. The request body limit is 8 MiB.
    - `GET /api/v1/uploads/{upload}` gives the file size and the numbers of the parts that Studio has.
    - `POST /api/v1/uploads/{upload}/finish` runs the import. Its response has the same format as the response of the full upload route.
    - `DELETE /api/v1/uploads/{upload}` stops the upload and removes its parts.
47. Studio writes each part at its position in one file in `incoming/`. A retry of the same part replaces the bytes at that position. A missing part gives 409 `upload_incomplete` at `finish`. The file limit is 2 GiB. See [ADR 0387](0387-process-packages-and-releases.md) item 16 for the reverse proxy limit. Upload parts count against the storage limit in [ADR 0363](0363-the-server-sign-in-and-sessions.md) item 59.
48. An upload expires after 24 hours without a new part. Studio removes expired uploads at the start and each hour.
49. The UI sends each file in parts in each shell. If a part fails, the UI tries again three times. After a page closes, the user selects the same file again. The UI finds the open upload for the feed, name and size and starts at the first missing part. It uses `GET /api/v1/feeds/{id}/uploads` to find the open upload.
50. The part routes replace `POST /api/v1/feeds/{id}/files` for a full upload. The routes `GET /api/v1/feeds/{id}/files` and `DELETE /api/v1/feeds/{id}/files` list and remove files.
51. Studio serves `/manifest.webmanifest` with the name "Music Index Studio", short name "Studio", `start_url` `/` and `display` `standalone`. It uses the dark theme colors. The PNG icons in `crates/api/ui/assets/` are 192 px, 512 px and maskable. They come from `musicindex-assets` under musicindex ADR 0022.
52. `index.html` links to the manifest and an `apple-touch-icon`. The manifest and icons load without a session. Studio has no service worker. Without a network connection, the page shows the API error.

### Publication Dates And The Picker

53. Each form that adds a track gives it a publication date. The core writes the item `pubDate` and preserves a date supplied by the model.

    For tracks without a supplied date, the first new track gets the time of the add. Each next one in release order is one second older. The default dates are never in the future. Existing tracks keep their dates. Apps that list the newest track first can then show the new tracks in release order.
54. The editor tells the user that the publication date is the release date of the track. It also says "Some apps sort the tracks by this date." The field shows the minute and lets the user change the date. **Open the Track** opens the tab **Track**, which has the date field. See [ADR 0373](0373-editor-pages-and-fields.md) items 16, 37 and 38.
55. Each date and time field uses `DateTimeField` in `crates/api/ui/app.js`. It has a native `<input type="date">` and native select menus for the hour and minute. They share one row when the width permits. The UI uses no picker library and no `datetime-local` input. The native date input keeps the system calendar on a computer and a phone. The time menus work with a pointer or a keyboard.
56. The hour menu has 24 entries in the browser's hour format, for example "1 PM" or "13". The minute menu has entries 00 to 59. With no date, both menus are disabled and show "--". The first selection of a date without a time uses 00:00. Each menu has the name of the field and its part, for example "Publication date: hour". The zone hint describes each menu.
57. The field uses the browser time zone in both shells, to the minute. The hint gives the zone and offset of the selected time, for example "Europe/Berlin, UTC+01:00". With no selected time, it gives the current offset.
58. **Now** sets the current local time. An optional field has **Clear**, which removes the value. These buttons use the normal role of [ADR 0374](0374-interface-components.md) item 10. The track date field gives **Clear**, **Use the Release Date** when the core gives a release date, and **Now**, in that order. On one track, **Use the Release Date** sets the exact release date. Two tracks can then have the same date.
59. The model function in `crates/api/ui/datetime.js` sends RFC 3339 text with the offset of the selected date. For example, it sends `2026-10-30T20:00:00+01:00`. The selected date gives the applicable daylight saving offset.
60. At read, the core computes the item JSON field `pub_date_time` from `pubDate`. It gives RFC 3339 text with the source offset, or null if the source is unreadable. The UI edits `pub_date_time` only. The core writes no element with that name.
61. At draft save, the core compares the sent `pub_date_time` with the value from the current `pubDate`. The same value preserves the source bytes. A different time gives RFC 2822 text with the sent offset, for example `Fri, 30 Oct 2026 20:00:00 +0100`. A sent null over a readable value removes `pubDate`. For a new track, the core uses the supplied time or the default of item 53. For a new live item, a sent null supplies no item publication date.
62. If the core cannot read the source `pubDate`, the field is empty. The hint says "The feed has the date “…”. Studio cannot read it. Select a time to replace it." The source text stays until the user sets a time or repairs it.
63. The core reads and writes RFC 2822 and RFC 3339 in `crates/core/src/datetime.rs`. This module also supplies `parse_time` and uses no date crate.

### Date Findings And Repairs

64. For each track, a missing item `pubDate` gives the Notice `no_pub_date` with the title "{track} has no date". The reason is "Each app shows a different date, and the sequence of the tracks can change." The missing date is outside the optional-element exception. See [ADR 0388](0388-feed-check.md) items 4, 5 and 11.

    A podcast episode gets `no_pub_date` and `date_not_read` with the same individual repairs as a track. See [ADR 0389](0389-podcast-episodes-and-new-podcasts.md) item 22.
65. The sheet puts one row above these findings. It says "{n} tracks have no date" or "1 track has no date". When the core gives a release date, the row has **Use the Release Date**. With no release date, the group row has no button. Each finding keeps its own row with **Open the Track**.

    The sheet shows the buttons of items 65 to 68 only for writable feeds. See [ADR 0388](0388-feed-check.md) items 22 and 33.
66. The group repair gives the first undated track the release date of [ADR 0383](0383-catalog-and-overview.md) item 31. Each next undated track in release order gets a date one second older. The core makes one draft edit. One **Undo** removes it, and Review shows the repair before the write. See [ADR 0375](0375-undo-and-changed-fields.md) for Undo.
67. The Notice `date_not_read` applies to unreadable text in the channel `pubDate`, a track `pubDate` or `lastBuildDate`. Its reason gives the source text. If a small correction gives a readable channel or track date, the sheet offers **Correct the Date**. The core writes the same time in RFC 2822 form in the draft. For example, `Sat, 26 Sep 2026 4:20:00 GMT` becomes `Sat, 26 Sep 2026 04:20:00 GMT`. Review shows the repair.
68. A finding for an item date with no correction has **Open the Track**. The track's date field can replace the text. A channel date with no correction has no button. The editor has no field for the channel date of a release.

    A `lastBuildDate` finding has no button. Its reason says that the next write corrects it. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 47 for the build date.
69. The core supplies the findings, release date, corrections and repairs. The UI displays them and does not calculate dates for them. Checking preserves the feed bytes. A repair changes the draft only after the user selects its button. A read and write with no edit preserve the source bytes. See [ADR 0388](0388-feed-check.md) item 4 and [ADR 0368](0368-feed-types-and-feed-identity.md).

### Live Show Times

70. The start and end of a live item keep the offset that the UI sends. The core refuses a write with a nonempty time that `parse_time` cannot read. The messages are "The start time is not a time with a zone." and "The end time is not a time with a zone." This also applies to a connected app. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 39 and [ADR 0364](0364-connected-apps-and-grants.md) item 38.
71. When **End the Show** sets the status to `ended`, the core sets an empty or future end time to the time of the change. An end time at or before that time stays. The end time changes in the same draft, and Review shows it. A feed grant covers this automatic end time change in the same write as the status. The app can also change `end` on a `pending` or `live` item. See [ADR 0364](0364-connected-apps-and-grants.md) items 34, 35, 38 and 58.
72. `live::problems` gives warnings for two end time conditions. They permit a write because the namespace makes `end` recommended and approximate. The warnings appear below "End time" under [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 29.
    - An end before the start gives "The show ends before it starts."
    - A future end with status `ended` gives "The show has ended, but its end time is in the future."

## Rejected Options

- Warn about an incorrect address and continue, or check only edited fields. A bad address can reach listeners.
- Add a track with only an address. RSS 2.0 requires the enclosure size and type.
- Type the size and type for each new track. The host can give the actual facts.
- Show an edit box directly for a missing audio fact. The confirmation explains the risk for a missing value too.
- Renumber tracks by hand or move the dates with the positions. The core sets the numbers, and each track keeps its own date.
- Use "Track number" for the disc setting. It writes a different element.
- Upload to a host on selection. A host write requires an approved diff.
- Use FLAC as the main enclosure. An app that ignores alternatives must be able to play the MP3.
- Keep two copies of the same file under different names. The import can use the hosted copy again.
- Match a replacement by title. A title can identify the wrong track.
- Give each replacement a new address. A qualifying existing address preserves links and OP3 counts.
- Overwrite the library master at selection. A discard would leave the user without the old master.
- Keep a full upload route for desktop. Both shells can use parts.
- Use tus for upload parts. Studio needs one client. Tus needs a UI library or equivalent code.
- Use a service worker for offline work. Studio needs the host for a write, and a cache can give old data.
- Use a native `datetime-local` input or give only Linux a different field. The native time input fails in WebKitGTK, and two fields require separate checks.
- Use a picker library or a Studio calendar. The native date picker works across devices, and the UI has no build step.
- Use a typed time. Two select menus avoid typing errors.
- Set a zone in Settings or write all dates in GMT. The browser supplies a zone, and the selected offset preserves the artist's time.
- Format the feed date or duration in the UI. The format is a core feed rule.
- Use one date for all new tracks or give the first track the oldest date. Apps that sort by date can show the wrong sequence.
- Use the channel `pubDate` as the release date. It adds a second source for that date.

## Open Points

- Open the test release in Podverse, Fountain, Podcast Guru and Castamatic on an iPhone. Check the sequence with dates one second apart.
- A subsequent decision can give the file add form one date field for all new tracks.
- On a phone, upload a WAV file of more than 200 MiB on a mobile network. Change the network one time during the upload.
- Use "Add to Home Screen" on an iPhone and on an Android phone. Check that Studio opens without a browser bar. The Android check needs a device.
- On a real S3, R2, SFTP or folder file host, replace an MP3 through **More**. Check the Warning in Review. Write the feed and play the new audio at the unchanged address.
- On the iPhone, add a track with **The Audio Is Already Online**. Add a second track from a file. Write the draft and check **Download to This Device**. See the [operator human checks](../runbooks/operator-human-checks.md).
- On the iPhone, lock the vault. Add an MP3 file in "Add tracks". Studio asks you to unlock the vault. After you unlock it, the row shows the file facts. See the [operator human checks](../runbooks/operator-human-checks.md).

## How This Decision Is Checked

- `crates/core/src/web.rs` checks the facts from `HEAD`, a range response and a redirect.
- `crates/core/tests/model.rs` checks both track numbers after a removal, unchanged numbers after a field edit, and the automatic dates. It also checks alternate enclosure placement for a new track.
- `crates/core/src/feed/enclosures.rs` checks the two lossless alternatives. `crates/api/src/tests.rs` checks reuse of both hosted files after a repeated WAV import. It also checks the draft error and write refusal for an incorrect address.
- `crates/api/src/tests.rs` checks part order and repeat, the missing-part refusal, the part body limit and expiration. It checks that `finish` keeps the upload when the vault is locked and succeeds after the unlock. It and `crates/server/src/tests.rs` check public access to the manifest and icons. `crates/api/ui-tests/upload.test.mjs` checks the missing-part plan.
- `crates/core/src/datetime.rs` checks the time formats and corpus dates. `crates/core/tests/pipeline.rs` checks draft saves of dates and durations. `crates/core/tests/corpus.rs` checks duration reads and unchanged feed bytes.
- `crates/api/ui-tests/datetime.test.mjs` checks time conversion, daylight saving offsets, hints, time menus and the single date input. `crates/api/ui-tests/pages.test.mjs` checks the track date tab. `crates/api/ui-tests/duration.test.mjs` and `crates/api/ui-tests/audio.test.mjs` check duration and the locked facts.
- `crates/core/src/feed_check.rs` and `crates/api/src/tests/feed_check.rs` check date findings and repairs. `crates/api/ui-tests/feedcheck.test.mjs` checks the group row and the correction actions.
- `crates/core/src/live.rs` checks the problem fields and messages for incorrect times. It also checks the automatic end time change and the two warnings. `crates/api/src/tests/apps.rs` checks 422 `live_item_invalid` for a missing start or an incorrect end in a granted change. `crates/core/tests/pipeline.rs` checks the end time in a granted write.
- `crates/core/tests/pipeline.rs` checks replacement write order, a changed host file, confirmation, discard, shared addresses, a different extension, Blossom and the lossless pair. `crates/api/ui-tests/order.test.mjs` checks the replacement menu.
- Check upload progress and retry in Light and Dark and at 390 px. Check WAV and FLAC notices, file facts, the alternative enclosure rows and the diff. See the [Phase 6 visual check](../reviews/2026-10-23-phase-6-visual-check.md).
- Visual checks for "Properties" cover the closed row, the open row, the warning sheet, unlocked boxes and **Lock Values**. Check at 1000 px and at 390 px with touch. Check that a missing size opens the row. Check durations below and above one hour, and an unreadable duration, in Light and Dark and at 390 px.
- In WebKitGTK, check the calendar, menu labels, zone hint and layout at 1280 px and 390 px in Light and Dark. Check the date field and its buttons on **Track**.
- Check the missing-date group with three tracks. Check the repaired dates in Review and a channel date with **Correct the Date**. Check the end time in Review after **End the Show**. Check at 1280 px and 390 px in Light and Dark.
- Check a track row's open **More** menu and the Review warning for a same-address replacement. Check at 1280 px and 390 px in Light and Dark.
- The device and real file host checks are in Open Points.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0023 | 1: 1. 2: 2. 3: 3. 4: 3. 5: 4. 6: 5, 8–11. 7: 5. 8: 6. 9: 7. Consequences: 3–5. Invariants: 3, 5. |
| ADR 0024 | 1: 16. 2: 17. 3: 17. 4: 18. 5: 54. Consequences: 17, 54. |
| ADR 0026 | 1: 23. 2: 24. 3: 17, 25. 4: 23. 5: 26. 6: 27. 7: 27, 28. 8: 26. 9: 26. Consequences: 24, 26, 27. |
| ADR 0033 | 1: 30. 2: 31. 3: 26, 30. 4: 30. 5: 32. 6: 32. 7: 27. 8: 33. 9: 34. 10: 31. 11: 31. Consequences: 30, 31, 33. |
| ADR 0034 | 1: 28. 2: 27, 28. 3: 27, 28. 4: 29. 5: 29. Consequences: 28, 29. Invariants: 27, 28. |
| ADR 0040 | 1: 35. 2: 36, 44. 3: 37–42. 4: 36. 5: 36. 6: 40–42. 7: 39, 41, 42. Consequences: 36, 39. |
| ADR 0059 | 1: 46. 2: 47. 3: 47. 4: 48. 5: 47. 6: 49. 7: 50. 8: 51. 9: 51. 10: 52. 11: 52. Consequences: 46, 49, 51, 52. |
| ADR 0079 | 1: 16. 2: 17. 3: 17. 4: 18. Consequences: 17, 18. |
| ADR 0080 | 1: 18, 19. 2: 20. 3: 20. 4: 21. 5: 22. Invariants: 21. |
| ADR 0093 | 1: 55, 56. 2: 57. 3: 57. 4: 58. 5: 59. 6: 60. 7: 53, 61. 8: 62. 9: 70. 10: 70. 11: 63. Consequences: 55–59, 61, 70. |
| ADR 0094 | 1: 12. 2: 13. 3: 11, 14. 4: 14. 5: 9, 14. 6: 15. Consequences: 13–15. |
| ADR 0130 | 1: 9. 2: 9. 3: 10, 11. 4: 10. 5: 11. 6: 8. 7: 11. Consequences: 5, 9–11. |
| ADR 0304 | 1: 53. 2: 53. 3: 53. 4: 54–62. 5: 64. 6: 64. 7: 65. 8: 65, 66. 9: 64, 67. 10: 65, 67, 68. 11: 65, 68. 12: 69. 13: 71. 14: 71. 15: 72. 16: 72. Consequences: 53, 64, 66. |
| ADR 0310 | 1: 55. 2: 56. 3: 56, 57. 4: 57–63, 70. |
| ADR 0351 | 1: 35. 2: 35. 3: 35. 4: 37, 38. 5: 39. 6: 36, 39. 7: 40. 8: 41. 9: 41. 10: 38, 42. 11: 43. 12: 44. 13: 45. Consequences: 35, 37, 41, 45. |
