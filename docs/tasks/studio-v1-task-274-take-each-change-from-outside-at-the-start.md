# Studio v1 Task 274: Take Each Change From Outside At The Start

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: the operator report of 2026-12-02. The write of a publisher feed stopped at the end because a different Studio wrote that feed before.
Decisions: [ADR 0288](../adr/0288-studio-takes-each-change-from-outside-at-the-start.md). It changes [ADR 0007](../adr/0007-draft-diff-write-and-announce.md) item 6, [ADR 0129](../adr/0129-a-draft-takes-a-change-of-the-hosted-file.md) item 2 and [ADR 0269](../archive/adr/0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) items 5, 6 and 13 to 17.

Status: done. Packet 274a is in 7e312ad. Packet 274b is in the next commit. The screenshot walk of the main session proved each visual criterion. The human check passed on 2026-12-03.

Corrections of the main session in packet 274b: the start rule is in the model function `startsNow`, and the hook calls it. The notice names the kinds of ADR 0274. The event `OUTSIDE_TAKE` replaces a view with an editor page that does not exist. An open merge turns **Write** off (item 12).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Read of a hosted feed | reuse | crates/core/src/pipeline.rs | `refresh` reads the file, records the state and the outside record, and moves a draft with no edits (`move_unedited_draft`). |
| Read of a feed with no file host | reuse | crates/core/src/pipeline.rs | `refresh_public` for the case `taken` of a feed with no connector. |
| Draft edit test | reuse | crates/core/src/pipeline.rs | `draft_edited` gives the case of ADR 0007 item 6. |
| Merge of the hosted file | extend | crates/core/src/pipeline.rs | `merge_inputs`, `merged`, `merge_plan` and `merge_draft`. The start step uses the same merge with no choice. Do not copy the merge code. |
| Start step | new | crates/core/src/pipeline.rs | Searched crates/core/src (pipeline.rs, outside.rs, merge.rs) and ~/build/musicindex-lib: no function selects between a read and a merge. Put it adjacent to `merge_draft`. |
| Refresh route | extend | crates/api/src/routes.rs | `refresh_feed` has the vault test and the connector setup. The new route does the same setup. |
| Merge routes | reuse | crates/api/src/routes.rs | `get_draft_merge` and `post_draft_merge` for a feed that waits for a choice. |
| Router | extend | crates/api/src/lib.rs | Add `POST /feeds/{id}/outside/take` adjacent to `/feeds/{id}/outside/keep`. |
| Outside check store | extend | crates/api/ui/app.js | `useOutsideChecks` runs the check after the list loads. Add the start step there. |
| Overview banner | extend | crates/api/ui/app.js | `OverviewPage` shows the banner of `outsideBanner`, with `takeAll` and the list sheet. |
| Outside words | extend | crates/api/ui/outsidecheck.js | `outsideBanner`, `feedsToTakeAll` and `outsideNotice`. |
| Review merge | extend | crates/api/ui/editor.js | `ReviewSheet` has `mergeRequest`, `startMerge` and `applyMerge`. |
| Unlock event | reuse | crates/api/ui/app.js | `UNLOCKED` fires after each unlock of the vault. |
| Outside model tests | extend | crates/api/ui-tests/outsidecheck.test.mjs | The tests of the banner and of `feedsToTakeAll`. |
| Core merge tests | extend | crates/core/tests/pipeline.rs | The tests of `merge_plan` and `merge_draft` build a draft and a changed hosted file. |

## Packet 274a: The Core And The API

Read ADR 0288 first. Each item number below is an item of ADR 0288.

1. `pipeline.rs`: add `pub fn take_outside_change(collection: &mut Collection, connector: &dyn Connector, id: FeedId) -> Result<OutsideTake, PipelineError>`. `OutsideTake` is a public enum with `Taken`, `Merged`, `Choose` and `Same`, serialized in snake case. The steps:
   - Read the hosted file through the connector. When its version is the last version of the feed, and the draft is absent or has that base version, give `Same`.
   - With no draft, or a draft with no edits (`draft_edited` is false): call `refresh` and give `Taken` (item 2).
   - With a draft with edits: make the plan of `merged` with no choices. With a field in `plan.conflicts`, change nothing and give `Choose` (item 4). Do not record the read: the check must still give "changed", so that the notice of ADR 0269 item 6 shows.
   - With no conflict: apply the merge as `merge_draft` does, with the version of the read and no choices. Then call `refresh`, so that the collection records the state and the outside record. Give `Merged` (item 3).
   - Use the existing functions. If `merge_draft` needs a small change so that the start step can call it, change it. Do not copy its body.
2. Add `pub fn take_outside_change_public(collection: &mut Collection, web: &Web, id: FeedId)` for a feed with no connector. With a draft with edits, change nothing and give `Same` (item 5). Else call `refresh_public` and give `Taken`, or `Same` when the version did not change.
3. `routes.rs`: add `take_outside_change` for `POST /feeds/{id}/outside/take`. Do the setup of `refresh_feed`: the connector, the vault test (`vault_locked` for a file host with a secret and a locked vault, item 8), `give_linked_feed_folder` and `record_remote_files` after a read. The answer is `{"result": "taken" | "merged" | "choose" | "same"}`.
4. `lib.rs`: register the route adjacent to `/feeds/{id}/outside/keep`.
5. Tests, in `crates/core/tests/pipeline.rs` and the API tests:
   - The four core tests and the API test of the section "How This Decision Is Checked" of ADR 0288.
   - A core test: a draft with a feed move and no XML edit, and a changed hosted file, gives `merged`, and the feed move stays (ADR 0129 item 7).
   - Each failure message names ADR 0288 with its item and the fix.

## Packet 274b: The UI

Start only after the main session commits packet 274a.

1. `app.js`, `useOutsideChecks`: after the first check of a feed in this page load gives the state "changed", call `POST /feeds/{id}/outside/take` once for that feed (items 1 and 6). Use `eachLimited` with `OUTSIDE_LIMIT`. Keep the answers in the store as `takes` (feed ID to result). After `taken` or `merged`, check the feed again (`OUTSIDE_RECHECK`). A later check in the same page load calls no start step (item 13).
2. A call that gives `vault_locked` marks the feed as waiting. On the event `UNLOCKED`, call the start step again for each waiting feed, once (item 8).
3. After a `merged` answer, the draft of the feed changed. Load the feed list again (`onListChanged` or the load of the list in the shell), so that the pencil and the draft state are correct.
4. `outsidecheck.js`: replace `outsideBanner` and `feedsToTakeAll` with a model function `startNotice(feeds, takes)`. It gives null, or the notice of item 9: the count text of the taken and merged feeds, the count text of the feeds with `choose`, and the feeds for the list. Use the plural words of the existing banner. Delete the banner code that no entry point reaches (ADR 0269 items 13 to 15), and its tests.
5. `app.js`, `OverviewPage`: show the notice of `startNotice` in place of the banner. Keep **Show the List** and its sheet (item 10). Remove **Take All New Files**. A row of a feed with `choose` opens that feed with Review and its merge (step 6).
6. `editor.js`, `ReviewSheet`: start the merge when Review opens in two cases (item 12). The store gives `choose` for the feed, or the outside check gives "changed" with `draft_edited` true. The rows of the merge show before the diff, and **Write** is off until `applyMerge` succeeds.
7. `editor.js`, `write`: after a write of the release that gives `conflict`, call `startMerge` at once (item 14).
   - A page write can give `conflict`. Then the notice of the page failure gets the button **Open {page title}**. It opens that page with its Review. Step 6 then starts its merge. If this needs more than the existing navigation (`go`), stop and report.
8. `outsidecheck.js`, `outsideNotice`: no change of the buttons. The notice of ADR 0269 item 6 still shows for a feed that waits for a choice (item 11).
9. Tests in `outsidecheck.test.mjs`: the two texts of item 9, no notice with no change, and the plural words. A test of the rule of step 1 and step 2, as a function of the model with no Preact: which feeds get a start step, from the results, the earlier takes and the waiting set. Each failure message names ADR 0288 with its item and the fix.

Constraints:

- No feed rule in the UI (ADR 0065). The core selects the case and does the merge. The UI selects words and calls routes only.
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each function works from the keyboard.
- The notice uses the existing notice style of the Overview banner. Its tone is Warning only for the feeds with `choose`. The taken and merged count uses the info tone.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

Mechanical acceptance criteria:

- Packet 274a: `cargo test -p studio-core --test pipeline` and `cargo test -p studio-api` pass, with the new tests of ADR 0288.
- Packet 274b: `tools/node --test crates/api/ui-tests/` passes, with the new tests of `outsidecheck.test.mjs`.
- `tools/gate.sh` passes after each packet.

Visual acceptance criteria (main session, screenshots at 1280 px and 390 px, Light and Dark, and `$edges()`):

- Overview after a start with one taken feed and one merged feed: the info notice "Studio took 2 newer files from outside Studio. Your edits stay."
- Overview after a start with one feed with `choose`: the Warning notice, and **Show the List** opens the list.
- Review of the feed with `choose`: the merge rows show first, and **Write** is off.

Human acceptance criteria:

- The human check of ADR 0288: write a publisher feed from the hosted Studio, then start the desktop Studio and add a playlist. Review writes the playlist and the publisher feed with no refusal.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. At the start, Overview said "Studio took 2 newer files from outside Studio. Your edits stay." **Show the List** named "HeyCitizen's Test Album" and the artist page "HeyCitizen", which the hosted Studio wrote. The release page showed no notice "Changed outside Studio" and "No changes". The operator then wrote one change of the page "HeyCitizen" from the desktop Studio, with no refusal. The check used a write of the page, not a new playlist below it. Findings 63 and 64 of the [UI findings](../reviews/2026-11-23-ui-findings.md) record the text of the notice and the missing list of changes.
