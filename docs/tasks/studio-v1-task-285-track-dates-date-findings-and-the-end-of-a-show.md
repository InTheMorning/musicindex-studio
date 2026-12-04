# Studio v1 Task 285: Track Dates, Date Findings And The End Of A Show

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: the research note `research_notes/studio/rss-dates-and-live-items.md` of musicindex-research, commit `e5493b3`.
Decision: [ADR 0304](../adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md). Each item number below is an item of ADR 0304, unless the text names a different record.

Status: done. Each packet is done. The walk of 2026-12-04 checked the sheet row, the two repairs in the draft and the end of a show. No screenshot shows the finding `date_not_read` of the channel, because it is low in the list. The operator check of the four apps stays open (open point 1 of ADR 0304).

- Main session choice (2026-12-04): the core gives the dates of item 2 when it saves a draft model. Each item that the earlier draft did not have, and that has no `pubDate`, gets a date. The add forms keep their model, and the UI calculates no date (ADR 0065).

The packets change shared files. Run them in this sequence: 285a, 285b and 285c. Start each packet only after the packet before it is committed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Draft save | extend | crates/core/src/pipeline.rs | `replace_model` saves a sent model, and `apply_pub_date_time` applies a sent date. Give each new item with no date its date there. |
| Date text | reuse | crates/core/src/datetime.rs | `parse_rfc2822` and `format_rfc2822` read and write a date. |
| Feed check | extend | crates/core/src/feed_check.rs | `FindingKind` and `NoDuration` give the pattern of a finding of a track. Add `NoPubDate` and `DateNotRead`. |
| Check route | extend | crates/api/src/feed_check.rs | The route of the findings and their repairs. |
| Check sheet | extend | crates/api/ui/feedcheck.js | The model of the sheet and the row of `no_duration` (ADR 0302 items 80 to 85). |
| Live rules | extend | crates/core/src/live.rs | `set_status` and `problems`. |
| Show grants | extend | crates/core/src/grant.rs | `GrantChange::End` and the granted write. |

## Packet 285a: The Dates Of New Tracks And The Date Findings (Items 1 To 12, Core And API)

Files: `crates/core/src/pipeline.rs` (only `replace_model`, `apply_pub_date_time`, a new helper of item 2 and a new function of the repairs of items 8 and 10), `crates/core/src/datetime.rs` (only a new function of the correction of item 10), `crates/core/src/feed_check.rs`, `crates/api/src/feed_check.rs`, `crates/api/src/routes.rs` (only the routes of the two repairs), `crates/api/src/lib.rs` (only the new routes), `crates/core/tests/` (the tests of the feed check and of the draft save), `crates/api/src/tests/feed_check.rs`.

1. When `replace_model` saves a model, each item that the earlier draft did not have and that has no date gets a date by item 2. The new items keep their sequence in the model. The first one gets the time of the save, and each next one is one second older. A date that the model gives does not change. An item that the earlier draft had does not change (item 3).
2. The finding `no_pub_date` of items 6 and 7, with the level Notice and the texts of item 6. The core gives the release date for the button of item 7, or none.
3. The repair **Use the Release Date** (item 8): one route that gives each track with no date the release date and the times before it by item 2, in one draft edit.
4. The finding `date_not_read` of item 9, for a channel `pubDate`, an item `pubDate` and a `lastBuildDate`. A function in `datetime.rs` gives the correction of item 10: it reads a text with a one-digit hour, and gives the RFC 2822 text with two digits. With no correction, the finding has no repair (item 11). A finding of a `lastBuildDate` has no repair, and its reason says that the next write gives a new build date (item 10, ADR 0127).
5. The repair **Correct the Date** (item 10): one route that writes the corrected text into the draft, in one draft edit. It applies to a channel `pubDate` and an item `pubDate`. Use `pipeline::edit_draft` for the change.
6. Tests: the dates of three new tracks, a track added to a release with tracks, a model that gives its own date, `no_pub_date` with and without a release date, **Use the Release Date**, `date_not_read` for the three places, the correction of "Sat, 26 Sep 2026 4:20:00 GMT", a text with no correction, and **Correct the Date**. Each failure message names ADR 0304 with its item and the fix. No test sends a request to a host outside the computer.

## Packet 285b: The End Of A Show (Items 13 To 15, Core)

Start after packet 285a is committed.

Files: `crates/core/src/live.rs`, `crates/core/src/grant.rs` (only the granted write of the status `ended`), `crates/core/src/pipeline.rs` (only the granted write of a live item), `crates/api/src/routes.rs` (only the callers of `live::set_status`, which give the time of the change), the tests of `live.rs`, of the grants and of the live route.

1. `set_status` to `ended` sets the end time to the time of the change when the end time is empty or later (item 13). The function gets the time from its caller, so that a test can give it.
2. A granted change `End` makes the same change of the end time, in the same write (item 14).
3. `problems` gives the two warnings of item 15, with their texts, at the field of the end time.
4. Tests: an end with a future end time, with no end time, and with a past end time; a granted end; the two warnings, and no warning for a correct show. Each failure message names ADR 0304 with its item and the fix.

## Packet 285c: The Sheet And The Live Page (Items 7, 10, 11 And 16, UI)

Start after packet 285b is committed.

Files: `crates/api/ui/feedcheck.js`, `crates/api/ui/editor.js` (only the feed check sheet and the live page), `crates/api/ui-tests/feedcheck.test.mjs`, `crates/api/ui-tests/live.test.mjs`.

1. The sheet shows the row of item 7 above the findings `no_pub_date`, with **Use the Release Date** when the core gives a release date. Each finding keeps **Open the Track**.
2. A finding `date_not_read` shows **Correct the Date** when the core gives a correction, else **Open the Track** for an item (item 11).
3. The warnings of item 15 show at the field of the end time of the live page (item 16).
4. Tests: the row with and without a release date, the two buttons of `date_not_read`, and the place of the warnings. Each failure message names ADR 0304 with its item and the fix.

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the dates, the findings, the corrections and the end time.
- A read and a write with no edit keep the bytes (ADR 0008). A repair changes the draft only after its button (ADR 0302 item 4).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- No test sends a request to a host outside the computer (ADR 0045).
- Do not commit. Only the main agent commits. Leave the change in the working tree and report it.
- Do not change a file outside the files of the packet. Keep each existing code comment that stays true.
- A new schema migration goes at the end of `MIGRATIONS` in `crates/core/src/collection.rs`.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- If a step needs a decision that ADR 0304 does not give, stop and report.

## Mechanical Acceptance Criteria

- Packets 285a and 285b: `cargo test -p studio-core`, `cargo test -p studio-api` and `cargo clippy --all-targets -- -D warnings` pass with the new tests.
- Packet 285c: `tools/node --test crates/api/ui-tests/*.test.mjs` passes with the new tests.
- `tools/gate.sh` passes after each packet.

## Visual Acceptance Criteria

The main session checks these with screenshots at 1280 px and 390 px, in Light and in Dark. They are open until that check runs.

- Packet 285c: the feed check sheet with three tracks with no date and its row, and the same tracks after the repair in Review. A finding `date_not_read` of the channel with **Correct the Date**. A live show after **End the Show**, in Review, with the end time.
- After the build: the operator opens the test release again in the four apps of the research note (open point 1 of ADR 0304).

## Prompt for lower-context coding model

You are implementing one bounded task from a larger plan.

Implement only this task. Do not redesign the architecture.

Read:
- `docs/tasks/studio-v1-task-285-track-dates-date-findings-and-the-end-of-a-show.md` (this file), the packet named in the note of the run
- `docs/adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md`
- `docs/adr/0302-feed-check.md`, items 1 to 11 and 80 to 85
- `AGENTS.md`, section "Working Rules"
- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for code comments

Goal:
- The steps of the packet named in the note of the run.

Constraints:
- The section "Constraints" of this file.

Do not touch:
- Any file that the packet does not name. `docs/`, `tools/fit-check.mjs`, `crates/api/ui/assets/tokens.json`.

Acceptance criteria:
- The section "Mechanical Acceptance Criteria" for the packet.

Test commands:
- `cargo test -p studio-core`, `cargo test -p studio-api`, `cargo clippy --all-targets -- -D warnings`, `tools/node --test crates/api/ui-tests/*.test.mjs`, `tools/gate.sh`

At the end, report:
1. files changed
2. tests run
3. behavior changed
4. deviations from task
5. unresolved concerns
