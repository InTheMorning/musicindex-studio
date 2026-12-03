# Studio v1 Task 268: People Proposals And The Changed Field Mark

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0280](../adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md). Shared rules: musicindex ADR 0105 R-CHANGED-1 to R-CHANGED-3.
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 27, 28, 34 and 39.

Status: 268a to 268d are done. The human check passed on 2026-12-03. Do the packets in this sequence: 268a, 268b, 268c, 268d. Each packet starts after the main session commits the packet before it.

- 268a: two runs of gpt-6-luna did not complete the packet. A sonnet subagent completed it. The main session changed `proposals` of the draft answer to a list for each person.
- 268b: gpt-6-luna at high effort did the packet. The main session corrected the scope of the proposals in `refreshReviewDiff`, removed a second load of the draft and put back a comment. The walk of 2026-11-30 (`.studio-dev/journeys/runs/t268b`) showed the same draft revision before and during Review. It also showed the panel "From People" in the two themes at 1280 px and 390 px.
- 268c: gpt-6-luna at high effort did the packet. The main session corrected these points. The run read the `proposals` of the draft answer as one list, but it is a list of persons. Thus the editor got an error for each draft with a proposal. The address proposal now shows as grey text in the empty field, with **Use** below it. The key proposal has its own row with **Use**. The summary tests now use the shape of the draft answer. The walks of 2026-11-30 (`.studio-dev/journeys/runs/t268c` and `t268c2`) gave these counts of keys: 0 at the start, 21 after **Use All**, 0 after Undo and 21 after Redo. After **Use**, the count was 1, and it stayed 1 after an open and a close of Review. Undo then gave 0 keys and the revision of the start. The screenshots show the panel, a closed and an open credit, and an address proposal. They are in the two themes at 1280 px and 390 px.
- 268d: gpt-6-luna did the packet. The main session corrected these points. `Field` puts its `rootProps` after the class `field`, so a marked `TextField` lost the class `field`. A closed track with only a removed credit had no pencil, so `isChangedEntry` now also reads `new_entries` and `removed_from` below the entry. The ellipsis of a long track title hid the pencil at 390 px, so the pencil is now a part of the row, after the title. The walk of 2026-11-30 (`.studio-dev/journeys/runs/t268d`) showed the mark on a changed title, on a changed credit (open and closed), on a closed track with a changed credit and on a closed track with a removed credit. It also showed the pencil in the heading "Credits" after the last credit of a track was removed, and the teal pencil on the Catalog row. The screenshots are in the two themes at 1280 px and 390 px. `$edges()` was empty, and the fit check at 390 px and 761 px gave no finding.
- After 268d: gpt-6-luna added the mark to the release alias, Nostr, artwork, Explicit, the alternate files, the duration, the lyrics type and captions, the date, the disc and the Settings page. The main session removed a prop that no control used, added the pencil to the closed fold "Identity", and moved the edge from the field body to the control, because the edge went around the hint text. A checkbox shows only the pencil. The walk of 2026-11-30 (`.studio-dev/journeys/runs/t268e`) showed the mark on Explicit of the release and of a track, and on Keywords, in the two themes.
- Known limit: these fields have no mark. The menus Artist, Label and Publisher come from links to other feeds, and no one field path holds them. "Hide from apps" changes two places in the feed. The OP3 switch is a computed value. The track payments are in `values.js`. The menu Kind is not in the feed file.
- Known limit of 268a: `match_entries` pairs two entries only in a block of equal length, as Review does now. Thus a changed credit and a removed credit in one list do not give a changed field. They give a new entry and a removed entry. A credit that moves gives a new entry and a removed entry.
- Review: gpt-6-astra on 2026-11-29 found 12 gaps in the first text. This text corrects each one.
- Technical choice (main session): the proposals stay in `change_set.rs`, where the fill of task 267c is. The module `people` writes no feed (ADR 0278 item 1). The selection rules of `fill_credit` and `fill_publisher` move into functions that read a model and change nothing.
- Technical choice (main session): packet 268a only adds. Packet 268b removes the fill from the core, the API and the UI in one change. Thus no commit has a UI that calls a removed route.
- Technical choice (main session): the draft answer of `draft_json` gives `proposals` and `changed_places` for its revision. The editor thus gets the two lists with no second request. This occurs after each save, Undo, Redo, Discard, merge and Write (ADR 0280 items 11 and 14).
- Technical choice (main session): a place is a path in the form of `bad_addresses` (`crates/core/src/feed/links.rs`). Examples are `persons/0/href`, `items/3/persons/1/npub` and `live_items/0/item/persons/0/href`. `Entry<T>` flattens its value, so a path has no `/value/`. The index is the index in the model that the save sent.
- Technical choice (main session): the editor changes each indexed path of an answer into a path of `_cid` values, with the model that the save sent. A later local edit, such as a move of a credit, then cannot put a mark or a proposal on the wrong entry.
- Technical choice (main session): in the editor, one generic function of a model module applies the `path` and the `value` of each proposal. The function knows no feed rule. It sets a value at a path, or it adds an entry at the end of a list for a path that ends in `/-`.
- Technical choice (main session): a proposal of the kind `alternate` (an `atom:link` with `rel="alternate"`) has no field in the editor. It shows only in the count of the panel "From People", and **Use All** adds it.
- Operator choice not needed: ADR 0280 item 8 is about People values. The diff route still sets `generator` and `lastBuildDate` (ADR 0127 item 4, ADR 0265 item 6). ADR 0280 item 8 now names this, and its check compares the draft without these two elements.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| People values for an empty place | extend | crates/core/src/change_set.rs | `fill_credit`, `fill_publisher`, `is_person_credit` and `credit_lists` give the selection. Split the selection from the change of the model (268a). |
| Draft change | reuse | crates/core/src/pipeline.rs | `edit_draft` changes each draft for **Use All** in Review (268a). |
| Field comparison | extend | crates/core/src/review.rs | `match_entries`, `walk_field` and `walk_pair` compare the base model and the draft model. Extend them to carry the full draft path (268a). |
| Draft source | reuse | crates/core/src/collection.rs | `DraftRow` keeps `base_xml`, the source of the draft (ADR 0280 item 12). |
| Address paths | reuse | crates/core/src/feed/links.rs | The path form of `bad_addresses` is the path form of a place (268a). |
| Draft answer | extend | crates/api/src/routes.rs | `draft_json` gets `proposals` and `changed_places` (268a). |
| API router | extend | crates/api/src/lib.rs | Two new routes (268a). The two fill routes go away (268b). |
| People routes | extend | crates/api/src/people.rs | Handlers for the proposals and for **Use All** (268a). `review_fill` and `review_leave_out` go away (268b). |
| Review panels | extend | crates/api/ui/peoplepages.js | `ReviewPanels` shows the panel "From People" in place of "Added from People" (268b). |
| Panel views | extend | crates/api/ui/feedcheck.js | `addedFromPeopleView` becomes the view of the panel "From People". `mergeAddedAnswer` goes away (268b). |
| Review sheets | extend | crates/api/ui/editor.js | `ReviewSheet`, `refreshReviewDiff`, `DiffView`, `FieldView` and `FieldRow` lose the fill and the mark (268b). |
| Change set review | extend | crates/api/ui/app.js | `ChangeSetPage` loses the fill and gets the panel "From People" (268b). |
| Review rows | extend | crates/api/ui/review.js | `fieldRows` loses `added`. `ADDED_FROM_PEOPLE`, `addedFromPeople`, `isAddedChange`, `FILLED_KEYS` and `linePlaces` go away when nothing else uses them (268b). |
| Draft model | extend | crates/api/ui/draft.js | `useDraft` keeps `proposals` and `changed_places` of each answer, and `load` keeps the history on a Review read. A new export clears the history of a list of feeds (268b, 268c). |
| Entry identities | reuse | crates/api/ui/draft.js | `withCids` gives a `_cid` to an entry that **Use** adds (268c). |
| Undo history | reuse | crates/api/ui/undohistory.js | `record` with the field `null` starts a step (268c). |
| Credit entries | extend | crates/api/ui/editor.js | `Persons`, `TextField`, `NostrRow` and `EntryRow` show a proposal, **Use** and the mark of a change (268c, 268d). |
| Track and live summaries | extend | crates/api/ui/editor.js | The track buttons of `AlbumPage` and the summaries of `LiveShowsPage` name "From People" and show the pencil (268c, 268d). |
| State marks | extend | crates/api/ui/app.js | `StateMark`, `NOT_SAVED_MARK` and `PageTabs` use the tone `changed` (268d). |
| Catalog mark | extend | crates/api/ui/outsidecheck.js | `STATE_MARKS.pending` uses the tone `changed` (268d). |
| Shared tokens | reuse | crates/api/ui/assets/tokens.json | A copy of `../musicindex-assets/tokens/tokens.json` at `1fd7245` (268d, musicindex ADR 0032 R-DOT-2). |
| Token check | extend | crates/api/ui-tests/type-dot.test.mjs | It compares the three `changed` values of `styles.css` with `tokens.json` (268d). |

## Constraints (each packet)

- No feed rule in the UI (ADR 0065). The core selects each proposal, its place and its value, and each changed place. The UI shows the result and sends the selections of the user.
- No write without a reviewed diff (ADR 0007). **Use** and **Use All** change only drafts.
- The module `people` writes no feed (ADR 0278 item 1).
- Do not make a changed copy of a function. Extend it.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites the item of ADR 0280.
- A test message names the owner and the fix, for example: `ADR 0280 item 8: an open of Review changes no People value. Remove the fill call from ReviewSheet.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy.
- Delete each test that asserts a rule that ADR 0280 removes, in the same packet. Change each test that the new rule changes. Report each test that you deleted or changed, and why.
- Run `timeout 1500 tools/gate.sh` at the end of the packet. It must pass.
- Do not commit. Leave the change in the working tree and report it.

## Packet 268a: The Core And The API, Added (ADR 0280 Items 1, 4, 6, 9, 11 And 14)

This packet only adds. The fill of task 267c and its routes stay until packet 268b.

1. In `change_set.rs`, write `proposals(collection, feeds) -> Result<Vec<PersonProposals>, PipelineError>`. It reads each draft and changes none. Move the selection of `fill_credit` and `fill_publisher` into functions that take `&Feed` and give the proposals. `fill_drafts` uses these functions until packet 268b removes it. The rules of ADR 0279 items 5 to 8, 10 and 12 stay as they are now. Include the credits of each live item.
2. `PersonProposals` has `person_id`, `name` and a list of `Proposal`. Each `Proposal` has `feed_id`, `kind` (`npub`, `href`, `link` or `alternate`), `credit_name` (for `npub` and `href`), `path` and `value`.
    - For `npub`, `href` and `link`, `value` is a string.
    - For `alternate`, `path` is `atom_links/-` and `value` is the object of a new `AtomLink`, for example `{"href": "https://example.org", "rel": "alternate"}`, with no `key`. The core makes this object from `AtomLink`, so its JSON has the same keys as an entry of `Feed.atom_links`.
3. Write `use_proposals(collection, person_id, feeds) -> Result<Vec<FeedId>, PipelineError>`. It calculates the proposals of that person again, applies each one through `pipeline::edit_draft` and gives the changed feeds. A place that has a value now is not changed.
4. Add `POST /api/v1/people/proposals` with `{ "feed_ids": [...] }`. The answer is `{ "people": [PersonProposals] }`. Add `POST /api/v1/people/{id}/proposals/use` with `{ "feed_ids": [...] }`. The answer is `{ "feeds": [ids] }`. Register the routes in `crates/api/src/lib.rs`. The two routes need no vault, as `review-fill` does.
5. In `review.rs`, write `changed_places(base, draft) -> ChangedPlaces`. `ChangedPlaces` has three lists of paths:
    - `fields`: each changed value, as a leaf path. An optional object that one side has and the other has not gives a path for each field of the object, for example `license: null` to `{identifier, url}` gives `license/identifier` and `license/url`.
    - `new_entries`: each entry that the base has not, for example `persons/2` or `items/4`.
    - `removed_from`: each list that lost an entry, for example `persons` or `items/1/persons`. An empty list also gets its path.
6. Extend `match_entries`, `walk_field` and `walk_pair` with an argument that carries the full draft path through each list level, in the form of item 5 of the technical choices. The current `FieldChange` paths of Review do not change. Leave out the fields that `walk_field` skips now, such as `generator` and `lastBuildDate`.
7. `draft_json` gives `proposals`, a list of `PersonProposals` of item 2 for this feed, and `changed_places`. A feed with no hosted file gives empty `changed_places` (ADR 0280 item 12). The base is `DraftRow.base_xml`, not a newer file that the check for a change from outside found.

Mechanical acceptance criteria (268a):

- A core test: the proposals of a feed give the empty key and the empty website of each credit of a person, also of a track and of a live item. They also give each website of ADR 0279 item 10 for a publisher feed. The bytes of the draft do not change (items 1 and 11).
- A core test: an `alternate` proposal serialized to JSON and added to `atom_links` of the model JSON deserializes into a `Feed` with that `AtomLink`.
- A core test: `use_proposals` puts each proposal of one person into the drafts of its scope, and no other draft. A second call of `proposals` gives no proposal for that person (items 4 and 6).
- A core test: a removed website gives a proposal, and the draft stays empty at that place (item 9).
- A core test of `changed_places`: it names a changed title, a changed credit website of a track, a new credit, a list with a removed credit, an empty list that lost its last credit and the two fields of a new `license`. It names no other field. After the draft goes back to its source, the three lists are empty (item 14).
- An API test: the draft answer gives `proposals` and `changed_places`. `POST /api/v1/people/proposals` keeps the bytes and the revision of each draft.

## Packet 268b: Review Stops The Fill (ADR 0280 Items 3, 4, 6, 7, 8 And 10)

1. Remove `fill_drafts`, `leave_out`, `remove_credit_fill`, `Filled` and `FilledPerson` from `change_set.rs`. Remove the routes `POST /api/v1/people/review-fill` and `POST /api/v1/people/review-fill/leave-out` from `lib.rs`, and their handlers from `crates/api/src/people.rs`.
2. `ReviewSheet` in `editor.js` and `ChangeSetPage` in `app.js` do not call a fill. Remove `fillPeople`, `leaveOutPeople` and the ref `leftOut`. Remove the fill from `refreshReviewDiff`, `setHost`, the effect of the linked feeds, `again` and `readAgain`.
3. An open of Review and a new read of a diff keep the Undo history of the editor. `refreshReviewDiff` calls `draft.load(true)`, or it reads the diff with no load of the draft. Thus **Use**, then Review, then close, then Undo gives the model before **Use** (ADR 0280 item 5).
4. Remove the panel "Added from People", the button **Leave Them Out** and the line "Added from People" of the two views. Remove `addedValues` from `DiffView` and `FieldView`, `added` from `fieldRows` and `FieldRow`, and `mergeAddedAnswer`. Remove `ADDED_FROM_PEOPLE`, `addedFromPeople`, `isAddedChange`, `FILLED_KEYS` and `linePlaces` when nothing else uses them. The class `line-note` stays for the note "Local time".
5. Review loads `POST /api/v1/people/proposals` for the feeds of its scope, with the People findings. These are the feeds that it writes, also the linked feeds of `diff.also_write` and the feeds of a change set.
6. `ReviewPanels` shows the panel "From People" when a feed of the scope has proposals. A view function in `feedcheck.js` gives one summary line for each person: the name and the count of each kind, for example "DuhLaurien: 2 websites" or "HeyCitizen: 1 key, 2 websites". A key is `npub`, and a website is `href`, `link` or `alternate`. Each line has the button **Use All**. The panel has no open entry (ADR 0280 item 3).
7. **Use All** calls `POST /api/v1/people/{id}/proposals/use` with the feeds of the scope. Add an export of `draft.js`, for example `clearHistories(feedIds)`, that clears the Undo history of each changed feed (ADR 0227 item 10). Then Review reloads the draft of the editor, reads each diff again and loads the proposals again.
8. The panel of ADR 0245 items 10 to 13 stays as it is (ADR 0280 item 10).

Mechanical acceptance criteria (268b):

- An API test: `GET /api/v1/feeds/{id}/diff` two times gives the same draft bytes after the first read. Each read changes no People value (ADR 0280 item 8). The first read can set `generator` and `lastBuildDate` (ADR 0127 item 4, ADR 0265 item 6).
- A core or API test: the routes of the fill are gone, and no code calls `fill_drafts` or `leave_out`.
- A Node test of the review model: the rows have no mark "Added from People" (item 7).
- Node tests of the panel view: the title "From People", the summary line of a person with one key and two websites, and the button label **Use All**.
- A Node test of `clearHistories`: after the call, the history of each named feed has no Undo step, and the history of another feed stays.
- The Node tests of the fill panel and of `linePlaces` are deleted. The test of ADR 0228 items 14 to 16 in `review.test.mjs` does not search for `addedValues`.

## Packet 268c: Proposals In The Editor (ADR 0280 Items 2, 3, 4 And 5)

1. `useDraft` in `draft.js` keeps `proposals` of each draft answer, with each path changed into a path of `_cid` values (technical choices).
2. Write a model function in a model module (ADR 0042), for example `applyProposals(model, proposals)`. It sets each `value` at its `path`, or adds it at the end of the list for a path that ends in `/-`. An added entry gets a `_cid` through `withCids`. The function changes no other field and keeps each other `_cid`. It knows no feed rule.
3. A credit field with a proposal shows the value as a hint in the muted color, with the button **Use**. The fields are "Information address" (`href`) and the Nostr row (`npub`) in `Persons`, and "Website" (`link`) of a publisher page. The value is not in the draft (item 2).
4. The summary line of a credit with a proposal names "From People". A summary that holds that credit also names "From People": the track button of `AlbumPage` and the summary of a live item in `LiveShowsPage`. Thus the user sees the proposal with each entry closed (item 2, ADR 0028).
5. A page with proposals shows the panel "From People" below its header, with the view function of packet 268b. **Use All** in the editor applies each proposal of that person in the feed of the page (item 4). Find the place below the header from `crates/api/ui/pages.js` (ADR 0277 items 61 to 70). Do not add a section with a new tier.
6. **Use** and **Use All** call `update(applyProposals(model, selected), null)`. This is one Undo step, and Undo puts back the earlier model exactly, also an absent attribute (item 5).
7. Update `docs/user-guide/people.md` and `docs/user-guide/review-and-write.md`: Studio proposes the key and the website of a person, and the user selects **Use** or **Use All**.

Mechanical acceptance criteria (268c):

- Node tests of `applyProposals`: a set at `persons/0/href`, a set at `items/1/persons/0/npub`, a set at `live_items/0/item/persons/0/href` and an add at `atom_links/-`. The added entry has a new `_cid`. The other fields and each other `_cid` do not change.
- A Node test: the change of an indexed path into a `_cid` path uses the sent model. After a move of the credit in the local model, the proposal stays on its credit.
- A Node test with `makeHistory`: one `record` with the field `null` for the model of `applyProposals`, then one Undo, gives the earlier model with the absent attribute (item 5).
- A Node test: the summary of a credit, of a track and of a live item with a proposal names "From People".

## Packet 268d: The Changed Field Mark (ADR 0280 Items 12, 13 And 15)

1. Copy `../musicindex-assets/tokens/tokens.json` at `1fd7245` to `crates/api/ui/assets/tokens.json`. Add `--changed`, `--changed-tint` and `--changed-edge` to the dark and the light blocks of `styles.css` with its values (musicindex ADR 0105 R-CHANGED-3).
2. `useDraft` keeps `changed_places` of each draft answer, with each path changed into a path of `_cid` values (technical choices).
3. A field of the editor whose path is in `changed_places.fields` shows the pencil after its label, with the accessible name "Not saved". It also shows the tint and the edge of R-CHANGED-2. The focus ring stays on top of the edge. Give the set of changed paths to the fields through one context, and give each field component its path. A `TextField` with `address` uses that path.
4. A summary line shows the pencil when its entry is in `new_entries` or when a field of the closed entry is in `fields` (item 13). The summary lines are `EntryRow`, the track buttons of `AlbumPage` and the summaries of `LiveShowsPage`.
5. A list in `removed_from` shows the pencil in the heading of its section, also when the list is now empty. Examples are the section "Credits" of a release, the credits of a track and the track list (item 13).
6. The tone `changed` replaces `accent` for these marks: `NOT_SAVED_MARK` and the pencil of `PageTabs` in `app.js` (ADR 0277 item 80), and `STATE_MARKS.pending` in `outsidecheck.js` (ADR 0259 item 15). Add `.state-mark.changed .icon { color: var(--changed); }`. The class `.pending` of the page of a person and of Settings uses the tint and the edge of R-CHANGED-2, not `--accent`.
7. The marks change after each edit, Undo, Redo, Discard, merge and Write, from the next draft answer (item 14).

Mechanical acceptance criteria (268d):

- A Node test: `styles.css` has the values of `changed`, `changed-tint` and `changed-edge` of `tokens.json` in each theme. Extend `type-dot.test.mjs`.
- A Node test of the mark model: a path in `fields` marks its field. An entry in `new_entries` and a closed entry with a changed field mark their summary lines. A list in `removed_from` marks its section heading, also when it is empty.
- A Node test: after a move of a credit in the local model, the mark stays on the changed credit (the `_cid` paths).
- A Node test: `NOT_SAVED_MARK` and `STATE_MARKS.pending` have the tone `changed`.

## Visual Acceptance Criteria (main session, by screenshots at 1280 px and 390 px, in the two themes)

- 268b: Review with the panel "From People" and **Use All**, before and after the select. Review shows no line "Added from People".
- 268b, walk check: the revision of `GET /api/v1/feeds/{id}/draft` before an open of Review, and after a close, is the same, and the People values of the draft do not change.
- 268c: a credit with a proposal, closed and open, with **Use**, and the summary of its track (item 2). The panel "From People" with **Use All** on a release page, before and after the select (items 3 and 4).
- 268c, walk check: **Use All**, then Undo, then Redo in the editor. Then **Use**, then an open and a close of Review, then Undo gives the model before **Use**.
- 268d: a changed title and a changed credit with the mark of item 12, a closed track with a changed credit, a release with its last credit removed, and a Catalog row with the teal pencil (item 15). `$edges()` of `tools/drive-ui.mjs` is empty, and the fit check at 390 px and 761 px gives no finding.

## Human Acceptance Criteria

- The operator adds a website to a person and opens a release of that person. The operator sees the proposal in the credits, selects **Use All**, and sees the changed fields marked before Review.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. The credit "MaryKateUltra · Vocalist" of track 4 of "The Heycitizen Experience" already had the website of the person. Thus the operator cleared the field in the draft, with no write (ADR 0280 item 9). The field stayed empty with the change mark, and the website showed as a proposal with **Use**. After **Use**, the field had the website again. Then the operator discarded the draft. The check used **Use**, not **Use All**. Findings 74 to 77 of the [UI findings](../reviews/2026-11-23-ui-findings.md) record what the operator saw on the way.
