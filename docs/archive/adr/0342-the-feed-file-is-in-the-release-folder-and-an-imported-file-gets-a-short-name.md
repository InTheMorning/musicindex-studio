> Archived: superseded by [ADR 0384](../../adr/0384-library-and-file-operations.md) on 2026-12-23. ADR 0384 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0342: The Feed File Is In The Release Folder, And An Imported File Gets A Short Name

- Status: Superseded by ADR 0384
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-15 by the operator, through a questionnaire with drawings. The operator selected "Inside, with the release name" for the place of the feed file (items 1 to 4), and "Short names, as a copy" for the name of an imported file (items 8 to 11).
- Technical choices: the main session made each choice that the operator choices do not give. Items 3, 4, 5 to 7, 10 and 11 are such choices.
- Source: the orchestrator session sent three requests from musicindex-research `b974b94`, `research_notes/hosting/folder-structure-of-hosted-files.md`, section "What This Tells Studio". The script `studio_layout_sim.py` of that note does the steps of `host_layout::pattern_of` again in Python. It uses 483 self-hosted feeds from the Stophammer backup copy of 2026-12-14. That script is not a run of Studio.
- Changed by: [ADR 0352](0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 26 and 30, on 2026-12-17. Item 8: the image and the transcript of a track get the name of the track. The person can change each name (ADR 0352 item 27).
- Bar: crosses modules (the folder layout and the import in `studio-core`, and the example of the File hosts page in the UI). An agent can also make the opposite choice by mistake: ADR 0339 item 25 puts the feed file adjacent to its release folder, and ADR 0287 item 32 keeps the name of the first upload.
- Changes: [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 25, the place of the feed file in the fixed values. Items 1 to 4 of this ADR replace it. Item 23, the files that the detection reads. Items 5 to 7 of this ADR replace it.
- Changes: [ADR 0287](0287-library-and-file-operations.md) item 32, the sentence "The first upload of a file keeps its name". Items 8 to 11 of this ADR replace it.
- Changes: [ADR 0292](0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md) items 4 to 7. Item 8 of this ADR applies them also to an import.
- Uses: [ADR 0287](0287-library-and-file-operations.md) item 9 (the feed file of a release folder in the library), [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) item 91 (the values of the select).

## Context

ADR 0339 item 25 puts the feed file of a release adjacent to its release folder in the fixed values: `my-album.xml` and `my-album/`. In the library, ADR 0287 item 9 puts the feed file in the release folder: `my-album/my-album.xml`. In the research data, no self-hosted feed has its feed file adjacent to its release folder. 218 of the 483 feeds (45%) have it in the release folder.

ADR 0339 item 23 finds the layout from each media file of a feed. In the research data, 90 feeds (19%) give "Mixed" only because an image is in a different folder from the audio.

ADR 0287 item 32 keeps the name of the first upload of a file, for example `01 Song.mp3`. 39% of the self-hosted feeds have a space, a `+` or a `%` in a path. ADR 0292 gives short names only to the files of a copy.

## Decision

### The Place Of The Feed File

1. In the values "A folder for each artist" and "One folder for each release", the feed file of a release is in its release folder. Its name is the name of the folder with `.xml`: `sara-jade/my-album/my-album.xml`. In "All files in one folder", the feed file is in the base folder, as before.
2. The paths on the host are thus the same as the paths in the library (ADR 0287 item 9).
3. Technical choice: a feed that is on a host keeps its address. Studio does not move a feed file for this decision. A new release on that host uses item 1.
4. Technical choice: the artist page and the label page keep their place. This ADR changes only the feed file of a release.

### The Files That The Detection Reads

5. Technical choice: the layout detection of ADR 0339 item 23 finds the folder of a release only from its audio files: the enclosures and the alternate enclosures. An image does not change the result.
6. Technical choice: a new image of a release goes into the release folder.
7. Technical choice: the other causes of "Mixed" in the research data stay as they are. These causes are audio in two or more folders, a feed file in a different folder, and a folder name that is not the stem of the feed file.

### The Name Of An Imported File

8. A file that the person imports into a release gets the name of ADR 0297 item 11. An audio file gets `{nn}-{title}.{ext}`. The image of the channel gets `cover.{ext}`, and each other image gets `image-{n}.{ext}`.
9. The name is the name in the release folder of the library, and thus also the name on the host (ADR 0287 item 20).
10. Technical choice: Studio gives the name at the import, from the position and the title at that time. A later change of the title or the position does not change the name. When the track has no title, the name uses the file name with no extension.
11. Technical choice: a file that is already on a host keeps its name and its address. A changed file continues to get the hash name of ADR 0287 item 32.

## Consequences

- A host that Studio makes has the same folders as most self-hosted music feeds, and the same folders as the library.
- On a host with older releases, the feed files of older releases stay adjacent to their folders, and new feed files go into their folders.
- More hosts give "Found on this host". This is an inference from the research data. The research script does not examine it.
- A host path has no space, `+` or `%` for each file that Studio imports.

## Checks

- A `studio-core` test: the paths of a new release in each fixed value, with the feed file in the release folder.
- A `studio-core` test: a feed with its audio in one folder and its cover in a different folder gives a pattern, not `Mixed`.
- A `studio-core` test: an import of `01 First Song!.mp3` and `Album Art.JPG` gives `01-first-song.mp3` and `cover.jpg` in the release folder.
- A `studio-core` test: a feed file on a host keeps its path after this change.
