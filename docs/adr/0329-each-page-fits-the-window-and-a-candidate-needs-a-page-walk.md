# ADR 0329: Each Page Fits The Window, And A Candidate Needs A Page Walk

- Status: Accepted
- Date: 2026-12-08
- Owner: operator
- Accepted: 2026-12-08 by the operator, through the orchestrator session. Operator choice on 2026-12-08: option A with one addition. The gate runs only the test of the page list. The full page walk runs before each release candidate, and the release script refuses a candidate with no record of a walk that passed.
- Revised: 2026-12-08, through the orchestrator session, with the same operator choice of 2026-12-08. Item 11 adds the test of the list of the sheets.
- Changes: [ADR 0214](0214-each-sheet-fits-the-window-and-the-walk-opens-it.md) items 5 to 10. The pages get a list and a walk step, as the sheets have. The list of the pages and the list of the sheets each have a test for completeness.
- Uses: musicindex ADR 0065 R-FIT-2 (the widths 390 px and 761 px) and R-FIT-3 (the faults). [ADR 0100](0100-each-release-candidate-has-a-notes-file.md) for the notes file of a candidate. [ADR 0066](0066-the-server-ships-as-a-container-image.md) for the release script.
- Bar: difficult to change later. The release script and each candidate notes file depend on the line of item 7. Without this record, an agent can add a page with no entry in the list, or make a candidate with no walk.

## Context

On 2026-12-08 the operator saw a horizontal scroll on the tab **Live Shows** at phone width, in the deployed 0.1.0-rc.39. musicindex ADR 0065 R-FIT-3 forbids it. The screenshot walks checked the pages that a task changed, and the sheet walk of ADR 0214 checked the sheets. No walk opened each page, so no check found the fault.

A walk of each page found three faults at 390 px, and commit `20fa11f` fixes them:

1. The list "Granted writes" of the tab **Live Shows**: the GUID of a deleted show was 22 px out of the window at the right.
2. The list of live shows: a long title was 37 px out of the window at the right.
3. The change set: a node address broke inside a word with no break attribute.

The full walk takes 20 to 28 minutes, plus a release build. The gate takes 88 seconds. The operator did not want each commit to wait for the walk.

Terms:

- Page walk: the step `{"pages": "tools/pages.json"}` of `tools/drive-ui.mjs`, on the walk data. Project term, new.
- Destination: a view of the router, a tab of a view, or a page of a feed. Project term.

## Decision

### The Page List

1. `tools/pages.json` lists each destination of Studio. Each entry has a name, the `covers` value of its destination, the source component and the drive-ui steps that open it. An entry can have a start size `size` and a condition `data`, as in ADR 0214 item 6.
2. A `covers` value is a view of the router (for example `people`), a tab of a view as `VIEW:TAB` (for example `settings:apps`), or a feed page as `feed KIND:PAGE` (for example `feed release:lives`). The kinds are `release`, `publisher`, `playlist`, `podcast` and `track`. `feed live` is the page of a live show, and `feed followed` is a feed that Studio only follows.
3. `crates/api/ui-tests/page-list.test.mjs` gets the destinations from `app.js`, `shell.js` and `pages.js`. It fails when a destination has no entry. `tools/gate.sh` runs it with the other Node tests.

### The Page Walk

4. For each entry, each theme (dark and light) and each width of R-FIT-2, the step loads the start address again. It removes the navigation state that the app keeps in `sessionStorage`, so each entry starts at the same page. Then it opens the entry at its start size and sets the width.
5. A step of `open` that throws is tried again, at most 8 times with 500 ms between the tries. The page loads its data after the start. When the step fails 8 times, the walk gives the message "ADR 0329: the page NAME did not open" and goes to the next entry.
6. The step examines the page with the fit helpers of R-FIT-5, as ADR 0214 item 9 does for a sheet. It exits with status 1 on each fault of R-FIT-3 and on each entry that did not open.

To run the walk, build the walk binary and run the walk with the setup of the walk data. The commands are:

```sh
TMPDIR=$PWD/.studio-dev/walk/tmp .studio-dev/walk/build.sh
.studio-dev/walk/run.sh pages .studio-dev/walk/setup-pages.py .studio-dev/walk/steps-pages.json
```

`steps-pages.json` holds the one step `[{"pages": "tools/pages.json"}]`. The setup gives a podcast, a playlist, a track, three live shows (pending, live and ended) and a connected app with a feed grant and its writes.

### The Walk Before A Candidate

7. The notes file `docs/releases/VERSION.md` of each candidate has one line `Fit walk: pass at SHA`. SHA is the commit that the page walk of item 6 passed on, in 7 to 40 hexadecimal characters.
8. `tools/release-candidate.sh` runs `tools/check-fit-walk.sh VERSION COMMIT` before its first change. COMMIT is the commit of the tag, or `HEAD` when the tag does not exist. The check refuses the candidate in each of these conditions:
    - The notes file has no such line, or more than one.
    - SHA is not a commit of the repository.
    - SHA is not COMMIT and not an ancestor of COMMIT.
    - A file under `crates/api/ui/` changed from SHA to COMMIT.
9. The failure message names this section and the fix: run the walk on a commit after the last change under `crates/api/ui/`, add the line, and commit the notes file.
10. The candidates from `0.1.0-rc.1` to `0.1.0-rc.39` have no line. The check does not examine them.

### The Sheet List

11. `crates/api/ui-tests/sheet-list.test.mjs` finds each component of `crates/api/ui/*.js` that has a `<dialog` element. It fails when no entry of `tools/sheets.json` has a `source` that starts with the file name and names the component. `tools/gate.sh` runs it with the other Node tests.
12. The sheet walk of ADR 0214 removes the navigation state at the start of each pass, as item 4 does. Each entry then starts at Overview at each width.

## Alternatives Considered

### The full walk in the gate

Each commit then waits 20 to 28 minutes more, and a release build. The operator did not select it.

### No guard

The walk stays a manual step. The fault of rc.39 shows that a manual step does not run when no task asks for it.

### A change of any file, not only `crates/api/ui/`

A change in `tools/pages.json` or in the core can also change a page. The walk then runs before almost each candidate. The UI folder holds each file that sets the layout and the styles, so the check uses that folder.

## Consequences

- Each new view, tab or feed page needs an entry in `tools/pages.json`, and the test of item 3 tells the author. Each new component with a dialog needs an entry in `tools/sheets.json`, and the test of item 11 tells the author.
- The release takes 20 to 28 minutes more when the UI changed after the last walk.
- The draft GitHub Release gets the notes file as its notes (ADR 0100), so the testers also see the line of item 7.
- The walk harness is in `.studio-dev/walk`, which Git ignores, as for ADR 0214. A new computer needs a copy of it.
- The test of item 11 finds a component with a `<dialog` element. It does not find a menu or a popover, and it does not find a dialog that a component gets from a second component. The entries of those stay a step of the review.

## How This Decision Is Checked

Mechanical:

- `crates/api/ui-tests/page-list.test.mjs` (item 3). Negative test on 2026-12-08: with the entry of `outline` removed from the list, the test failed with the message of item 3.
- `tools/check-fit-walk.sh` (items 7 to 10). Tests on 2026-12-08 in a copy of the repository: a line at `20fa11f` with no later UI change passed. Each of these conditions gave the message of item 9:
    - No line, or two lines.
    - A line of a different form.
    - An unknown commit, or a commit that is not an ancestor.
    - A change of `crates/api/ui/styles.css` after the walk commit. The version `0.1.0-rc.39` passed with no notes line.
- The page walk on 2026-12-08, after `20fa11f`: 47 entries, 188 checks, no fault.
- `crates/api/ui-tests/sheet-list.test.mjs` (item 11). Negative test on 2026-12-08: with the list from before item 11, the test failed and named the 8 components `ParentSheet`, `AddFindSheet`, `SwitchCollectionSheet`, `SameGuidSheet`, `ChangedFeedsSheet`, `PageChangeSheet`, `FeedConnectedApps` and `LinkRolesSheet`.
- The sheet walk of the 8 new entries on 2026-12-08: 7 entries at 390 px and 761 px, no fault. The data conditions are `walk`, `same-guid` and `connected-app`. The entry "Switch Collection" needs the condition `collections`, and the walk harness cannot give that condition. Its walk is open.
- The full sheet walk on the `walk` data on 2026-12-08, with the harness from before item 12 and with the harness of item 12: 15 older entries did not open with each harness. Their open steps name labels that changed after the last full walk on 2026-11-17, for example the tab "Value Routes". The correction of these steps is open work.

Visual: make the window 390 px wide. Open a release with a long live show title, and open the tab **Live Shows**. The page does not scroll horizontally, and the status of each show is in view.
