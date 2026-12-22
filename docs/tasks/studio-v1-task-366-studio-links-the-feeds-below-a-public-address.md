# Studio v1 Task 366: Studio Links The Feeds Below A Public Address

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), parts 201c and 201d. The base address linked no feed, and a new page got a name that is not in the style of the site.

Decision: [ADR 0360](../adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) items 11 to 15. Read it first. It owns each rule and each text of this task. [ADR 0359](../adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 26 own the folder layout.

Priority: fourth of four, after [task 365](studio-v1-task-365-keep-this-file-host.md). It has two parts. Part a is the core and the API (items 11 to 13). Part b is the UI (items 14 and 15). Each part is one run and one commit. The main session reviews and commits each part.

Status: open.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. Add no new color, dimension or marker. No feed rule in the UI (ADR 0065). `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it.

Open in ADR 0360: the place of a new artist page on a file host with a found layout. Until a decision, ADR 0359 item 25 applies with the name style of item 13. This task does not change that place.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector match | extend | crates/api/src/routes.rs | `match_connector` near line 4744 links a feed by the GUID of a listed file. Add the link by the feed address for the three types of item 11. |
| Address comparison | reuse | crates/core/src/address.rs | `folder_url` gives the public folder of a file host. The comparison of a feed address with a public address follows ADR 0299 item 8 and ADR 0291 items 19 to 22. |
| Layout detection | extend | crates/core/src/host_layout.rs | `detect` near line 148, `record_pattern` near line 197 and `pattern_of` near line 230 use the path of a listed feed file. Add the path from the address (item 12). |
| Path format | extend | crates/core/src/host_layout.rs | `format_paths` near line 489 and `release_path` near line 532 give the new names. Add the name style of item 13. |
| Base address change | extend | crates/api/src/routes.rs | `set_connector_base_url` near line 2369 saves a public address. The link of item 11 runs after it. |
| Upload form | extend | crates/api/ui/app.js | `ManualHostForm` near line 988 starts the field "Public address of the folder" empty. |
| Found list model | reuse | crates/api/ui/hostcard.js | The found list model near line 70 belongs to a card. The notice of item 14 is a different part of the page. |
| Layout tests | extend | crates/core/src/host_layout.rs | `detection_uses_audio_and_a_read_keeps_the_feed_path` near line 943 and the three tests after it. |
| Match tests | extend | crates/api/src/tests.rs | `a_folder_match_finds_the_folder_address_from_the_feeds` near line 5944. |
| Form model tests | extend | crates/api/ui-tests/welcome.test.mjs | The test "The upload form models cover both shells and both answers". |
| User guide | extend | docs/user-guide/hosts.md | The text of "Upload it yourself" and of the folder layout. |

## Rules

- The link by address applies only to the three types of item 11: a temporary area with a final public address, a `manual` file host that keeps the names, and a folder file host. A file host with an API keeps the link by the GUID of a listed file.
- A feed address below the public address of two file hosts gets no link.
- The link changes no feed and no draft. It records only the file host and the path of the feed.
- The core gives the start value of item 15 and the count of item 14. The UI calculates nothing.
- When the names on a file host have different styles, Studio uses its own style (item 13).

## Work

Part a:

1. The core: the link of item 11, when a file host gets its public address and when a feed comes into the collection.
2. The core: the layout of item 12 from the addresses of the linked feeds and of their audio files.
3. The core: the name style of item 13 for a new folder and a new feed file.
4. The API: the answer of a public address change gives the count of the new links. A route gives the common folder of the feeds with no file host.

Part b:

5. The UI: the notice of item 14 on the File hosts page, and the found layout on the card.
6. The UI: the start value and the line of item 15 in the form of a new file host.
7. The user guide.

## Acceptance Criteria

Mechanical, part a:

1. A core test: a feed with an address below the public address of one file host of item 11 gets the link, for each of the three types.
2. A core test: a feed with an address below the public address of two file hosts gets no link.
3. A core test: a feed with an address below the public address of an S3 file host gets no link by address.
4. A core test: the link makes no draft change, and the GUID and the address of the feed stay.
5. A core test: the found layout comes from the addresses of two linked feeds and their audio files.
6. A core test: on a file host with the folder `kulture_collection`, the new folder of "Matt Finlay" is `matt_finlay`. On a file host with two styles, the name has the style of Studio.
7. A server test: the answer of a public address change gives the count of the new links, and the route of work item 4 gives the common folder.

Mechanical, part b:

8. A Node test: the notice model gives the text of item 14 for 1 release and for 2 releases.
9. A Node test: the form model gives the start value and the line of item 15. It gives an empty field with no line when the core gives no common folder.

Each part: `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual, part b:

1. The notice of item 14 and the card with the found layout, at 1280 px and at 390 px.
2. The form of a new file host with the start value of item 15, at 1280 px and at 390 px.
3. The fit check at 390 px and 761 px, and `$edges()` of `tools/drive-ui.mjs`, pass for the page and the form.

The main session does the visual checks. A run that cannot do them reports them as open.

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
