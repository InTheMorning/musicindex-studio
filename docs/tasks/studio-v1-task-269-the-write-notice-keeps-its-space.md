# Studio v1 Task 269: The Write Notice Keeps Its Space

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), finding 29, with its operator choice of 2026-11-30.
Decisions: [ADR 0228](../adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) item 10 (the notice does not change its height) and the notice of the last write of ADR 0175 item 1.

Status: done. One packet. The human check passed on 2026-12-03.

## The Defect

The page of a feed shows the notice of the last write ("You wrote this feed at …" or "Music Index has not read your write of … yet.") only after the answer of `GET /feeds/{id}/outside?index=true`. That request reads the public feed file and asks Music Index. The answer comes 1 second or more after the page. Then the content below the notice moves down.

Operator choice (2026-11-30): the page keeps the space of the notice while it waits for Music Index. The space shows a short text and a wait animation that tell why the notice comes later.

## Technical Choices (main session)

- The page must know about the write before the slow answer. The route gets a local form: `GET /feeds/{id}/outside?local=true` gives only `{"last_write": …}` from the collection. It does no network request and takes no lock for the network.
- Most old writes are already in Music Index. If the space showed for each of them, the page would show the space and then close it, and the content would move again. Thus the core keeps the time when the outside check first found that Music Index has the write. The column `index_read_at` of `feed_writes` holds it. A new write sets it to null.
- The space shows only when all these conditions are true:
  - The local answer has a last write with a podping, and its `index_read_at` is null.
  - The user did not dismiss that write on this page.
  - The full answer has not come.
- When the full answer comes, the notice takes the place of the space. The notice has at least the height of the space, with the measure of ADR 0228 item 10 (`writeHeight`). When Music Index has the write and the page showed no notice before, the space closes. This is the one case that moves the content, and it occurs one time for each write.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Last write of a feed | extend | crates/core/src/outside.rs | `last_write` and `LastWrite` give the write and its podpings. Add the stored index state. |
| Write table | extend | crates/core/src/collection.rs | `feed_writes`, `feed_write` and the upsert of the write. Add a migration with `index_read_at`. |
| Outside route | extend | crates/api/src/routes.rs | `outside_check` and `OutsideQuery`. Add `local` and store the first `index_read == Some(true)`. |
| Write notice model | extend | crates/api/ui/outsidecheck.js | `writeNotice` and `WRITE_NOTICE_AGE`. Add a view function for the space. |
| Wait animation | reuse | crates/api/ui/styles.css | `.player-wait` already stops with `prefers-reduced-motion`. |
| Notice of the page | extend | crates/api/ui/app.js | The component near `load()` that calls `/outside?index=true`, with `writeBox` and `writeHeight`. |

## Packet 269a

1. Core: add a migration that adds `index_read_at INTEGER` to `feed_writes`. The upsert of a write sets it to null. Add a function of `Collection` that sets `index_read_at` for the current write of a feed only when it is null and when `written_at` is the same as the stored write. `LastWrite` gets `index_known_read: bool`, and the JSON of `last_write` gives it.
2. API: `OutsideQuery` gets `local: bool`. With `local=true`, `outside_check` gives `{"last_write": …}` from the blocking part, and then stops. Without `local`, when `index_read` is `Some(true)`, the route calls the function of step 1 in a blocking call. The check writes nothing to a host (ADR 0259).
3. UI model: `writeWaitView(localWrite, { loaded, dismissedAt })` in `outsidecheck.js` gives null or `{ text }`. The text is "Studio asks Music Index if it has your write of {time}. This can take a few seconds." `{time}` uses `localTime`, as `writeNotice` does.
4. UI page: at each `load()` with a new feed or version, the page first asks `?local=true`, then `?index=true`, as now. While the full answer is not loaded, the place of the notice shows the space: a `.player-wait` and the text, in the class of the write notice, with `role="status"`. `writeHeight` measures the space too.
5. The user guide: no change, because no control changes.

Constraints:
- No feed rule in the UI (ADR 0065). The UI does not compare build dates. It reads `index_known_read` and `index_read`.
- The animation stops with `prefers-reduced-motion` (the rule of `.player-wait`). Do not add an animation.
- No secret and no network request in the local form.
- The server shell uses the same route, so the change covers it.

Mechanical acceptance criteria:
- A Rust test of the collection: a new write gives `index_known_read` false. After the mark, it is true. A second write gives false again. A mark with an old `written_at` changes nothing.
- A Rust test of the API: `?local=true` gives `last_write` and makes no request to the test web server or the test index.
- A Rust test of the API: a check that finds `index_read` true stores it, and the next `?local=true` gives `index_known_read` true.
- A Node test of `writeWaitView`: null with no write, null with `index_known_read` true, null after the full answer, null for a dismissed write, and the text with the local time in the other case.

Visual acceptance criteria (main session, screenshots at 1280 px and 390 px, in the two themes):
- A page with a write that Music Index has not confirmed shows the space with the animation and the text. Then the notice takes its place, and the content below does not move. The harness slows the test index answer, so the screenshot can catch the space.
- A page with a confirmed write shows no space.

Human acceptance criteria:
- After a real write with a podping, the operator opens the page of the feed again. The space shows, and then the notice takes its place with no movement of the content.

On 2026-12-03 the operator did the check with the rc.35 release binary on the operator's data, and it passed. The operator did a real write with a podping, opened a different page and opened the page of the feed again.

## Note On Packet 269a

- A ChatGPT run (gpt-6.1-sol, high effort) wrote the core, the API, the model and the tests. The main session examined the diff.
- The main session moved the inline styles of the run into the classes `write-notice`, `write-wait` and `write-body held` in `styles.css`. The space and the hidden notice use the same grid cell, so the box has the height of the larger of the two.
- Visual check (main session, 2026-11-30): a walk patched `fetch` to hold the answer of `?index=true`. At 1280 px in the light theme and at 390 px in the dark theme, the space showed the animation and the text. After the answer, the notice took its place, and the content below stayed at the same position. `$edges()` was empty, and the fit check at 390 px and 761 px gave no finding. The Node test of `writeWaitView` covers the case of a confirmed write.
