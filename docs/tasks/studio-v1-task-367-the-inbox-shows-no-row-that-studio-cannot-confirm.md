# Studio v1 Task 367: The Inbox Shows No Row That Studio Cannot Confirm

Source: [finding 202](../reviews/2026-11-23-ui-findings.md), parts 202a to 202d. The Inbox of a tester showed two rows that needed no step, in the fold "Not shown".

Decision: [ADR 0356](../adr/0356-the-inbox.md) items 3, 8 and 10, with the operator choice of 2026-12-22 in finding 202. Read the finding and the ADR first. [ADR 0357](../adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) item 12 uses the same fold.

Priority: it does not depend on tasks 364 to 366. It changes different files, and it can run at the same time. The main session reviews and commits the task.

Status: built on 2026-12-22. The section "Result" gives the checks.

Rules for the run:

- Do not commit.
- Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end.
- Build with CARGO_BUILD_JOBS=4.
- Change no file in a different repository.
- Change no file in `docs/adr/` and no other task file. The main session changed ADR 0356 item 8 and ADR 0357 item 12 for this task, and it commits them with this task.
- Write UI text and comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md).
- Add no new color, dimension or marker. No feed rule in the UI (ADR 0065).
- `node --check` does not find a template error in `crates/api/ui/*.js`. Examine a `.mjs` copy in $TMPDIR.
- If a rule of this task cannot be built as written, stop and report. Do not make a design decision.

Operator choice, 2026-12-22 (finding 202):

- The Inbox shows no row for a record of the index that Studio cannot confirm.
- The fold holds only the rows that the user put aside. Its name is "Declined: N".
- A feed of the index that is not a page becomes no row.
- The records that Studio cannot confirm go to the log of the shell.

Choices of the main session, which the operator can change:

- The fold "Declined: N" also holds each row of **Keep the GUID** (ADR 0357 item 12), because the user declined the repair. Its cause stays "You keep the GUID". [Task 361](studio-v1-task-361-the-inbox-and-the-found-list-show-the-guid-repair.md) builds these rows, because the page has no section "To repair" before that task.
- The fold does not show when it has no row.
- A declined link that the public file does not confirm gives no row.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Inbox read | extend | crates/core/src/inbox.rs | `refresh` near line 273 makes the candidates. `verify_candidate` near line 520 sets a cause for a link that the file does not have or that Studio cannot read. `Inbox::not_shown` near line 176 holds these links and the declined links. |
| Proof read | reuse | crates/core/src/inbox.rs | `verify_side` near line 766 reads the public file of the other feed. This task does not change the proof. |
| Inbox route | extend | crates/api/src/inbox.rs | The route near line 43 calls `inbox::refresh`. It is the place for the log lines, because the core has no log code for this. |
| Log line form | reuse | crates/api/src/announcer.rs | `eprintln!("studio: …")` near line 113 is the form of a log line of the API. |
| Inbox view model | extend | crates/api/ui/inbox.js | `hidden` near line 43 gives the rows of the fold. The model gives the title of the fold and if the fold shows. |
| Inbox page | extend | crates/api/ui/inboxpage.js | The fold `inbox-not-shown` near line 93 has its title in the template. The title moves to the model. |
| Core tests | extend | crates/core/tests/inbox.rs | The tests near lines 459 and 615 examine a row in `not_shown` with a cause. They get the new result. |
| View model tests | extend | crates/api/ui-tests/inbox.test.mjs | The tests of the Inbox view model. |
| User guide | extend | docs/user-guide/find-your-way.md | Lines 29 and 30 name the fold **Not shown**. |
| API tests | extend | crates/api/src/tests.rs | `inbox_decline_and_show_again_change_no_draft` near line 25799 and the tests after it. |

## Rules

- The proof of a link is the public feed, not the index (ADR 0356 item 3). This task changes no proof rule.
- The core decides which link is a row. The UI calculates nothing (ADR 0332 item 70).
- A log line holds no secret. It names a feed by its GUID and its address, which are public values.
- **Decline**, **Show Again** and **Keep the GUID** keep their behavior.
- The count of the row Inbox in the left panel does not change in this task: `crates/api/ui/app.js` uses the number of the rows of "To confirm". Task 361 adds the rows of "To repair" (ADR 0356 item 7).

## Work

1. The core: `refresh` drops a candidate before the read of its public file in this condition: the index gives a medium for the other feed, and that medium is not `publisher`. Examine first which value of the index answer gives the medium, and report it.
2. The core: a link that the public file does not have, and a link whose public file Studio cannot read, is not in `not_shown`. The answer of `refresh` gives these records in a separate list that the JSON of the Inbox does not have.
3. The core: `not_shown` holds only the declined links that the public file confirms.
4. The API: the route writes one log line for each record of the separate list, at each read. The line gives the two GUIDs, the address of the other feed and the cause.
5. The UI model: the title of the fold is "Declined: N", where N is the number of its rows. The fold shows only when N is more than 0.
6. The UI: the page uses the title and the condition of the model. Change the comment text "Not shown" in the code to agree.
7. The user guide: the two lines of `docs/user-guide/find-your-way.md` name the fold **Declined**.

## Acceptance Criteria

Mechanical:

1. A core test: the index gives a link, and the public file of the other feed does not have it. The answer has no row for it in `to_confirm` and none in `not_shown`, and the separate list has the record with its cause.
2. A core test: the index gives a link from a feed with a medium that is not `publisher`. The answer has no row for it, and the test server of that feed gets no request.
3. A core test: a declined link that the public file confirms is in `not_shown` with the cause "Declined", and **Show Again** puts it back.
4. A core test: the JSON of the Inbox does not have the separate list.
5. A core test: a row of **Keep the GUID** stays in `not_shown_guids` with the cause "You keep the GUID".
6. A Node test: the view model gives the title "Declined: 2" for two rows of the fold, and it gives no fold for no row.
7. A Rust test of the API: the function that makes the log line gives the two GUIDs, the address and the cause for one record.
8. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual:

1. The Inbox page with no row: only the text "No link waits for your side." shows, with no fold, at 1280 px and at 390 px.
2. The Inbox page with one declined link: the fold "Declined: 1", closed and open, at 1280 px and at 390 px.
3. The fit check at 390 px and 761 px, and `$edges()` of `tools/drive-ui.mjs`, pass for the page.

The main session does the visual checks. A run that cannot do them reports them as open.

## Report

Give each changed file and the result of each criterion. Give the value of the index answer that gives the medium. Give each rule that you could not build as written.

## Result

The value of the index answer that gives the medium is `data[].waiting_link.feed_medium` of `/v1/feed-problems`.

Mechanical criteria 1 to 8 pass. The tests are in `crates/core/tests/inbox.rs`, `crates/api/src/tests.rs` and `crates/api/ui-tests/inbox.test.mjs`.

The independent review (ChatGPT Astra) gave five findings. The main session corrected these:

- The build run changed the count of the left panel to the core count, which has the repairs that the page does not show. The count uses the rows of "To confirm" again.
- The build run added rows of **Keep the GUID** to the fold. They are removed, and task 361 builds them.
- The medium filter compared the letters exactly. It now ignores the case of the letters, as the index does, and a test gives a page with the medium `Publisher`.
- A core test now examines that the address of a log line has no user name, no password and no query.

Not corrected: a log line keeps the path of the feed address. The address of a feed is a public value of the index.

Visual criteria 1 to 3 pass. The main session walked these screens with `tools/drive-ui.mjs` at 1280 px and at 390 px, and read each screenshot:

- The Inbox with one record that the public file does not confirm and one playlist of the index: only "No link waits for your side." shows, with no fold and no count in the left panel. The shell log has the line of the record, and the playlist feed got no request.
- The Inbox with two confirmed links: two rows, and the count 2 in the left panel.
- After **Decline**: the fold "Declined: 1", closed and open, with **Show Again**.
- After a second **Decline**: "No link waits for your side." with the fold "Declined: 2".
- After **Show Again**: the row is in "To confirm" again.

`$edges()` gave no finding, the fit check at 390 px and 761 px gave no finding, and `tools/ui-gate-merge.mjs` gave no fault against the baseline list. The walk found no defect to correct.

Search for the same defect in other places:

- The sections "Waiting for the other side" and "Confirmed: N" of the Inbox show only with a row. Each of their rows is a link of the collection, not a record of the index alone.
- The folds of the People page (suggestions, payees and hidden suggestions) show only with a row.
- The fold "Other pages in your collection (N)" of the link sheet of a person shows with no row. This is [finding 208](../reviews/2026-11-23-ui-findings.md), and this task does not change it.
