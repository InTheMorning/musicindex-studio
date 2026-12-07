# Studio v1 Task 307: The User Guide Follows rc.37

Decision: no new rule. The pages describe the UI of 0.1.0-rc.37 and of `HEAD`. [ADR 0188](../adr/0188-the-readme-is-a-landing-page-for-an-artist.md) item 7 gives the link test. [Task 301](studio-v1-task-301-the-user-guide-follows-rc36.md) used the same method for rc.36.

Status: done. ChatGPT (`gpt-6.1-terra -e medium`) changed 4 pages. The main session corrected one sentence.

## Problem

Task 301 made the guide follow rc.36. After it, tasks 302 to 306 changed the UI for [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md). No guide page tells the user about these changes:

- Task 302, deep folders (ADR 0322 items 1 to 4): the folder search stops at a depth of 6 folders. A notice names each deeper folder that Studio did not search.
- Task 303, a closed node (ADR 0322 items 23 to 25): a keysend recipient on a closed node gets a warning. No payment gets to that node.
- Task 304, feed files with the same GUID (ADR 0322 items 5 to 12): in the list of found feeds, a row of a group has the mark "Same GUID". The user can select only one file of a group. Overview has a notice row for collection feeds with the same GUID.
- Tasks 305, 305a and 306, one artist for many releases (ADR 0322 items 13 to 22): the list "No artist yet" groups its releases by artist name. The user can add the releases of a group to one artist page in one step.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| User guide pages | extend | docs/user-guide | The pages stay. Each change adds to or corrects the text of a page. |
| Guide index | reuse | docs/user-guide/README.md | It lists each page. Change it only when a page title changes. |
| Link test | reuse | crates/api/ui-tests | The test of ADR 0188 item 7 refuses a broken relative link. |

## Changes

1. Read ADR 0322 and the "Work" sections of tasks 302, 303, 304, 305 and 306 in `docs/tasks/`.
2. For each change in the list of the section "Problem", find the UI strings in `crates/api/ui/`. Copy each string from the code with no change.
3. Find the guide page that owns the task of the user. These pages are possible owners:
   - Deep folders and the "Same GUID" mark: `add-feeds.md`.
   - The Overview notice rows and "No artist yet": `find-your-way.md`.
   - Add releases to an artist page: `artist-and-label-feeds.md`.
   - The closed node warning: `value-routes.md`.
   If the code shows that a different page owns the task, use that page and say why in the report.
4. Add the necessary text in the section of the page that owns the task. Keep each added text short. Keep the structure of each page. Do not add a page.
5. Do not change a sentence that these changes do not make incorrect. Do not change `README.md` of the repository, `docs/adr/` or code.

## Constraints

- Write in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Keep RSS words out of the guide text where the app does not show them. "GUID" is permitted where the UI shows it.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- `tools/node --test crates/api/ui-tests/` passes. It includes the link test of ADR 0188 item 7.
- `python3 ~/.agents/skills/asd-ste100/scripts/ste_lint.py --check --no-heuristics` gives no new error in a changed paragraph, except for UI names and established feed terms.
- Each bold UI name in a changed sentence is a string in `crates/api/ui/`. The main session checks this with `grep`.
- `grep -n "Same GUID\|No artist yet" docs/user-guide/*.md` gives one line or more for each string.

Visual: none. The guide has no new image.

## Report

Give the list of changed pages, the UI string that each added text uses with its file and line in `crates/api/ui/`, and `git status --short`.
