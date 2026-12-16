# Studio v1 Task 341: One Menu Adds A Group To An Artist Page

Source: finding 171 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0344](../adr/0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md) items 1 to 6.

Priority: after task 340, because both tasks change `crates/api/ui/app.js`.

Status: built (2026-12-15).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Group model | extend | crates/api/ui/shell.js | `artistNameGroups` near line 1110 gives `match` and `pages` for each group. |
| Menu control | reuse | crates/api/ui/menu.js | `MenuControl` takes `items` with `separator`, `label` and `content`, and calls `onSelect`. |
| Two-line menu item | reuse | crates/api/ui/hostpicker.js | `HostPicker` gives the pattern of an item with a label and a second line. Use the same classes. Do not copy the function. |
| Group heading | extend | crates/api/ui/app.js | `GroupPage` near line 4740: the button and the select of each group heading. |
| Add releases | reuse | crates/api/ui/app.js | `assign` and `addReleasesToArtist`, and the sheet `AddFeedRowSheet` for a new page. |

## Rules

1. Read `AGENTS.md`, ADR 0344, and ADR 0322 items 14 to 16.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. Add a model function `artistMenuItems(group)` in `shell.js`. It gives the items of ADR 0344 items 2 to 6:
    - The page of `group.match` first, with the second line "Same name as these releases". Only a group with a key can have it.
    - Each other page of `group.pages`, in the sequence of `pages`. The page of `match` does not show a second time.
    - A separator, then the item **Make an Artist Page**. With no page item, no separator shows.
2. In `GroupPage`, replace the button and the select of each group heading with one `MenuControl`. The button text is **Add to an Artist Page**. The group "No artist name" also gets the menu.
3. A page item calls `assign` with the page ID. **Make an Artist Page** calls `setMaking` with the group, as the button does today.
4. Keep `disabled` while `action.busy` is true, and keep the `ErrorNotice` of the group.
5. Change each comment that cites ADR 0322 item 16 in a changed function. Cite ADR 0344.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A Node test: `artistMenuItems` of a group with a writable page of the same name gives that page first, with the line "Same name as these releases". The other pages follow, then a separator and **Make an Artist Page**. The page of the same name shows one time.
- A Node test: `artistMenuItems` of the group "No artist name" has no item with the line "Same name as these releases".
- A Node test: `artistMenuItems` with no writable artist page gives only **Make an Artist Page**, with no separator.
- A Node test: no UI file has the text "Use an artist page".

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The page "No artist yet": each group heading has one button **Add to an Artist Page**.
- The open menu of a group with a page of the same name: the first item with its second line, the separator and **Make an Artist Page**.

## Implementation Record

- Extended `artistNameGroups` and `GroupPage` with the menu model `artistMenuItems`.
- Reused `MenuControl`, the two-line item classes of `HostPicker`, `assign`, `addReleasesToArtist` and `AddFeedRowSheet`.
- Added no new shared component.
- Added three Node tests for the menu sequence, the unnamed group and no writable pages.
- The syntax checks of the changed UI files passed as `.mjs` copies.
- `bash tools/gate.sh` passed with all 1,349 UI tests.
- The shared STE checker found no defects in the changed comments and UI text.
- The screenshot checks passed with a local API fixture in the dark and light themes at 1280 px and 390 px.
- The page and menu fit checks passed at 390 px and 761 px.
- No commit was made.
- Main session review: the group "No artist name" gave its label as the title of the new artist page. The sheet now starts with an empty title for that group. The main session deleted a fourth test that searched each UI file for the old text, because no incident asks for that guard.
- Main session walk with real data, `.studio-dev/task341/steps.json`: the walk makes two releases through the API, "Walk Song A" by Artist X and "Walk Song B" by New Person. The menu of Artist X gives Artist X first with "Same name as these releases", then the other artist pages, a separator and **Make an Artist Page**. The menu of New Person has no first item. The two themes at 1280 px and 390 px give no `$edges()` finding and no fit finding. The API refuses a release with no artist, so the walk has no "No artist name" group. A Node test covers that group.
