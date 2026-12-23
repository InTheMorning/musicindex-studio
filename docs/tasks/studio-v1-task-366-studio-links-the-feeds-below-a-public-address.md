# Studio v1 Task 366: Studio Links The Feeds Below A Public Address

Source: [finding 201](../reviews/2026-11-23-ui-findings.md), parts 201c and 201d. The base address linked no feed, and a new page got a name that is not in the style of the site.

Decision: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 33, 35, 36 and 69 to 75. Read it first. It owns each rule and each text of this task. Items 32 to 38 of that ADR own the folder layout. In the text below, an item number with no ADR is an item of the archived ADR 0360. The item map of ADR 0366 gives the new item.

Priority: fourth of four, after [task 365](studio-v1-task-365-keep-this-file-host.md). It has two parts. Part a is the core and the API (items 11 to 13). Part b is the UI (items 14 and 15). Each part is one run and one commit. The main session reviews and commits each part.

Status: built. The sections "Result of part a" and "Result of part b" give the results.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Use each UI text of ADR 0360 as written. Add no new color, dimension or marker. No feed rule in the UI (ADR 0065). `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR. If a rule of ADR 0360 cannot be built as written, stop and report. Do not make a design decision.

The code search of 2026-12-22 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T111530Z-9.txt`. Examine each location before you use it.

From task 365 (ADR 0360 item 9): a kept file host has the stored kind `temporary` and the mark `kept` in its configuration (`connector::is_kept_temporary`). For item 11 it is a temporary area with a final public address, so the same code path applies. Its files are in the folder `temporary/` of the user folder.

Open in ADR 0360: the place of a new artist page on a file host with a found layout. Until a decision, ADR 0359 item 25 applies with the name style of item 13. This task does not change that place.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector match | extend | crates/api/src/routes.rs | `match_connector` near line 4823 links a feed by the GUID of a listed file. Add the link by the feed address for the three types of item 11. |
| Address comparison | reuse | crates/core/src/address.rs | `folder_url` gives the public folder of a file host. The comparison of a feed address with a public address follows ADR 0299 item 8 and ADR 0291 items 19 to 22. |
| Layout detection | extend | crates/core/src/host_layout.rs | `detect` near line 148, `record_pattern` near line 197 and `pattern_of` near line 230 use the path of a listed feed file. Add the path from the address (item 12). |
| Path format | extend | crates/core/src/host_layout.rs | `format_paths` near line 489 and `release_path` near line 532 give the new names. Add the name style of item 13. |
| Base address change | extend | crates/api/src/routes.rs | `set_connector_base_url` near line 2438 saves a public address. The link of item 11 runs after it. |
| Upload form | extend | crates/api/ui/app.js | `ManualHostForm` near line 988 starts the field "Public address of the folder" empty. |
| Card models | extend | crates/api/ui/hostcard.js | The found list model near line 70 belongs to a card. Add the model of the notice of item 14. |
| Count words | reuse | crates/api/ui/outsidecheck.js | `kindsText` gives "2 releases and 1 page". Export it. |
| Error steps | extend | crates/api/ui/errors.js | `ERROR_STEPS` gives the step of each error code. Add the two errors of item 11. |
| Error codes | extend | crates/api/src/error.rs | The connector errors get their API codes here. |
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

## Result of part a

Part a is built: the link of item 11, the layout of item 12, the name style of item 13 and the API of work item 4. ADR 0360 items 2, 11 and 12 hold each technical choice of the main session. Six runs of `gpt-6.2-sol` built it, and `gpt-6.3-astra` reviewed it six times. The review texts are in `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/`. Their names are `20261222T143106Z-9`, `20261222T150010Z-12`, `20261222T153324Z-11`, `20261222T155922Z-11`, `20261222T161850Z-11` and `20261222T163027Z-12`. Each High and each Medium finding has a correction and a test, but not the limits below.

The design: Studio links a feed by its address to a temporary area. Before its first write, the feed reads from its public address through its connector, as a `manual` file host does. `address::is_temporary_feed_from_public` gives this state. `crates/core/src/pipeline.rs` and `crates/core/src/outside.rs` did not change.

The API gives `linked_count` in the answer of `POST /api/v1/connectors`, of `PUT /api/v1/connectors/{id}` and of the write that completes a reviewed address change. `GET /api/v1/connectors/suggested-address` gives `base_url`, or `null`.

Known limits, with no correction in this task:

- A Files upload that started before the link and ends after the first write can replace the written feed file (the limit of ADR 0015).
- A connected app that writes to a temporary area gets a success before **Check**, while the public feed is old.
- After the expiry, the person can discard the draft that holds the only copy of a feed file. This also applies to a written feed, as before this task.
- The automatic link sets no release files host. **Use This File Host** sets it (ADR 0299 item 141).
- The link by GUID of `match_connector` applies also to a deleted feed and to a feed with a planned move.
- The copy in the release folder after a **Refresh** through a file host, and the file move of the Files sheet with a stale read.
- A public 404 and a network failure give the same connector error.
- `linked_count` is 0 after a discard that completes an address change.
- The name style does not use folder names that are not a field of the pattern. `detect` does not calculate a known pattern again after a page comes into the collection.
- A path with an empty segment in a direct connector call, and the time that the lock of the first copies is held.

## Part b

This run builds work items 5 to 7 and criteria 8 and 9. ADR 0360 items 11, 14 and 15 own each text.

The API:

1. Each answer that has `linked_count` also gives `linked`: the rows of the linked feeds, in the form of the list `linked` of `POST /api/v1/connectors/{id}/match`. The answers are `POST /api/v1/connectors`, `PUT /api/v1/connectors/{id}` and the write that completes a reviewed address change. Extend the server tests that examine `linked_count`.
2. The two errors of ADR 0360 item 11 get their own steps. Now they have the API code `conflict`, and its step is about a page that changed in a different place. Give each error its own kind in the core and its own code in `crates/api/src/error.rs`:
   - "{path} is in this file host already, and Studio did not write it for this feed" gets the code `host_path_has_other_file`.
   - "{path} is the path of a feed on this file host" gets the code `host_path_of_feed`.
   Each place that examines `ConnectorErrorKind::Conflict` or `PipelineErrorKind::Conflict` for these two errors must continue to work. The expiry in `crates/api/src/temporary.rs` is one such place. Extend the server tests that examine these errors with the code.

The UI:

3. `ERROR_STEPS` of `crates/api/ui/errors.js` gets the two codes, each with `needsUser: true` and the step of item 11. Extend the Node test of the error steps.
4. The notice of item 14. Export `kindsText` from `crates/api/ui/outsidecheck.js` and use it. Do not copy it. Add the model `hostLinkNotice(name, feeds)` to `crates/api/ui/hostcard.js`. It gives `null` for no feed. For feeds it gives the text of item 14 with the words of `kindsText`, for example "1 release", "2 releases" and "2 releases and 1 page".
5. The File hosts page (`Hosts` in `crates/api/ui/app.js`) shows one notice. After an add, the feeds are the list `linked` of the add answer and of the match answer together, with no feed two times. After the save of a public address in a card, the feeds are the list `linked` of that answer. Replace the present line "Studio can now write N feed(s) through" with the model.
6. The card shows the found layout. Examine if the control "Folder layout" of the card shows the found layout after a link. If it does, change nothing and report it.
7. The start value of item 15. Add a model to `crates/api/ui/welcome.js` that takes the answer of `GET /api/v1/connectors/suggested-address` and the field value. It gives the start value and the line of item 15.
   - The line shows only while the field value is the suggested address.
   - With `base_url: null`, the start value is empty and the model gives no line.
   - `ManualHostForm` uses the model for the field "Public address of the folder (recommended)".
   - The value that the person typed must not change when the answer arrives late.
8. The edit form of a temporary area with no final public address uses the same model for its field "Final public address" (item 15).
9. The user guide `docs/user-guide/hosts.md` gets these parts: the link of the releases below the public address, the notice, the start value of the field, and the two errors of item 11 with the step for each.

Tests: criteria 8 and 9 in `crates/api/ui-tests/`. Add the cases "1 page" and "2 releases and 1 page" to criterion 8.

Not in this run: the visual checks. The main session does them.

Checks: `node --check` on a `.mjs` copy of each changed UI file in $TMPDIR, then `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

## Result of part b

Part b is built. The API gives the rows `linked`, and the two errors of item 11 have their own codes and steps. The UI has the notice of item 14 and the start value of item 15. One run of `gpt-6.2-sol` built it. `gpt-6.3-astra` reviewed it two times. The review texts are `20261222T164912Z-13` and `20261222T170725Z-11`, in the folder of part a.

The main session corrected these points after the two reviews and its own walks:

- The step of the error for a different file named a control that does not exist, and the core refused the delete of that file. The step now names "Show All Files…", and `host_files::uses` does not count a different file at the path of a linked feed. The Files sheet does not rename such a file.
- The check for a different file is `Connector::holds_other_file`. Only a temporary area gives `true`, for a regular file, with no request to a host. The second check of a delete uses the file hosts of that time.
- A draft that got this error showed "Studio could not save the draft." The code is now an open error, and the page says "Studio could not open the draft."
- The failed write of a change set gave no step for the two errors. It now gives the step of each.
- The notice of an add stayed after a link in a card, and a late address answer could change the field after a submit. The notice now shows the name of its file host at that time.
- `kindsText` counted a medium with a capital letter as a page.

Walks with `tools/drive-ui.mjs`, at 1280 px and 390 px, with the fit check at 390 px and 761 px:

- The form of "Upload it yourself" in the desktop app: the start value, the line, a typed value and an empty value that stay, the notice and the found layout on the card.
- The edit form of a temporary area: the start value, the line, the notice after **Save** and the found layout.
- The error for a different file on the release page, and the delete of that file in the Files sheet.
- The error of an upload to the path of a feed, in the Files sheet.

Not walked: the form of "Upload it yourself" on a server. The walk harness serves the UI in desktop mode. [The operator human checks](../runbooks/operator-human-checks.md) Server item 20 gives the check.

The search for the same defect examined each test of the code `conflict` in `app.js` and `editor.js`. It also examined `writeFailText`, the list of open errors and each notice of the File hosts page. The notice "N feeds stay read-only" and the row "Feeds" of a card keep the word "feeds".

Known limits, with no correction in this task:

- The write that completes a reviewed address change shows no notice. ADR 0360 has the open point.
- On the desktop, a folder of "Upload it yourself" can have no feed file. Each feed then stays read-only, and the page gives no step (finding 210).
- The Files sheet shows the name of the feed in the column "Used by" for a different file at the path of the feed (finding 215).
- A file at the path of a linked feed that Studio cannot read as a feed counts as a different file. The person can delete it.
- An open error of a draft is known by its code only. A save that fails with the same code shows the text of a failed open.
- With the menu of a card open, the walk reports two axe faults of the shared menu. The baseline list has the same faults for other menus. The cause is in `menu.js`, from before this task (finding 211).

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
