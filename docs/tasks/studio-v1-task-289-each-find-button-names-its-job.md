# Studio v1 Task 289: Each Find Button Names Its Job

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: finding 96 of the [UI findings](../reviews/2026-11-23-ui-findings.md).
Decision: the operator choices of finding 96. [ADR 0298](../adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 16 and 17 give the one result row, which task 279 built.

Status: done. The walk of 2026-12-04 checked visual checks 1 to 3 in Light and Dark, at 1280 px and at 390 px. On 2026-12-05, the agent made the playlist "Night Mix" in the walk data. Then it checked visual check 4 with the server of `91a687f` in WebKitGTK (harness `.studio-dev/hc-1205`, not committed). The tab **Tracks** shows **Find Tracks to Add** on one line, 28 px high, in Light and Dark, at 1280 px and at 390 px.

- Operator choice (2026-12-03, drawing): each button and each sheet title names its job, for example **Find a Label Page**, **Find a Release to Copy**, **Fill From a Feed** with the title "Fill this credit from a feed", **Find Music to Recommend**, **Find Tracks to Add** and **Find a Page for {name}**.
- Operator choice (2026-12-04): the new names are a choice on one field of each sheet. Each ADR item that names the old button gets the new name in place, with an "Operator choice" line. No new ADR, and no consolidation.
- Main session choice (2026-12-04): the names of the table below that the operator examples do not give. The operator can change each of them.

## Names

The button is title case, and the sheet title is sentence case (musicindex ADR 0085 R-CASE-1).

| Place | Sheet | Button or row | Sheet title |
| --- | --- | --- | --- |
| "Add a Credit" and an open credit (`editor.js`) | `FindOneSheet` | Fill From a Feed | Fill this credit from a feed |
| "Add a Support Link" (`editor.js`), and the support link form of a person (`peoplepages.js`) | `FindOneSheet` | Fill From a Feed | Fill this support link from a feed |
| The Nostr key sheet (`editor.js`) | `FindOneSheet` | Fill From a Feed | Fill this Nostr key from a feed |
| A recipient (`values.js`) | `FindOneSheet` | Fill From a Feed | Fill this recipient from a feed |
| The wallet form of a person (`peoplepages.js`) | `FindOneSheet` | Fill From a Feed | Fill this wallet from a feed |
| The credit name form of a person (`peoplepages.js`) | `FindOneSheet` | Fill From a Feed | Fill this credit name from a feed |
| "Add a Person" (`peoplepages.js`) | `FindOneSheet` | Fill From a Feed | Fill this person from a feed |
| "New release" (`app.js`) | `AddFindSheet` | Find a Release to Copy | Find a release to copy |
| A new artist page | `AddFindSheet` | Find an Artist Page | Find an artist page |
| A new label page | `AddFindSheet` | Find a Label Page | Find a label page |
| A new publisher page (role `hosting`) | `AddFindSheet` | Find a Publisher Page | Find a publisher page |
| A new page of the type `publisher` with no role | `AddFindSheet` | Find an Artist or Label Page | Find an artist or label page |
| A new show | `AddFindSheet` | Find a Show to Copy | Find a show to copy |
| A new playlist | `AddFindSheet` | Find a Playlist to Copy | Find a playlist to copy |
| The head of a person with no linked page (`people.js`), and the link step of `FindSheet` | `FindSheet` | Find a Page for {name} | Find a page for {name} |
| The track list of a playlist (`editor.js`) | `PlaylistPickerSheet` | Find Tracks to Add | Find tracks to add |
| "Recommended music" (`editor.js`) | `PlaylistPickerSheet` | ＋ Find Music to Recommend | Find music to recommend |

These texts do not change:

- **Find Another Page** in the role line of a person with a linked page (ADR 0228 item 18).
- The title "Link {name} to a page" of the link step of `FindSheet`.
- The summary line below each row.
- The Add sheet search with `embedded`. It has no title.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Find one sheet | extend | crates/api/ui/pickers.js | `FindOneSheet` and `FindOneForm` get a `title` property in place of the fixed title. |
| Add find sheet | extend | crates/api/ui/app.js | `AddFindSheet` and `MakeFeedForm` take the button and the title from `findLabel`. |
| Add form model | extend | crates/api/ui/addfeeds.js | Holds `MAKE_TYPES`. Add `findLabel(type, role, isRelease)`, which gives `{ button, title }` from the table. |
| Person page model | extend | crates/api/ui/people.js | `findPageButton(profile, pages)` gets a third argument `name` for **Find a Page for {name}**. |
| Person sheets | extend | crates/api/ui/peoplepages.js | `FindSheet`, the link form and "Add a Person". |
| Playlist picker | extend | crates/api/ui/editor.js | `PlaylistPickerSheet` titles, the button of the track list and the row of "Recommended music". |

## Packet 289a: The Names In The UI

Files: `crates/api/ui/pickers.js`, `crates/api/ui/app.js`, `crates/api/ui/addfeeds.js`, `crates/api/ui/people.js`, `crates/api/ui/peoplepages.js`, `crates/api/ui/editor.js`, `crates/api/ui/values.js`, the tests in `crates/api/ui-tests/` that name the old texts, a new test file `crates/api/ui-tests/find-names.test.mjs`, `tools/sheets.json`.

1. `FindOneSheet` and `FindOneForm` take a `title` property. Each caller gives the title of the table. The `h2` shows it.
2. Each `musicindex` row of `PickerLayout` that opens `FindOneSheet` has the title "Fill From a Feed". Its summary does not change.
3. `addfeeds.js` exports `findLabel(type, role, isRelease)`. It gives `{ button, title }` for each `AddFindSheet` row of the table. `MakeFeedForm` uses `button` for the row and for the `musicindex` row of the release form. `AddFindSheet` gets a `title` property and shows it in its `h2`.
4. `findPageButton(profile, pages, name)` gives the label `Find a Page for ${name}` when the person has no linked page. Each caller gives the name of the person. The button of the link step of `FindSheet` and the title of its search step use the same words.
5. `PlaylistPickerSheet` shows "Find music to recommend" with `wholeFeeds` and "Find tracks to add" without it. The button of the track list is **Find Tracks to Add**. The row of "Recommended music" is "Find Music to Recommend".
6. Each comment that names the old button names the new one.
7. `tools/sheets.json` gives the new sheet titles.

## Packet 289b: The Names In The Documents

Files: the current ADRs in `docs/adr/` that name "Find on Music Index", the guides `docs/user-guide/add-feeds.md`, `value-routes.md`, `people.md`, `edit-album.md`, `nostr-keys.md` and `playlists.md` when it names the old texts.

1. In each current ADR, each item that names the old button or sheet title gets the name of the table, in place. The item gets one line below it: "Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name." An ADR title, a link text, a context section and an alternative keep their words.
2. Do not change a file in `docs/archive/`.
3. Each guide names the new button and the new sheet title.

## Acceptance Criteria

Mechanical:

1. `find-names.test.mjs` reads each file in `crates/api/ui/` and finds no string "Find on Music Index". Its failure message names finding 96, task 289 and the fix: use the name of the job from the table of task 289.
2. `findLabel` gives the button and the title of each `AddFindSheet` row of the table.
3. `findPageButton` gives "Find a Page for Ada" for a person with the name "Ada" and no linked page, and "Find Another Page" for a person with a linked page.
4. A source test finds the title property in each `FindOneSheet` caller, with the title of the table.
5. The casing test passes for each new button label.
6. The workspace tests, the Node tests, `cargo clippy` and `cargo fmt --check` pass. The ADR link check passes.
7. `grep -rn "Find on Music Index" docs/adr docs/user-guide` gives only titles, link texts, context sections and alternatives.

Visual:

1. "New release" shows the row **Find a Release to Copy**, and its sheet has the title "Find a release to copy".
2. "Add a Credit" shows **Fill From a Feed**, and its sheet has the title "Fill this credit from a feed".
3. The head of a person with no linked page shows **Find a Page for {name}**.
4. A playlist shows **Find Tracks to Add**. Light and Dark, at 1280 px and at 390 px. The longer labels do not wrap into a second line at 390 px.

## Constraints

- No feed rule in the UI (ADR 0065).
- Change no behavior. Only the texts and the `title` properties change.
- A delegate does not commit. The main session reads the diff, runs the checks and commits.
- Write prose in Simplified Technical English by `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
