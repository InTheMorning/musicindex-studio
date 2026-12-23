> Archived: superseded by [ADR 0382](../../adr/0382-feed-moves-retirement-and-copies.md) on 2026-12-23. ADR 0382 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0291: A Copy Brings Its Files And Names The Values Of Its Source Host, Review Names The Changed Parts And The Old Generator, And Studio Checks A www Difference

- Status: Superseded by ADR 0382
- Date: 2026-12-02
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-02 by the operator, in the conversation. The operator selected the recommended drawing of each of findings 45, 46, 55, 57 and 58.
- Technical choices: items 3, 7, 10, 13, 17 and 20 are choices of the main session.
- Changes: [ADR 0233](0233-each-add-form-finds-on-music-index-and-copies-the-found-feed.md) items 9 and 11. A copy can bring its files, and it names the values that point to the host of the source (items 1 to 11).
- Changes: [ADR 0282](0282-catalog-and-overview.md) item 97, after [ADR 0290](0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) items 15 to 20. A row of "What changes" shows only the parts of the place that change (items 12 to 15).
- Changes: [ADR 0265](0265-a-changed-feed-names-studio-as-its-generator.md) item 12. Review names the generator of a different tool before Studio replaces it (items 16 to 18).
- Changes: [ADR 0283](0283-feed-moves-and-retirement.md) item 12. Studio reads a feed at the two addresses when only `www.` is different (items 19 to 22).
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), [ADR 0372](../../adr/0372-artwork-and-file-fields.md), [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md), [ADR 0384](../../adr/0384-library-and-file-operations.md) items 26 to 28, [ADR 0365](../../adr/0365-file-host-connectors.md) (no deletion before each new file passes the confirmation).
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 45, 46, 55, 57 and 58.
- Bar: crosses modules (the copy in the core, the downloads, the file operations, the Catalog Review, the diff of a feed and the outside check). An agent can also follow ADR 0233 item 11 or ADR 0282 item 97 by mistake without this record.
- Changed by: [ADR 0292](0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md) items 4 to 10, on 2026-12-03. Item 2: brought files get names from their tracks. Item 15 and the open question: the line "After:" of a Catalog sheet names only the parts that change.
- Changed by: [ADR 0346](0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md) items 1 to 3, on 2026-12-15. Item 7 also finds a recipient with an address on the domain of the source host.

## Context

The tutorial walks of 2026-12-02 found five problems:

- Finding 45: an artist who leaves a host such as Wavlake copies each release with **Add a Release** > **Find on Music Index**. The copy keeps the addresses of the audio files and of the cover on the source host. **Move This Release…** finds no file in the library, and it shows only with two file hosts. The artist must drop each file again from the computer.
- Finding 46: the copy keeps three values that point to the source host: the OP3 prefix with the GUID of the source feed, the website of the source host, and the node of the host in each track. Review shows them as added values, with no note.
- Finding 55: the Review of the Catalog says "Independent, published by Doerfel-Verse". "Independent" means "no label", but a reader can think that it means "no publisher".
- Finding 57: the file host card shows **Different addresses** when the feed address has no `www.` and the folder address has it. The card gives no step.
- Finding 58: each write replaces the generator text of a different tool, for example "Handcrafted by Tjunta from Demu Open Source Template v0.1.1". An artist can remove a credit by accident.

## Decision

### A Copy Brings Its Files (Finding 45)

1. The form of a copy shows the checkbox "Bring the {n} audio files and the cover to my file host" when the found feed has one or more enclosures or images and the new release has a file host. The checkbox is selected at the start. The line below names the file host. When each enclosure gives a `length`, the line also gives the total size.
2. With the checkbox, Studio downloads each file into the release folder of the library after the make, as ADR 0287 item 26 does for an added feed.
3. When the downloads end, Studio adds to the draft the file operations that put each downloaded file on the file host of the release. It changes each address in the draft, as a move of a release does. The first write puts the files on the file host before it writes the feed. Review shows each new address.
4. A file that does not download keeps the address of the source. The Files page of the release names it, and the user can drop the file.
5. Studio deletes nothing on the source host. The source feed keeps its files.
6. Without the checkbox, the copy keeps the addresses of the source, as before.

### The Values Of The Source Host (Finding 46)

7. The core finds each value of the found feed that points to the host of the source:
   - An OP3 prefix with the GUID of the source feed ([ADR 0372](../../adr/0372-artwork-and-file-fields.md)).
   - A website whose host name is the host name of the source feed address.
   - A recipient that has the same address and the same `customKey` in each track, with a different `customValue` in each track. A host that holds one account for each track gives this pattern. An account of the artist has one `customValue` in each track, and it is not in this group.
8. The copy always puts the GUID of the new feed in each OP3 prefix. The form shows the line "Play counter: OP3 counts the plays of the new release."
9. The form shows the group "{n} values point to {host}" with one checkbox for each website and each recipient of item 7. Each checkbox says "Leave out …" and is selected at the start. `{host}` is the host name of the source feed address, with no `www.`.
10. The UI sends the selection only. The core leaves out each selected value when it makes the feed ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)). The splits of the other recipients do not change.
11. A value that the user keeps shows in Review as each other copied value.

### The Parts Of A Place That Change (Finding 55)

12. Each row of "What changes" shows only the parts of the place that change, one line for each part: "Label: {now} → {after}" and "Publisher: {now} → {after}".
13. No label gives "none". No publisher gives "self-published". Two or more names use the word "and", as now. The core gives the parts that change, with the names before and after. The UI makes the words only.
14. A page that is only a publisher keeps only its name (ADR 0345 item 97).
15. The place line of other screens does not change, for example the line "After:" of a sheet of the Catalog.

### The Old Generator (Finding 58)

16. When the base of a draft has a `generator` that does not name Studio, and the diff replaces it, Review shows one notice above the changes of that feed: "Studio replaces the generator "{old text}". Copy it into the description if you want to keep the credit." The notice is information, not a warning.
17. The core gives the old text with the diff of the feed. The core decides if the text names Studio, as ADR 0269 does when it reads the tag.
18. The write does not change ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) items 47 and 53). The "Generator" line of the changes stays.

### A www Difference Is Checked (Finding 57)

19. When a feed address and the folder address are different only in the start `www.` of the host name, the outside check reads the feed at the two addresses ([ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md)).
20. When the two reads give the same bytes, the core records that the addresses agree. The file host card shows no row for that feed, and the feed has no mark of a difference.
21. When the bytes are different, or a read fails, the row stays. Each feed of the row gives the lines "Feed: {address}" and "Folder: {address}", and the text "The two addresses give different files. Open the release and examine its address." A failed read gives "Studio could not read {address}." in place of the first sentence. A difference of more than `www.` gives the same two lines and the text "Open the release and examine its address."
22. The check writes nothing and needs no vault (ADR 0259). The core makes the comparison.

## Alternatives Considered

- Finding 45: a button on the Files page of the release, or no change. Not selected by the operator.
- Finding 46: change each value with no question, or only a note in Review. Not selected by the operator.
- Finding 55: "No label" in place of "Independent", or no change. Not selected by the operator.
- Finding 57: a text that explains `www.` with no read, or no change. Not selected by the operator.
- Finding 58: keep the generator of a different tool, or no change. Not selected by the operator.

## Consequences

- A copy of a Wavlake release puts its files on the file host of the artist at the first write, and Review shows the new addresses.
- A copy of a Wavlake release pays the address of the artist only, when the user keeps the two selected checkboxes.
- After **Publish** with three artists, each artist row of "What changes" says "Publisher: self-published → Doerfel-Verse".
- The card of the doerfelverse.com folder shows no row for "Come Back To Me" when the two addresses give the same file.
- A write of a hand-made feed names its old generator in Review.
- ADR 0233, ADR 0282, ADR 0265 and ADR 0283 have a "Changed by" line that names this ADR.

## Open Questions

- Closed by ADR 0292 items 8 to 10: the line "After:" of a sheet of the Catalog names only the parts that change.

## How This Decision Is Checked

- Items 2 to 5: a core or API test. A copy with the checkbox and a local test host gives a draft whose enclosures and image have addresses on the file host of the release, and the write puts the files there.
- Items 7, 8 and 10: a core test with a feed in the Wavlake pattern. The copy has the new GUID in each OP3 prefix, and the selected website and recipient are not in the new feed. A recipient with one `customValue` in each track is not in the group.
- Items 12 and 13: an API test of `catalog_changes` and a Node test of the lines.
- Items 16 and 17: a core test. A base with the generator of a different tool gives its old text, and a base with a Studio generator gives none.
- Items 19 to 21: a core test with a local web server that gives the same bytes at the two addresses, and a test with different bytes.
- Visual check (main session): screenshots of the copy form, the Review of the Catalog, the Review of a hand-made feed and the file host card at 1280 px and 390 px, and the fit check at 390 px and 761 px.
