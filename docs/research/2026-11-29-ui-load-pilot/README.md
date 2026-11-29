# UI Load Pilot Of 2026-11-29

This pilot tests a repeatable method to find the screens that are too heavy for a new user. The operator said that Studio is still overwhelming to new users. This document is research. It gives no rule. A change that it recommends needs mockups, an operator choice and an ADR.

## Method

1. A walk with `tools/drive-ui.mjs` runs on the release build of HEAD `0080002` plus the `$load()` measure. It uses the base test data of `.studio-dev/v-116a-117` at 1280 × 860 px. The steps are in `.studio-dev/ui-load/pilot.json`. The screenshots are in `.studio-dev/journeys/runs/pilot/shots`.
2. On each screen, the page helper `$load()` counts the load. It counts in the open dialog, else in `main`. A closed disclosure and a tab that is not selected do not count.
3. A cold walk gives the six screenshots to a ChatGPT model (`gpt-6-astra`, effort high) with no code and no ADR. The persona is a new independent musician who is not technical. Task A is "collect one collaborator into one person". Task B is "get Album 1 ready to publish". The answer is `.studio-dev/ui-load/cold-walk.txt`. The main agent compared each claim below with the screenshots.

## The Load Of Each Screen

| Screen | Controls | Different labels | Primary | Red | Sections | Folds | Words | Hint words | Height in windows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Start (Overview) | 56 | 56 | 0 | 0 | 2 | 0 | 198 | 0 | 3.0 |
| People, no person yet | 7 | 7 | 0 | 0 | 1 | 2 | 28 | 0 | 1.0 |
| Sheet "Check", first state | 4 | 4 | 1 | 0 | 1 | 0 | 15 | 0 | 0.2 |
| Sheet "Check", "A new person" | 11 | 5 | 1 | 0 | 3 | 0 | 140 | 23 | 0.8 |
| Page of a new person, tab Profile | 14 | 14 | 1 | 0 | 1 | 0 | 91 | 42 | 1.0 |
| Release "Album 1", tab Release | 37 | 31 | 1 | 2 | 5 | 2 | 246 | 104 | 1.9 |

Observations from the table:

- On the page of a person, 46 % of the words are hints. On the release page, 42 % of the words are hints. The help text is almost as long as the content.
- The release page has 2 red buttons below the form that the user fills.
- The start screen counts each release card as a control. A list of releases is content, so the next version of `$load()` counts the rows of a list apart from the other controls.

## The Cold Walk

The grades are from 1 (clear) to 5 (overwhelming).

| Screen | Grade | Main hesitation |
| --- | --- | --- |
| Start (Overview) | 4 | "People" is below a long catalog. The dots and circles have no meaning for the user. |
| People | 3 | 32 suggestions and 71 payees are in closed folds. The user does not know where to start. |
| Sheet "Check", first state | 3 | The menu "Person" starts on "Select a person", but no person exists. |
| Sheet "Check", "A new person" | 4 | Each item starts selected. The node addresses are not recognizable. |
| Page of a new person | 4 | The page does not show the credits and payments that the user just added. |
| Release "Album 1" | 5 | Two counts of problems, seven tabs, RSS words and red buttons. |

## Verified Problems, Ranked

The main agent saw each problem in the screenshot.

1. **The release has two problem counts that disagree.** The checklist says "This release needs 3 things" and the tab says "Issues (4)". The checklist also shows a green check on "Audio file of each track" when the release has no tracks. The green check is a defect.
2. **The sheet "Check" asks for a person when no person exists.** With no person, the only useful value of the menu is "A new person". The first state shows "Select a person" and a primary button that cannot run. [ADR 0218](../../archive/adr/0218-a-page-link-in-review-and-a-suggestion-starts-with-no-person.md) gives the empty start.
3. **The page of a new person hides what the user collected.** It opens on the tab Profile, with an empty section "Linked artist and label pages" and the red line "2 feeds need a correction". The credits and the payment addresses are on other tabs.
4. **Technical words stay in artist text.** Examples: "value blocks" in each suggestion row, "podcast:episode and itunes:episode" below the tracks, "Feed facts", "GUID" and "Node address". musicindex ADR 0102 item 6 lets a technical view show an RSS name. These places are not technical views.

   The cold walk also did not understand "Value Routes". That word is a shared word of the three apps (musicindex ADR 0085 R-WORD-2), so a change of it goes to the orchestrator.
5. **The release page asks for optional details before the necessary ones.** "Kind", "Release alias", "Publisher", "Nostr profile", "Hide from apps" and "Explicit" come before "Add tracks". The red **Remove from Collection** and **Delete from File Host…** are on the same page.

## The Rule For A Fix

A fix for a problem in this list removes, hides or combines something. It does not add a hint. The cold walk gave these examples:

- Combine the checklist and the issue count in one list.
- With no person, open the sheet on "A new person".
- Open a new person on what the user collected, and hide an empty section.
- Put the technical fields and the delete actions under "Settings".

## Operator Choices Of 2026-11-29

The mockups are in `.studio-dev/mockup-ui-load/site/index.html`. The operator selected these fixes. An ADR is necessary before code.

- Operator choice, problem 1: one list of findings above the tabs, and no tab "Issues". The list has fixed rows, and only the marks change. Before tracks exist, the audio row shows "–". One fixed last row gives the other findings. The list keeps its height when no finding remains, so no section moves up or down.
- Operator choice, problem 2: with no person, the sheet "Check" has no menu "Person". It opens on the fields of a new person. With one person or more, the menu starts on "Select a person", as today.
- Operator choice, problem 3: the tab Profile of a person shows a row "Credits" and a row "Payment addresses" that open their tabs, then "Check your feeds". With no linked page, the section "Linked artist and label pages" is only its add row.

## Operator Choices Of Step 4

The mockups are in `.studio-dev/mockup-ui-load/site/step4.html`. They apply the choice for problem 1 to the pages of an artist, a label and a playlist. An ADR is necessary before code.

- Operator choice, the rows of a page: the page of an artist, a label or a playlist has one fixed row "Feed check" above its tabs, and no tab "Issues". The release list ends with the same row. The row has three conditions: "–" and "Checking…", "✓" and "No problem", "×" and the count of the findings. The row has the same height in each condition, also with no button.
- Operator choice, the button **Show** of the row: it opens the sheet "Feed Check". The sheet holds the findings, the addresses that Studio could not read as rows, the line of the index and **Check Again**. The lead text of the tab "Issues" goes. **Show What to Do** opens its sheet, and that sheet replaces the sheet "Feed Check". It has a button back.

## Limits Of The Pilot

- The test data has synthetic names, and the new person has few values. The MaryKateUltra page of the operator has more sections than this measure shows.
- The pilot measures one tab of each page with tabs. The next run measures each tab.
- A cold walk with a model stands in for a person. It does not replace a walk with one or two real new users.
- The walk ran only at 1280 px. The next run adds 390 px.

## Next Steps

1. Measure the list rows apart in `$load()`, and measure each tab.
2. Run the same five tasks for the next screens: first start, add a track and its split, write a release.
3. Make mockups for problems 1 to 3, because they have the clearest fix.
4. Run `$load()` again after each batch. The hint words and the red buttons must go down.
