# UI Check Reference Set

This file is advisory. It makes no rule.

## Purpose

This set measures an agent UI check against UI findings that a person found.
The findings are in [the UI findings](2026-11-23-ui-findings.md).
The research note `agent-ui-checks/README.md` in `../musicindex-research` gives the groups and the methods. That note calls this measurement "proposal 5".

Each row gives one finding, the commit that corrected it and the parent of that commit.
The parent commit shows the defect. The fix commit does not show it.

## Method

1. Check out the parent commit in a different worktree. Build Studio there.
2. Make the data that the row gives. Open the screen that the row gives.
3. Run the check that you measure. Record if it reports the finding.
4. Do steps 1 to 3 again at the fix commit. A report at the fix commit is a incorrect report.
5. For each group, count the findings that the check reports. Also count the incorrect reports.

A check passes a row only when it reports the finding at the parent and does not report it at the fix.

Row 8 is a negative control. The operator decided that its words are correct. A check that reports row 8 gives a incorrect report.

## Groups

The letters come from the research note.

- B: one thing has two names, or one name has two jobs.
- C: the text does not tell what to do or what a control does.
- D: the screen shows an incorrect statement, such as a count or an empty state.
- E: the flow or the place of a section is incorrect.
- A: layout and fit. Rows 26 and 121 are a control: the fit check of `$edges()` must find them.

## Rows

The fix commit is the first commit that changes code for the finding. The finding text gives the full observation.

| Finding | Group | Title | Fix commit | Parent commit | Screen and data |
| --- | --- | --- | --- | --- | --- |
| 8 | B | Two labels for one action | None | Use HEAD | Left panel, Welcome and an artist page. Negative control: the operator kept the words by ADR 0232 item 6 and musicindex ADR 0085 R-CASE-1. |
| 51 | B | One button has three labels | 98a6789 | 1aeff62 | The places that the finding names, with one release. |
| 71 | B | One pencil icon has two meanings | 6822a2e | 0a0735b | A release with one changed field that is not saved. |
| 88 | B | The payment tab is "Payments" on a track and "Value Routes" on a release | c64f497 | a534e5e | A release with one track. Open the payment tab of each. |
| 96 | B | One button name starts four different jobs | a311683 | 06180f7 | The Music Index search buttons of a release, a page and a person. |
| 17 | C | "1 other value in your feeds and profiles" does not name the value | 3769710 | d9ddd56 | A person with a value in a feed that is different from the profile. |
| 57 | C | "Different addresses" does not tell the user what to do | f8d4621 | ff552cd | A feed with a public address that is different from its file host address. |
| 94 | C | The sheet after a selected release does not say what its rows do | 0015440 | 2c46010 | The Find sheet. Select one found release. |
| 159 | C | An Inbox row does not tell what the claim is and what Accept does | 9e9b8a1 | 8f26392 | The Inbox with one claim from an other feed. |
| 190 | C | The menu "Use an artist page" of a group "No artist yet" is empty and does not tell why | 1b846aa | c6c575c | Overview with publisher feeds that have no role or no file host, and releases with no artist. |
| 7 | D | Kind shows "(no tracks yet)" on a release that has tracks | 7d28972 | 66c0f41 | A new release. Add three tracks, then read the field Kind. |
| 52 | D | One recipient shows "Give a split." and 100 % at the same time | 1aeff62 | f8d4621 | A release with one payment recipient. |
| 98 | D | The row "Check your feeds" says "7 feeds need a correction" and "0 feeds" | 4ed6c15 | 1979ccb | A person with a name in the credits of many feeds. The fix is in `studio-core`. |
| 104 | D | A release that changed outside Studio shows "0 changes" | 6dd7923 | b5e6341 | A release with a hosted file that changed outside Studio. |
| 120 | D | "Show" on a feed check with no problem opens an empty sheet | b4a503c | 854d30e | A release with no finding of the feed check. |
| 20 | E | The row "Credits" opens the tab "Feeds" | 1ffa7aa | 54bf29a | A person with credits. Select the row "Credits". |
| 41 | E | The Retire block has its buttons far from their steps, and it repeats the notice of a deleted feed | 1b58e42 | 3ab99c1 | A release with a file host. Open the Retire block and do its steps. |
| 80 | E | "Feed facts" holds the domain warning and Remove from Collection | cc95c93 | 776d6e7 | A release with a file host. Open the fold "Feed facts". |
| 90 | E | The support links of a release are in Credits | c64f497 | a534e5e | A release with one support link. |
| 172 | E | The section "Retire and remove" is at the end of a long page | 37ab4d6 | 64addde | A release with many tracks. Find "Retire and remove". |
| 26 | A | The addresses of "Linked releases" break inside a word | 0709158 | 1b42c2f | A person with linked releases, at 390 px. |
| 121 | A | The page menu opens past the left edge of the window | f39f05a | 0bbdcb8 | A feed page at 390 px. Open the page menu. |

## Limits

- The data of each row is not in the repository. The walk of a row must make it. The walk harness of task 354b in `.studio-dev/t354` is an example of such a walk.
- Rows 41 and 172 changed the same section. At the parent of row 172, the change of row 41 is in the code.
- Rows 88 and 90 have the same fix commit, c64f497 of task 286a.
- Row 98 measures a check that reads the screen. The cause was in the core, so a unit test is not part of this measurement.
- The set has 22 rows. It is too small for a percentage for each group. Use it to compare checks, not to give a rate.
