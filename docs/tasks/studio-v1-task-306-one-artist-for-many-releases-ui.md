# Studio v1 Task 306: One Artist For Many Releases, UI

Decision: [ADR 0383](../adr/0383-catalog-and-overview.md) items 43, 71 and 148 to 150. UI findings 131 and 132 of the [UI findings](../reviews/2026-11-23-ui-findings.md). [ADR 0321](../archive/adr/0321-catalog-and-overview.md) item 73 for the divider of the release row menu. The headings below give the item numbers of the archived [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md). The item map of ADR 0383 gives the current item for each of them.

Status: done. The operator gate is open.

## Work

### The Set Of Releases With No Artist (ADR 0322 item 13)

1. `crates/api/ui/shell.js`, `unlinkedReleases` (line 1069): give each feed with `no_artist === true`. The function no longer reads the artist pages. The Overview count "{n} releases have no artist yet." uses the same function, so it follows.

### The Groups Of "No Artist Yet" (ADR 0322 items 14 to 16)

2. `crates/api/ui/shell.js`: add a model function `artistNameGroups(rows, feeds)`. Put it next to `releasesList` (line 1418). It takes the rows that `releasesList` gives after the search, with the group `none`.
   - The name of a release is its `author`. The key of a group is the name with no spaces at the two ends, one space for each series of white space and lowercase letters. This is the rule of the core function `normal_name` (`crates/core/src/people.rs` line 73). Write the same rule in JavaScript, and cite the core function in the comment.
   - The heading name of a group is the author of the first release of the group, with the titles in the sequence A to Z.
   - Each group gives `key`, `name`, `count`, `countText` (for example "Mike Epting · 7 releases" or "Mike Epting · 1 release") and its `rows`.
   - The groups go in the sequence A to Z of their names. The group of the releases with an empty author has the name "No artist name", and it is the last group.
   - Each group gives `match`: the writable artist page (with `connector_id`) whose title has the same key, or `null`. When two pages have the key, use the first in the sequence A to Z.
   - Each group gives `pages`: the writable artist pages of the collection in the sequence A to Z, for the select menu.
3. `crates/api/ui/app.js`, `GroupPage` (line 4401): for the group `none`, render the groups. Each group has a heading row with the text `countText` and two actions:
   - When `match` is `null` and the group is not "No artist name": the button **Make an Artist Page**. It opens `AddFeedRowSheet` with `open="publisher"` and `start={{ title: name, role: 'artist' }}`, as `DraftToolbar` does (`editor.js` line 2945). When the sheet gives the new page, call the route of item 5 with the IDs of the rows of the group.
   - When `match` is not `null`: the button **Use {page name}** in place of **Make an Artist Page**. It calls the route with that page.
   - The select menu "Use an artist page", with the first value "Use an artist page" and no action, then each page of `pages`. A selected page calls the route. The group "No artist name" has only this menu.
   - The heading actions use only the rows that show after the search (ADR 0322 item 15).
   - At 390 px, the heading text goes on one line, and the actions go on the next line. Use the layout of a group heading that exists in `styles.css`. Add rules only when no existing rule fits.

### The Sheet "Add Releases To {Artist}" (ADR 0322 items 17 to 19)

4. `crates/api/ui/editor.js`, the page where `onAddRelease` opens the release form (line 5374): on a writable artist page, when one or more feeds have `no_artist`, **＋ Add release** opens the new sheet "Add releases to {artist}". Else it opens the release form at once, as now.
   - Add a model function `addReleasesSheet(feeds, artist, query)` in `shell.js`. It gives the group "Same artist name" (the `no_artist` releases whose author key is the key of the page title, selected at the start) and the group "In your collection" (the other `no_artist` releases, not selected at the start). The search field "Name" filters the two groups by title and by author, in lowercase.
   - The sheet component shows, in this sequence: the search field "Name", the two groups with a check box on each row, the row **＋ Make a new release**, the text "The selected releases go on {artist}.", then **Cancel** and **Add {n} Releases** (**Add 1 Release** for one). **Add {n} Releases** is not available when no release is selected. **＋ Make a new release** closes the sheet and opens the release form with the artist as the parent, as `openReleaseForm` does now.
   - Use the sheet component and the check box rows of a sheet that exists, for example the sheet of **＋ Publish an artist** on a publisher page. Do not make a changed copy of a sheet.

### The Call (ADR 0322 items 20 and 21)

5. Add one function, for example `addReleasesToArtist(artistId, releaseIds)`, that calls `POST /feeds/{artist}/releases` with `{"releases": [...]}`. The heading actions and the sheet use it. After the answer, the page reads the feed list again, and the Catalog undo buttons show (`catalogUndo`). An error shows with `ErrorNotice` below the heading or in the sheet.

### The Divider Of The Release Row Menu (ADR 0321 item 73)

6. `crates/api/ui/shell.js`, `releaseRows` (line 667, lines 693 and 708 to 709): **Remove from This Page** is always after a divider when the menu has a value above it. A menu with moves has the divider after the moves, as now. A menu with **Change Roles…** and no move has a divider between **Change Roles…** and **Remove from This Page**. A menu with only **Remove from This Page** has no divider.

### Tests And Records

7. Each failure message names ADR 0322 or ADR 0321 and its item, and gives the fix.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| No artist set | extend | crates/api/ui/shell.js | `unlinkedReleases` reads `no_artist` from the core (task 305). |
| List page model | extend | crates/api/ui/shell.js | `artistNameGroups` groups the rows of `releasesList`. |
| List page | extend | crates/api/ui/app.js | `GroupPage` renders the groups for `none`. |
| Page form sheet | reuse | crates/api/ui/app.js | `AddFeedRowSheet` with `open="publisher"` makes the artist page. |
| Sheet with check box rows | reuse | crates/api/ui/editor.js | The sheet of **＋ Publish an artist** gives the pattern. |
| Add release action | extend | crates/api/ui/editor.js | `onAddRelease` opens the sheet or the form. |
| Release row menu | extend | crates/api/ui/shell.js | `releaseRows` gets the divider rule. |

## Acceptance Criteria

Mechanical:

1. Node tests in `shell.test.mjs`:
   - `unlinkedReleases` gives the feeds with `no_artist` and no others.
   - `artistNameGroups`: "Matt the Tall" and "Matt  The Tall " are one group. The heading name, the count text, the sequence A to Z, and "No artist name" last.
   - `match` is a writable page with the same key. A read-only page is not a match and is not in `pages`.
   - With a search, a group has only its matching rows, and a group with no row does not show.
   - `addReleasesSheet`: the two groups, the start selection and the search.
   - `releaseRows`: a menu with **Change Roles…** and no move has `separatorBefore: true` on **Remove from This Page**. The test `one channel row has actions without a leading divider (ADR 0296 items 2 to 4)` still passes.
2. A source test or a model test: **＋ Add release** opens the form at once when no feed has `no_artist`.
3. The Node tests and `tools/gate.sh` pass.

Visual, by the main session with a screenshot walk:

1. "No artist yet" with groups, at 1280 px and at 390 px, in Light and in Dark: the headings, **Make an Artist Page**, **Use {page name}** and the select menu. Open the select menu at 390 px. The fit check gives no finding.
2. **Make an Artist Page**, then **Make the Page**: the releases of the group go on the new page. The bar shows **Undo**. **Undo** puts the releases back in "No artist yet".
3. The sheet "Add releases to {artist}" at 1280 px and at 390 px, with a release selected at the start, and **Add {n} Releases**.

Visual, by the operator. This gate is open:

1. On the desktop, with a real collection: make an artist page from a group of "No artist yet", and look at Review before **Write**.

## Report

Report the changed files, the new test names and the test counts. Do not commit. The main session reads the diff, runs the checks and commits.

## Result

- Sol built the task. The sheet "Add releases to {artist}" is `GatherPagesSheet` with the flag `releases`. The new function `addReleasesToArtist` in `app.js` calls the route.
- The Astra review found one defect. After **Make an Artist Page**, a failed step did not show the new page in the list. The main session corrected it: `GroupPage` gets `onListChanged`, and the list reloads before the step.
- The main session walk found a defect of task 305: a release with no draft was not in the set of releases with no artist. Task 305a corrects it.

Main session check: the main session read the diff, ran the gate (1,256 Node tests) and examined the screenshots of the visual criteria 1 to 3 in `.studio-dev/task306/shots/`, at 1280 px and 390 px, in Light and Dark. The select menu is open at 390 px. The fit and edge checks give no finding. The main session did criterion 2 again on data with no drafts.
