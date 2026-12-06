# Studio v1 Task 296: The Feed Check Reads At Page Open, And Show Needs A Row

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0316](../adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md). Source: finding 120 of [the UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done. The main session examined the screenshots of the walk with the real `studio-desktop` binary: an artist page with no finding shows "Feed check · No problem" with no button, in Dark and in Light, at 390 px and at 1280 px. The row keeps its height.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed check row model | extend | crates/api/ui/feedcheck.js | `feedCheckRow` gets the conditions of ADR 0316 item 3. |
| Feed check hook | extend | crates/api/ui/app.js | `useFeedCheck` runs `readAgain` one time for each feed ID after the first local answer. |
| Unread address rows | reuse | crates/api/ui/feedcheck.js | `unreadableRows` gives the count of the addresses that a read did not reach. |

## Changes

1. `feedcheck.js`, `feedCheckRow(check, { failed, release, reading })`:
   - With `reading` true, or with no `check` and no failure: `{ mark: 'none', symbol: '–', text: 'Checking…', show: false }`.
   - With no `check` and `failed`: "Not checked", `show: true`.
   - With a count of 1 or more: "1 finding" or "{n} findings", mark `cross`, `show: true`.
   - With a count of 0 and one or more `unreadableRows(check)`: mark `none`, symbol "–", text "1 address not read" or "{n} addresses not read", `show: true`.
   - Else: "No problem", mark `check`, `show: false`.
2. `app.js`, `useFeedCheck`: after the first successful answer of `load` for a feed ID, call `readAgain` one time. Keep a ref of the feed IDs that already had this read in this mount, so that a save does not start it again. A change of feed ID resets nothing of that ref.
3. `app.js`: give `reading: check.reading` to `feedCheckRow` where the page calls it. Do the same for the release list, in `releaseChecklist` of `feedcheck.js`, which calls `feedCheckRow` for its row "Feed check".
4. Update the comments that say that the reads run only when the sheet opens (`useFeedCheck` comment, and any comment that cites ADR 0302 item 72 for this). Cite ADR 0316.
5. Tests in `crates/api/ui-tests/`: change the existing tests of `feedCheckRow` and of the release list to ADR 0316 item 3. Add the guards of ADR 0316 "Mechanical Guards". Name ADR 0316 in each failure message.

Do not change the sheet "Feed Check", **Check Again** or a repair.

## Acceptance Criteria

Mechanical:

1. `tools/node --test crates/api/ui-tests/*.test.mjs` passes.
2. `feedCheckRow` gives `show: false` for a check with no finding and no unread address, and `show: true` for each other condition after the reads.
3. A source test finds the one-time read in `useFeedCheck`.

Visual (the main session does these with the harness):

1. An artist page with no finding: "Feed check · No problem" with no button, at 390 px and 1280 px, in Dark and in Light. The row has the same height as a row with **Show**.

## Rules For The Delegate

- Write prose under the STE skill at `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Stop and report when a step needs a decision that this task does not give.
