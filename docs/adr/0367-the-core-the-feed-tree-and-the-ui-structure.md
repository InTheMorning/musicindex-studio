# ADR 0367: The Core, The Feed Tree And The UI Structure

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0001](../archive/adr/0001-one-core-with-desktop-and-server-shells.md), One core and two shells.
- Supersedes: [ADR 0002](../archive/adr/0002-rust-core-json-api-browser-ui.md), Rust core, JSON API and browser UI.
- Supersedes: [ADR 0012](../archive/adr/0012-lossless-tree-with-a-typed-model.md), Lossless XML tree and typed model.
- Supersedes: [ADR 0016](../archive/adr/0016-ui-without-a-build-step.md), UI without a build step.
- Supersedes: [ADR 0022](../archive/adr/0022-the-editor-sends-the-model-with-entry-keys.md), Draft model and entry keys.
- Supersedes: [ADR 0031](../archive/adr/0031-a-new-element-takes-its-hosted-position.md), Hosted element position.
- Supersedes: [ADR 0042](../archive/adr/0042-ui-models-with-node-tests.md), UI models and Node tests.
- Supersedes: [ADR 0061](../archive/adr/0061-a-text-value-has-no-space-at-its-ends.md), XML whitespace at the ends of text.
- Supersedes: [ADR 0065](../archive/adr/0065-the-core-applies-each-feed-rule.md), Feed rules in the core.
- Supersedes: [ADR 0115](../archive/adr/0115-a-changed-value-keeps-the-escape-form-of-its-source.md), Source escape form.
- Supersedes: [ADR 0127](../archive/adr/0127-a-changed-feed-gets-a-new-build-date.md), Build date of a changed feed.
- Supersedes: [ADR 0265](../archive/adr/0265-a-changed-feed-names-studio-as-its-generator.md), Generator of a changed feed.

## Context

Studio edits hosted Podcasting 2.0 music feeds. One browser editor uses the same core on the artist's computer and on a public service. The core keeps the source XML and exposes a typed model for edits. Review shows the changes before a write to the file host.

## Decision

### Core And Shells

1. Studio has one core and two shells. Both shells use the same core, API and UI. The desktop shell runs on the artist's computer without a hosting service or a public server. The Tauri app shows the local API's UI in a native window. See [ADR 0376](0376-shell-navigation-and-page-fit.md) items 103 to 131.
2. The server shell lets an operator serve the same API and UI to web users behind sign-in. A server-only function stays in that shell. See [ADR 0363](0363-the-server-sign-in-and-sessions.md) items 3 and 13 for sign-in. The server keeps its users' secrets as specified in [ADR 0362](0362-vault-and-keys.md) items 1 to 5.
3. The Rust library `studio-core` contains the feed model, RSS reader and writer, connectors, vault and write pipeline. It contains no HTTP server or UI code and has no shell dependency. Each core function must work without a network service from the musicindex project. Music Index search needs a network connection under [ADR 0385](0385-collections-and-account-transfer.md) item 2. The core can make HTTP requests for operations such as connector reads and feed discovery.
4. The axum service in `studio-api` exposes core functions as a JSON API. One browser UI and other tools can use that API. Update the UI in the same commit as an API contract change. The editor uses the prefix `/api/v1` for the routes in items 16, 18, 37 and 38. The UI requests hosted writes through the API. See [ADR 0365](0365-file-host-connectors.md) items 16 and 17 for the write pipeline rules.
5. Studio keeps each user's full feed collection and the method that writes each feed. See [ADR 0385](0385-collections-and-account-transfer.md) items 1 to 6. This repository uses `../mi-studio` as reference material only. It copies no code from that project.

### Browser Files And UI Models

6. The UI in `crates/api/ui/` uses plain HTML, CSS and JavaScript modules. It has no build step, package manager or `node_modules`. Its components use htm templates without JSX.
7. The UI uses one vendored module for its components, `htm/preact/standalone.module.js` from htm 3.1.1. It includes Preact 10, its hooks and htm. The copy is `crates/api/ui/vendor/htm-preact-standalone.module.js`, with the Preact MIT and htm Apache-2.0 licenses. The npm package integrity value is `sha512-983Vyg8NwUE7JkZ6NmOqpCZ+sh1bKv2iYTlUkzlWmA5JD2acKoxd4KVxbMmxX/85mtfdnDmTFoNKcg5DGAvxNQ==`. The UI texts use a second vendored module, the nine files of the folder `esm` of `@fluent/bundle` 0.19.1 with no change. The copy is in `crates/api/ui/vendor/fluent-bundle/`, with the Apache-2.0 license. The npm package integrity value is `sha512-SWJLZrPamDPsJlFFOW1nkgN0j0rbPbmSdmK0XAoXlyqKieLtMVl4vzng3aR5pwKoUx0scug8+YY2oct3fdfy9A==`. See musicindex ADR 0162 R-LANG-2. When a vendored file changes, update its version and integrity value in this record.
8. The API crate includes the UI files in the Rust binary at compile time and serves them through `ui.rs`. Both shells need no separate UI files. Each model module is a UI file. Studio serves no test file. Only `tools/drive-ui.mjs` injects `tools/vendor/axe-core/axe.min.js`, which the API crate does not include. See musicindex ADR 0148 R-UICHECK-3 item 2.
9. The UI sends its API requests only to Studio. Scripts, styles, fonts and frames load only from Studio. The browser loads hosted images and audio from their HTTPS addresses. See [ADR 0372](0372-artwork-and-file-fields.md) items 46 to 54 for media and the Content Security Policy.
10. Put UI logic that needs a test in a model module in `crates/api/ui/`. A component calls the module. The module gives values from its arguments only. It imports no Preact and reads no DOM, `window`, `history`, storage or network.
11. Put model tests in `crates/api/ui-tests/*.test.mjs`. Use only `node:test` and `node:assert/strict` as the test framework. The repository has no `package.json` or JavaScript packages. Model tests do not need a DOM. Rust text tests and visual checks examine component markup and styles where applicable.
12. The Node tests are the fourth CI check. The file `texts.mjs` gives the English texts to the models. CI installs Node.js 22 and runs `node --import ./crates/api/ui-tests/texts.mjs --test crates/api/ui-tests/*.test.mjs`. The commit gate runs all model tests through `tools/node --import ./crates/api/ui-tests/texts.mjs --test crates/api/ui-tests/*.test.mjs`. On Linux x64, `tools/node` downloads the pinned Node.js archive on first use and refuses an archive with a different SHA-256. It uses `.studio-dev/tools/`, which Git ignores. Other platforms need Node.js 22 on the PATH.

### Feed Rules And Edit Aids

13. A feed rule decides what the written feed holds after a user action. Each API client gets the same feed after the same user action because the core applies each feed rule. The UI has no copy of a feed rule. A feed rule in the core needs no change if the UI has no copy. The core can change a sent value to apply a rule. A read and a write with no edit keep the same bytes.
14. An edit aid can give a start value or a display value in a UI model module. The user sees the result before the save and can change it. Editor display rules remain in their own records.
15. When one sent field needs the form of the feed, the UI sends its plain value. A step of `pipeline::replace_model` after `number_tracks` compares it with the draft and applies the rule. The UI uses the value that the core returns, unless the user changed the field during the save. This applies to the cover and to `itunes:explicit`. See [ADR 0373](0373-editor-pages-and-fields.md) item 26 for the explicit form.
16. When one user action changes more than one feed element, a core route changes the draft and returns the new model. The UI sends pending edits before it calls a listing route or sends `POST /feeds/{id}/live-items/{guid}/status`.
17. The UI sends the cover address in `image` and sends empty text in `image` to clear the cover. The core applies `keep_cover_form` at draft save. The function changes the cover only when the sent `image` differs from the draft value. The display functions `coverOf`, `coverForm` and `coverConflict` in `cover.js` are edit aids. See [ADR 0372](0372-artwork-and-file-fields.md) items 3 to 6 for the cover tags.
    - With only an RSS cover, the core puts the address in `rss_image.url` and leaves `image` empty.
    - With two cover tags, the core puts the address in `image` and `rss_image.url`.
    - With only `itunes:image` or with no cover tag, the address stays in `image`.
    - An empty address removes `image` and the full `rss_image`.
18. `POST /feeds/{id}/listing` accepts `{"hidden": true}` or `{"hidden": false}` and returns the new model. `POST /feeds/{id}/listing/{platform}` takes the same body and changes each block with that `id`. It returns HTTP 404 when the draft has no matching block. [ADR 0373](0373-editor-pages-and-fields.md) items 32 and 33 give the tag rules.
19. The draft model response gives `hidden` from `Feed::hidden`. The UI uses this value.
20. The core makes `alternate_enclosures` in the upload facts of a lossless file. Import and audio replacement use those entries in the item. [ADR 0371](0371-tracks-audio-files-and-dates.md) item 32 gives the enclosure details.
21. Each task packet that changes the UI has the constraint "No feed rule in the UI (ADR 0367)". The task reviewer examines each new UI function that changes the model against items 13 and 14.
22. The Node guard fails if `cover.js` exports `withCover` or if `listing.js` exports `isHidden`, `withHidden` or `withPlatformBlock`. `editor.js` must not define `alternateEnclosures`. The Node guard checks for its function declaration. The failure message names the decision and tells the developer to use the core.

### XML Source And Element Positions

23. The reader keeps a lossless XML tree with each element, attribute, text node, CDATA section, comment and XML declaration. It keeps the source bytes of each tag. The typed model is a projection of the tree. The core reads modeled elements into typed values.
24. The XML reader accepts UTF-8 only. A feed in a different encoding gives an error.
25. The writer starts from the source tree. It keeps the source bytes of each modeled element with the same typed value. It replaces a changed element at its position and removes an element that the user removed. It keeps unmodeled elements unchanged and uses the source prefix for each namespace. The diff shows only changes. See [ADR 0368](0368-feed-types-and-feed-identity.md) item 4 for pass-through.
26. For a new element, the usual position is after the last element of the same name. With no such element, insert it before the first type that must follow it, or at the end of its parent.
27. The pipeline gives the writer the hosted base of the draft at each draft change. The hosted position applies to direct children of the channel and of an item. Nested children, such as those in `podcast:value`, use the usual position.
28. For an element type missing from the draft parent, use its position in the hosted parent when possible. This keeps a text edit in one place after the user clears and retypes a value.
    - Use the position after the nearest earlier hosted sibling that the draft has. If there is no earlier match, use the position before the nearest subsequent hosted sibling that the draft has.
    - Match an existing hosted item by GUID. For a new item, use the last hosted `item` as its sequence model.
    - With no existing alternate enclosure and no hosted position, put the new `podcast:alternateEnclosure` elements directly after `enclosure`. See [ADR 0371](0371-tracks-audio-files-and-dates.md) item 32.
    - Use item 26 when there is no hosted position and no applicable position after `enclosure`. See item 29 for channel `link` and `itunes:new-feed-url`.
29. A new channel `link` goes directly after `title` when the draft channel and the hosted channel have no `link`. If there is no `title`, use item 26. When the two channels have no `itunes:new-feed-url`, put the new `itunes:new-feed-url` first in `<channel>`. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 70.
30. When the user adds a removed publisher link again, restore the matching written entry on each side. On the publisher page, put it after the nearest preceding base entry that remains. If no preceding base entry remains, put it first. See [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 9 for the sequence on the release and item 10 for a new link on the publisher page.

    Preserve unchanged attributes. Studio adds no `title` to an existing or restored link without one. An edit through `edit_draft` restores the base bytes when the model equals the base apart from entry identity, `lastBuildDate` and `generator`.
31. For new XML elements, take the attribute sequence from source elements of the same qualified name. Start with the sequence of the first source element. For each subsequent source element, add each missing name to the sequence.
    - Put it directly after the nearest preceding name from that element in the sequence.
    - If there is no preceding match, put it before the nearest subsequent match.
    - If there is no match, put it at the end.

    Attributes whose names do not occur in the source elements follow the other attributes in their own sequence.

### Modeled Text And XML Escapes

32. The core removes XML whitespace from the start and end of every modeled text value. XML whitespace is space, tab, carriage return and line feed. Whitespace inside the value stays. A whitespace-only element gives an empty value. This applies to the channel and items of each feed type. Attribute values keep their whitespace.
33. The writer removes the same whitespace from the new and source values before it compares them. Equal values keep the source bytes, including the source line format. A changed value has no added whitespace at its ends. A changed CDATA value stays in CDATA.
34. The writer uses `&amp;` for `&` and `&lt;` for `<` in XML escaped values. It uses double quotes around rewritten attributes and writes `&quot;` for a double quote inside them. In text, it escapes `>` in `]]>` as XML requires.
35. For `'`, `"` in text and `>`, the writer keeps the literal or entity form of the source value for each character. The source is the element's own text or the attribute's own text. For each character, the first occurrence in the source value gives its escape form. A character reference counts as an occurrence.

    `Attribute` keeps the escape form of its source text. A change to a different attribute has no effect on this form. For escaped text, `Element::set_text` gives the source form to `Text::with_form`. `Text::new` uses the default form for new text.
36. A character reference such as `&#39;` counts as the entity form. Use `&apos;`, `&quot;` or `&gt;` when the source value has no form for that character. This includes a new element, a new attribute or a value that did not contain the character. The entity form follows the Apple Podcasts recommendation.

### Draft Model And Saves

37. `GET /feeds/{id}/draft` gives the typed draft model as JSON. Each list entry has a `key` equal to its position in that draft list, starting at 0.
38. The UI sends the full changed model through `PUT /feeds/{id}/draft`. The core reads the draft again and matches each sent key in the same list. It uses that entry's source element when it applies the sent values. A missing key on a sent entry means a new entry. A draft key that the UI omits means removal. The sent list gives the new sequence.
39. The core refuses a key absent from the draft or a key that occurs twice in one list. The API gives HTTP 422 `invalid_model`. The draft stays unchanged.
40. The draft revision is a hash of the draft bytes without `lastBuildDate` and `generator`. The UI sends the revision it edited. The core refuses a stale revision and leaves the draft unchanged. The API gives HTTP 409 `stale_revision` for this refusal. A successful save returns the new model with new keys and the new revision.
41. The UI sends each unchanged field with the value it received. To clear an ordinary text field, it sends `null`. The writer removes the element. Fields with a specific feed rule use that rule's input.
42. The core gives a sent item with no key and no GUID a random UUID version 4 for its item GUID.
43. The editor shows the feed and existing item GUIDs as read-only. The core refuses a sent change to a feed `podcast:guid` or keyed item GUID that the draft already has. [ADR 0368](0368-feed-types-and-feed-identity.md) items 5 to 7 and 10 to 16 give identity changes outside the typed editor.
44. The UI schedules the draft save 700 ms after the last edit. Each new edit starts the timer again. An operation that needs pending edits can start the save earlier. The UI waits for the current save response before it sends the next save. When the user opens a different page before the save, the UI sends the save immediately. If that save fails, the edits return with the feed page. A save changes only the draft. Approved writes and granted writes follow [ADR 0369](0369-review-and-write.md) items 1 to 4 and [ADR 0364](0364-connected-apps-and-grants.md) items 47 and 48.
45. Studio keeps each snapshot with no retention limit. The collection database grows as it keeps snapshots. See [ADR 0369](0369-review-and-write.md) item 4 and [ADR 0385](0385-collections-and-account-transfer.md) item 5.
46. A new track needs an enclosure URL. The user can supply its address. For files supplied through Studio, see [ADR 0372](0372-artwork-and-file-fields.md) items 29 to 31. Studio connects to file hosts under [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 1.

### Build Date And Generator

47. The core alone sets the channel `lastBuildDate` and `generator` for a changed feed. The typed model holds these fields, and the editor cannot set them. The writer changes only the elements that the user or a feed rule changed, with these two automatic fields. A read and a write with no edit keep the same bytes. A write of only file operations keeps both source fields. For item `pubDate`, see [ADR 0371](0371-tracks-audio-files-and-dates.md) items 53 to 62.
48. A save that changes the feed gives the draft both fields from its base. The save comparison ignores both fields. The date rule makes no request and reads no clock at save. Each save path uses the same core function to apply this rule.
49. The core sets the fields once for each feed change. It does this when it makes a write diff for a draft with other XML changes from its base. Each write diff path uses the same core function for these fields. The generator needs no clock or server. The build date follows items 54 to 58. The bytes that reach the host are the approved bytes or the bytes of a diff that a grant covers.
50. A second diff with no other change keeps the fields and the diff ID. The editor's revision stays valid. A retry of a move compares the same bytes.
51. An undo that returns to the base gives the base bytes and a diff with no build date or generator line. A hosted merge ignores both fields for field comparison and takes the hosted file as the base. The next diff applies item 49. See [ADR 0370](0370-changes-from-outside-and-merges.md) items 41 to 45.
52. A changed build date or generator keeps its element position. Put a new element at the end of the channel metadata, before the items, under item 26. When both are new, put `generator` before `lastBuildDate`.
53. One core constant gives `Music Index Studio VERSION`. `VERSION` is the workspace version in `Cargo.toml`, for example `Music Index Studio 0.1.0-rc.32`. A changed feed gets the current text in place of the text of another tool or an earlier Studio version. A feed with no change keeps its source tag.

### Checked Time

54. The checked time is the earliest of the computer clock and the available server times. The servers are the Music Index API and the host of the feed's public address. A server time is its HTTP `Date` plus `Age`. Without `Age`, a cached answer can give an earlier time. The date rule in item 56 prevents a date from going back.
55. One usable server answer is sufficient. With none, the base date stays, or the feed remains without a date. The write continues. Review gives the notice in item 66. An equal date passes Stophammer ADR 0053 section 3.
56. Use the later of the checked time and the readable base date. An unreadable base date counts as absent. A later base date stays and Review names it. Only the index operator can correct the index's stored future date. Studio supplies no repair. The core writes a new date in RFC 2822 with `+0000` through `datetime::format_rfc2822`.
57. If the computer clock is more than 5 minutes ahead of the checked time, Review gives the clock notice in item 66. A clock difference never stops a write. Studio cannot detect a clock error shared by the computer and its available time sources. Studio does not correct the computer clock or give instructions for its correction.
58. Each shell uses `Public` for its time requests. Each request uses `HEAD`, follows no redirect and has a limit of 5 seconds. The workspace lock stays free during requests. Review sends a maximum of two time requests in 10 minutes. These requests tell the Music Index API and the file host that Studio is in use.

    The core keeps each server's difference from the computer clock only in memory for 10 minutes. It stores no permanent copy. A new start requests the time again.

### Each Kind Of Write And Review

59. A rollback that changes the feed gets a new date and generator under items 49 and 54 to 56. The snapshot keeps its own bytes.
60. A new feed and a copy get both fields at the first diff. A copy keeps no build date from its source.
61. A repair and a change set follow the same rule as any other change. Discard of a change set restores each draft from before the change.
62. A move that changes the feed XML gets both fields. The pointer file keeps the date of its draft. A later write on the new host gives the feed a later date than the pointer under the checked-time rules. See [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 68 for the pointer.
63. A granted write applies the date and the generator in step 3. It uses each current time difference. It requests time from a server only when that server has no current difference. Each request has the limit of item 58. A failed request does not stop the write. With no usable time, item 55 applies.

    The grant check ignores both fields. See [ADR 0364](0364-connected-apps-and-grants.md) items 47 and 48 for the scope of the grant.
64. An edit of a read-only feed draft follows the same rules for both fields. A write needs a file host under [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 19 to 22.
65. Review shows both fields in the diff when they change. The field names are "Build date" and "Generator". Neither field has a Review control. Discard removes the changes with the rest of the draft. See [ADR 0369](0369-review-and-write.md) for the field view.
66. The core supplies the build date notice state. The UI shows the notices without a clock calculation.
    - With no server answer, show "The build date does not change." and "Studio could not check the time with a server. A later write sets the date."
    - With a later base date, show "The build date of this feed is in the future." and "An index refuses an earlier date, so Studio keeps this date. The date is:" with the date.
    - If the computer clock is ahead under item 57, show "The clock of this computer is ahead." and "Studio uses the time of a server for the build date."
67. Review names the replaced generator of a different tool under [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 184. The outside check reads the hosted generator and compares Studio versions under [ADR 0370](0370-changes-from-outside-and-merges.md) items 25 and 27 to 29.

## Rejected Options

- A hosted service alone would prevent local use without hosting. A desktop app alone would exclude artists who cannot run it.
- Continuing `../mi-studio` would carry forward its limits on stored credentials and hosting automation.
- Server-rendered Askama pages would require more server requests for interactive editing. A TypeScript stack would differ from other musicindex services.
- Plain DOM code would make interactive state harder to maintain. A framework build would add a build toolchain and dependencies.
- A JavaScript test package or a browser in CI would add dependencies to checks that need only model values. Rust text tests alone cannot check model results.
- Rebuilding XML from a typed model and a list of unknown elements would change source order and format and obscure the diff.
- A fixed channel order would lose the order of the hosted feed. Removing a value only when focus leaves the field would still move an element after a save.
- Path-based edit operations would need more routes and core code. Stable entry IDs would need their own store.
- Editing existing tracks only would prevent the user from adding, removing or moving tracks.
- A manual draft save could lose edits. A limit of 50 snapshots would discard history.
- Trimming only in the editor would give API clients a different value. Trimming only on read would change source bytes on a save.
- Displaying source indentation as text would show XML format as content. Restoring that format around edited text would require a guess.
- One escape form for all values would change characters the user kept. A file-wide form could differ from the value's own form.
- Feed rules in the UI would require each client to copy them. A static test cannot distinguish every feed rule from an edit aid.
- A listing save from sent tags loses the switch action. A route for each cover or explicit edit would add requests.
- An optional date repair would leave old dates on changed feeds. A computer clock alone could make the index refuse later writes.
- Blocking a write on clock difference would stop work. Adding one second to the base date would not give a checked time.
- NTP would add a protocol and a connection some networks block. Replacing a future base date with an earlier time would cause an index refusal.
- Dating each save would require requests during editing. Dating each diff could invalidate an approval with no edit.
- Setting either field during the write could change the approved bytes. Omitting the date on a granted write could hide a live change.
- A generator without the version would hide the Studio release. Adding the site address would lengthen the tag without adding useful information.
- Keeping a different tool's generator would name the wrong writer. Setting the generator at each save would interfere with undo to the base.

## Open Points

- If the collection database becomes too large, a subsequent ADR sets the snapshot retention limit.
- Determine how indexes and apps other than Stophammer handle a build date in the future.
- The orchestrator adds "Generator" to the glossary in `../musicindex/docs/glossary.md`. Musicindex ADR 0087 owns the glossary.
- The visual check at 1100 px used a literal apostrophe in the light theme. The operator checks remain open. Change a title with an apostrophe in an MSP 2.0 feed and in a feed with literal apostrophes. Check that Review marks only the changed words in each feed. See [the operator checks](../runbooks/operator-human-checks.md#older-checks) step B1.

## How This Decision Is Checked

- `crates/core/tests/corpus.rs` compares source bytes after a model round trip, including the DeMu template with comments. `crates/core/src/xml.rs` checks the XML tree, UTF-8 bytes and escape forms. `crates/core/tests/edits.rs` checks text whitespace, CDATA, hosted element positions and the build date position.
- `crates/core/tests/model.rs` checks entry keys, invalid keys and stale revisions. `crates/core/tests/publisher.rs` checks restored links, their positions and source bytes. `crates/core/tests/xml.rs` checks attribute order learned from a later source element.
- `crates/core/tests/pipeline.rs` checks cover forms, date and generator changes, stable revisions and diff IDs, undo, file-only writes, rollback, move retries and granted writes. `crates/core/src/checked_time.rs` checks server time, `Age`, cache expiry and date selection. `crates/core/src/merge.rs` checks that the merge ignores the generator.
- For comparisons of the full bytes of an edited feed, use a fixed clock or exclude the build date from the comparison.
- `crates/core/src/feed/enclosures.rs` checks the types, titles and sources of the lossless enclosure pair.
- `crates/api/src/tests.rs` checks that Studio serves its UI files with the Content Security Policy. It also checks listing responses, WAV alternate enclosure facts and unlocked time requests. `crates/api/src/tests/apps.rs` checks that a granted write requests time with the workspace lock free. Its date assertion checks only for the `lastBuildDate` element. The test also checks that the next granted write sends no new requests.
- `crates/api/ui-tests/feed-rules.test.mjs` checks the forbidden exports. For `alternateEnclosures`, it checks only the pattern `function\s+alternateEnclosures\b`. `cover.test.mjs` checks the cover edit aids and changes during a save. `builddate.test.mjs` and `review.test.mjs` check notice logic and the field names.
- `crates/core/src/outside.rs` checks hosted generator and version detection. `crates/core/src/review.rs` checks the old generator in Review. `crates/api/ui-tests/shell.test.mjs` checks the left panel, outline order and Back behavior.
- For a UI packet, examine each new function that changes the model under item 21. Walk the changed screen and inspect its screenshots under [ADR 0387](0387-process-packages-and-releases.md) item 59. See [ADR 0372](0372-artwork-and-file-fields.md) for hosted media checks.
- Clear and retype a hosted description and check Review for a text-only change. Add a track and check its element order. Remove and restore a publisher link and check for no change on either side.
- Show "Description" starting with "testing" in the dark theme, light theme and at 390 px. Edit the cover of a DeMu feed, a feed with only `itunes:image` and one with both tags. Check the written cover form.
- Hide and show a feed and inspect "Hide from apps" and "Advanced". Import a WAV file and check both alternate enclosures in the track.
- Task 078 records that Review marked only `Hip-Hop ` in the changed title. The two operator checks are in Open Points.
- Check Review at 1280 px and at 390 px with touch for "Build date" and its three notices. Check "Generator" at 1280 px.
- On a real file host, check the generator text, the index build date after a write and the index result after a rollback. Set the computer clock ahead and check the published date and the next indexed write. The [build date check](../reviews/2026-11-05-rc17-human-test-findings.md) and [generator check](../reviews/2026-11-26-human-check-walk.md#task-257-the-human-check-passes) record passes.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0001 | 1: 1, 2. 2: 1. 3: 5. 4: 5. Consequences and invariants: 1 to 3. |
| ADR 0002 | 1: 3. 2: 4. 3: 4. 4: 1. 5: 2. 6: 6, 7. Consequences and invariants: 4, 6, 13. |
| ADR 0012 | 1: 23. 2: 23. 3: 25, 26, 27, 28, 29, 47. 4: 25. 5: 24. Consequences and invariant: 13, 25, 47. |
| ADR 0016 | 1: 6. 2: 7. 3: 8. 4: 9. Scope: 6, 8. Consequences and invariant: 6, 7, 9. |
| ADR 0022 | 1: 4, 37. 2: 4, 38. 3: 38. 4: 39. 5: 40. 6: 41. 7: 42. 8: 43. 9: 44. 10: 45. Consequences and invariants: 25, 37, 38, 40, 43 to 46. |
| ADR 0031 | 1: 28. 2: 28. 3: 26, 28. 4: 27. 5: 26, 27. 6: 28. 7: 29. Consequences and invariant: 26 to 29. |
| ADR 0042 | 1: 10. 2: 11. 3: 12. 4: 8. Consequences and invariants: 6, 10, 12. |
| ADR 0061 | 1: 32. 2: 32. 3: 33. 4: 33. 5: 33. 6: 32, 33. Consequences and invariants: 32, 33. |
| ADR 0065 | 1: 13. 2: 14. 3: 13, 25, 47. 4: 15. 5: 4, 16. 6: 15, 17, 22. 7: 4, 18. 8: 16, 22. 9: 19, 22. 10: 20, 22. 11: 21. 12: 22. 13: 14. 14: 13. Consequences and invariants: 13, 15, 17, 18, 21. |
| ADR 0115 | 1: 34. 2: 35. 3: 35. 4: 36. 5: 36. Consequences: 25, 33 to 36. |
| ADR 0127 | 1: 47. 2: 47. 3: 48. 4: 49, 50. 5: 40, 50. 6: 51. 7: 54. 8: 55, 66. 9: 56. 10: 56. 11: 56, 66. 12: 57, 66. 13: 58. 14: 56. 15: 52. 16: 48, 49. 17: 59. 18: 60. 19: 61. 20: 62. 21: 63. 22: 64. 23: 65, 66. 24: 65. Consequences and invariants: 40, 43, 47, 49, 50, 55 to 58. |
| ADR 0265 | 1: 47. 2: 53. 3: 53. 4: 47, 53. 5: 48. 6: 49. 7: 49. 8: 40, 50. 9: 51. 10: 52. 11: 59, 60, 61, 62, 63, 64. 12: 65, 67. 13: 51. Consequences and invariants: 47, 49, 53. Changed non-goal: 67. |
