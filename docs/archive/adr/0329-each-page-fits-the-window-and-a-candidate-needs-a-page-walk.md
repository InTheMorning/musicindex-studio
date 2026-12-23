> Archived: superseded by [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) on 2026-12-23. ADR 0376 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0329: Each Page Fits The Window, And A Candidate Needs A Page Walk

- Status: Superseded by ADR 0376
- Date: 2026-12-08
- Owner: operator
- Accepted: 2026-12-08 by the operator, through the orchestrator session. Operator choice on 2026-12-08: option A with one addition. The gate runs only the test of the page list. The full page walk runs before each release candidate, and the release script refuses a candidate with no record of a walk that passed.
- Revised: 2026-12-08, through the orchestrator session, with the same operator choice of 2026-12-08. Item 11 adds the test of the list of the sheets.
- Revised: 2026-12-08, through the orchestrator session, with the same operator choice of 2026-12-08. The line of item 7 attests the page walk and the full sheet walk of item 15. Items 13 and 14 let the sheet walk open the sheets of the left panel and of many collections.
- Changes: [ADR 0214](0214-each-sheet-fits-the-window-and-the-walk-opens-it.md) items 5 to 10. The pages get a list and a walk step, as the sheets have. The list of the pages and the list of the sheets each have a test for completeness. A candidate needs a pass of each walk.
- Uses: musicindex ADR 0065 R-FIT-2 (the widths 390 px and 761 px) and R-FIT-3 (the faults). [ADR 0387](../../adr/0387-process-packages-and-releases.md) for the notes file of a candidate. [ADR 0387](../../adr/0387-process-packages-and-releases.md) for the release script.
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
- Full sheet walk: the sheet step of ADR 0214 for each data condition of `tools/sheets.json` (item 15). Project term, new.
- Destination: a view of the router, a tab of a view, or a page of a feed. Project term.

## Decision

### The Page List

1. `tools/pages.json` lists each destination of Studio. Each entry has a name, the `covers` value of its destination, the source component and the drive-ui steps that open it. An entry can have a start size `size` and a condition `data`, as in ADR 0214 item 6.
2. A `covers` value is a view of the router (for example `people`), a tab of a view as `VIEW:TAB` (for example `settings:apps`), or a feed page as `feed KIND:PAGE` (for example `feed release:lives`). The kinds are `release`, `publisher`, `playlist`, `podcast` and `track`. `feed live` is the page of a live show, and `feed followed` is a feed that Studio only follows.
3. `crates/api/ui-tests/page-list.test.mjs` gets the destinations from `app.js`, `shell.js` and `pages.js`. It fails when a destination has no entry. `tools/gate.sh` runs it with the other Node tests.

### The Page Walk

4. For each entry, each theme (dark and light) and each width of R-FIT-2, the step loads the start address again. It removes the navigation state that the app keeps in `sessionStorage`, so each entry starts at the same page. Then it opens the entry at its start size and sets the width.
5. Before the first step of `open`, the walk waits until the app and the collection are loaded, for a maximum of 30 seconds. It writes the line `slow load: MS ms before "NAME"` for each load that takes more than 3 seconds. A step of `open` that throws is tried again, at most 8 times with 500 ms between the tries. The page loads its data after the start. When the step fails 8 times, the walk gives the message "ADR 0329: the page NAME did not open" and goes to the next entry.
6. The step examines the page with the fit helpers of R-FIT-5, as ADR 0214 item 9 does for a sheet. It exits with status 1 on each fault of R-FIT-3 and on each entry that did not open.

To run the walk, build the walk binary and run the walk with the setup of the walk data. The commands are:

```sh
TMPDIR=$PWD/.studio-dev/walk/tmp .studio-dev/walk/build.sh
.studio-dev/walk/run.sh pages .studio-dev/walk/setup-pages.py .studio-dev/walk/steps-pages.json
```

`steps-pages.json` holds the one step `[{"pages": "tools/pages.json"}]`. The setup gives a podcast, a playlist, a track, three live shows (pending, live and ended) and a connected app with a feed grant and its writes.

### The Walk Before A Candidate

7. The notes file `docs/releases/VERSION.md` of each candidate has one line `Fit walk: pass at SHA`. SHA is the commit that the page walk of item 6 and the full sheet walk of item 15 passed on. It has 7 to 40 hexadecimal characters. Both walks run on the walk binary of SHA.
8. `tools/release-candidate.sh` runs `tools/check-fit-walk.sh VERSION COMMIT` before its first change. COMMIT is the commit of the tag, or `HEAD` when the tag does not exist. The check refuses the candidate in each of these conditions:
    - The notes file has no such line, or more than one.
    - SHA is not a commit of the repository.
    - SHA is not COMMIT and not an ancestor of COMMIT.
    - A file under `crates/api/ui/` changed from SHA to COMMIT.
9. The failure message names this section and the fix: run the page walk and the full sheet walk on a commit after the last change under `crates/api/ui/`, add the line, and commit the notes file.
10. The candidates from `0.1.0-rc.1` to `0.1.0-rc.39` have no line. The check does not examine them.

### The Sheet List

11. `crates/api/ui-tests/sheet-list.test.mjs` finds each component of `crates/api/ui/*.js` that has a `<dialog` element. It fails when no entry of `tools/sheets.json` has a `source` that starts with the file name and names the component. `tools/gate.sh` runs it with the other Node tests.
12. The sheet walk of ADR 0214 removes the saved navigation at the start of each pass, as item 4 does. Each entry then starts at Overview at each width. The walk waits for the load, and a step of `open` that throws is tried again, as item 5 tells.
13. An entry of `tools/sheets.json` can have `"openAtWidth": true`. The walk then opens the entry at the width of the check, not at the start size of ADR 0214. A sheet in the left panel needs it: at 760 px and less the panel leaves the page, and its sheets close. The open steps of such an entry work at each width, for example through the control "Destinations".
14. The condition `collections` starts `crates/desktop/examples/walk_collections.rs` in place of `studio-desktop`. The example moves the walk data into the collection "main", adds a second collection, and gives the API a `CollectionsPlace`, as the Tauri app does. `studio-desktop` still opens `--data-dir` as one collection (ADR 0149 item 4). A setup asks for the example with the file `walk-collections` in the data folder.

### The Full Sheet Walk

15. The full sheet walk runs the sheet step of ADR 0214 once for each data condition of `tools/sheets.json`, with the setup of that condition. It passes when each entry opens and no step gives a fault of R-FIT-3 or of musicindex ADR 0077 R-SHEET-1. The command is:

```sh
.studio-dev/walk/sheets-all.sh
```

The script prints one line `NAME exit=STATUS` for each condition, and exits with status 1 when a condition fails. Before a candidate, run the build of item 6, the page walk and this script on the same commit.

## Alternatives Considered

### The full walk in the gate

Each commit then waits 20 to 28 minutes more, and a release build. The operator did not select it.

### No guard

The walk stays a manual step. The fault of rc.39 shows that a manual step does not run when no task asks for it.

### A change of any file, not only `crates/api/ui/`

A change in `tools/pages.json` or in the core can also change a page. The walk then runs before almost each candidate. The UI folder holds each file that sets the layout and the styles, so the check uses that folder.

## Consequences

- Each new view, tab or feed page needs an entry in `tools/pages.json`, and the test of item 3 tells the author. Each new component with a dialog needs an entry in `tools/sheets.json`, and the test of item 11 tells the author.
- The release takes approximately 45 minutes more when the UI changed after the last walk: 26 minutes for the page walk and 19 minutes for the full sheet walk, plus a release build.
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
- The sheet walk of the 8 new entries on 2026-12-08: 8 entries at 390 px and 761 px, no fault. The data conditions are `walk`, `same-guid`, `connected-app` and `collections`.
- Item 13. Negative check on 2026-12-08: with no `openAtWidth`, the entry "Switch Collection" opened at 1280 px, and its sheet closed at 390 px. With `openAtWidth`, the entry opened through the control "Destinations" at 390 px.
- Item 14. On 2026-12-08 with the condition `collections`, Settings showed the collections "Main collection" and "Second Collection", and each of the 6 entries of the condition opened at 390 px and 761 px.
- Item 5 and item 12. In the walks of 2026-12-08, 13 loads took from 3.5 to 9.5 seconds, and the walk wrote a line for each. Before the wait, such a load made an entry fail to open. A normal load took 0.22 to 0.28 seconds in 12 tries. The cause of a slow load is not known.
- The full sheet walk of item 15 on 2026-12-08: 26 entries had open steps from before 2026-11-17, and each got a correction. One entry was a copy of a second entry, and the list does not have it now. After the corrections, 15 of the 16 data conditions passed in one run. The condition `findings` passed in two more runs after the correction of the step "Show", which matched the tab "Live Shows". The walk found two faults in the UI, and the same change corrects them: the note of the sheet "Edit a Wallet" was 465 px wide at 390 px, and the header of the sheet "Switch Collection" had 6 px of padding.
- The page walk on 2026-12-08, on the same code: 47 entries, 188 checks, no fault.

Visual: make the window 390 px wide. Open a release with a long live show title, and open the tab **Live Shows**. The page does not scroll horizontally, and the status of each show is in view.
