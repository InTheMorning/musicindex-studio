# Studio v1 Task 301: The User Guide Follows rc.36

Decision: no new rule. The pages describe the UI of 0.1.0-rc.36 and of `HEAD`. [ADR 0188](../adr/0188-the-readme-is-a-landing-page-for-an-artist.md) item 7 gives the link test. Task 222 used the same method for rc.30.

Status: Done. ChatGPT (`gpt-6.1-terra -e medium`) changed 19 pages.

The main session examined the diff against the code and corrected these passages: the Overview section of `find-your-way.md` (tiles in groups, **Search the collection**, the filters), the menu **⋯** of the notice in `announcements.md`, the mark **Changed outside Studio** in `release-files.md`, and the menu **More** in `artist-and-label-feeds.md`.

Results of the three doubtful findings: Overview has no sort, but the People page has one. **Read Again** stays on a feed that Studio cannot edit, and an editable feed has **Refresh**. An album has the group **Artist and label**, and a playlist keeps the section "Linked artist and label pages".

## Problem

The UI changed after rc.30, and many pages of `docs/user-guide/` use the earlier names. Examples: the start page is **Overview**, not "Releases". The name of the tab "Value Routes" changed to **Payments**. No page has a tab "Issues" (ADR 0302 item 19). The role "Hosting" shows as **Publisher**.

An audit on 2026-12-06 compared each page with the code of `HEAD` (`c0b684d`). Its results are in `.studio-dev/docs-audit-1206/findings-a-full.md` and `.studio-dev/docs-audit-1206/findings-b-full.md`. Git ignores that folder.

The main session examined some findings. These three findings are doubtful, and the code must prove them before a change:

- `find-your-way.md:31`: the audit says that the sort was removed. `crates/api/ui/shell.js:1144` gives the sort names "Newest", "Oldest", "A to Z" and "Z to A" at `HEAD`. Find where Studio shows the sort.
- `add-feeds.md:77`: the audit says that **Read Again** became **Refresh** in the menu **⋯**. `crates/api/ui/app.js:2581` gives **Read Again** at `HEAD` on the page of a feed that Studio cannot edit. Find the page that the guide sentence describes.
- `artist-and-label-feeds.md:82`: the audit says that the group "Artist and label" replaced the section "Linked artist and label pages". `crates/api/ui/editor.js:3458` gives the section at `HEAD`. Find which page shows it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| User guide pages | extend | docs/user-guide | The pages stay. Each change corrects the text of a page. |
| Guide index | reuse | docs/user-guide/README.md | It lists each page. Change it only when a page title changes. |
| Link test | reuse | crates/api/ui-tests | The test of ADR 0188 item 7 refuses a broken relative link. |

## Changes

1. For each finding in the two audit files, examine the code at the given line. Use only a finding that the code confirms. Ignore a finding that the code does not confirm, and list it in the report.
2. Correct the page text. Use the UI strings exactly as the code gives them. Keep the structure of each page. Do not add a page.
3. For a finding of the class "large omission", add the necessary steps in the section of the page that owns the task. Keep each addition short.
4. When a confirmed finding names an old UI name, search the full page for the same old name, and correct each occurrence.
5. Do not change a page that is not in the findings. Do not change `README.md` of the repository, `docs/adr/` or code.

## Constraints

- Write in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Keep RSS words out of the guide text where the app does not show them.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- `tools/node --test crates/api/ui-tests/` passes. It includes the link test of ADR 0188 item 7.
- `python3 ~/.agents/skills/asd-ste100/scripts/ste_lint.py --check --no-heuristics` gives no new error in a changed paragraph, except for UI names and established feed terms.
- Each bold UI name in a changed sentence is a string in `crates/api/ui/`. The main session checks this with `grep`.
- `grep -n "Value Routes\|\*\*Releases\*\*\|\*\*Issues\*\*\|\*\*Hosting\*\*" docs/user-guide/*.md` gives no line that describes a current UI name.

Visual: none. The guide has no new image.

## Report

Give the list of changed pages, each finding that the code did not confirm, and `git status --short`.
