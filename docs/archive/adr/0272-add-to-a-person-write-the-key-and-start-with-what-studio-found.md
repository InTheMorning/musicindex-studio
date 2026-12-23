> Archived: superseded by [ADR 0379](../../adr/0379-the-page-of-a-person.md) on 2026-12-23. ADR 0379 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0272: Add To A Person, Write The Key, And Start With What Studio Found

- Status: Superseded by ADR 0379
- Date: 2026-11-29
- Changed by: [ADR 0374](../../adr/0374-interface-components.md) item 71, on 2026-12-23. It restates the change of the archived [ADR 0274](0274-a-text-names-a-music-feed-a-release.md) item 4, on 2026-11-29. Item 10: the row "Credits" says "the release" for one feed with a channel credit, and "N releases" for more than one.
- Owner: operator
- Accepted: 2026-11-29 by the operator, through the questionnaire with mockups. The operator selected these fixes:
  - Finding 14: the button **Write the Key in N Credits…** in "Where this person is".
  - Finding 19: the labels **Add to {name}** and **Remove from {name}**.
  - Problem 2: no menu "Person" when no person exists.
  - Problem 3: a tab Profile that shows what Studio found.
- Technical choices: the main session selected items 4, 9 and 10. The operator did not receive them as a question.
- Bar: crosses modules (the view models of the UI and the sheet "Correct the Feeds" of the core), and an agent can make the opposite choice by mistake. Without this record, an agent can put the key button on the row of "More from your feeds", which goes away after **Add**.
- Changes: [ADR 0270](0270-people.md) items 38, 39, 44, 55, 59, 61, 96 and 97.
- Changes: [ADR 0140](0140-a-credit-name-shows-where-it-is-used.md) item 5, for the label and the style of the button.
- Changes: [ADR 0226](0226-the-typed-start-folder-the-program-name-the-root-order-and-person-tabs.md) item 9, for the tab Profile.
- Changes: [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md) items 2 and 3, for a person with no linked page.
- Uses: [ADR 0332](../../adr/0332-people.md) items 64 to 73 for "Correct the Feeds". [ADR 0373](../../adr/0373-editor-pages-and-fields.md) for the entries.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 14 and 19. [UI load pilot](../../research/2026-11-29-ui-load-pilot/README.md), problems 2 and 3.

## Context

- On 2026-11-29, the operator made the person MaryKateUltra. After **Add** on a credit in "More from your feeds", the feeds still have no key. No button on the page offers the next step (finding 14).
- **Add** and **Remove** do not tell that they change the person and not the feed. The red **Remove** looks like a removal from the feed (finding 19).
- The UI load pilot found two more problems. With no person, the sheet "Check: {name}" starts on "Select a person" with a primary button that cannot run (problem 2). A new person opens on the tab Profile, with an empty section and a red line. The credits and payments that the user added are on other tabs (problem 3).
- The rule for these fixes: remove, hide or combine. A fix adds no hint.
- Finding 12 (one list of Nostr keys) changes the data of a person and needs a migration. It is not part of this ADR, and a separate ADR gives it.
- The mockups are in `.studio-dev/mockup-one-person/shots` and `.studio-dev/mockup-ui-load/shots`.

## Decision

### The Button Words

1. The credit row and the payee row of "More from your feeds" have **Add to {name}** in place of **Add**. This changes ADR 0270 item 55. **Correct the Feeds** and **Add Anyway** of a row with the key warning do not change.
2. Each row of the fold "Credited as" has **Remove from {name}** in place of **Remove**, with the normal button style. The removal does not change. It changes no feed. This changes ADR 0140 item 5.
3. `{name}` is the nickname of the person, else its name (ADR 0332 item 92). On a narrow screen, the label can go to a second line.

### The Key In The Credits Of A Feed

4. "Where this person is" can show a place with a credit of the person that has no key. The line of that place ends with "no Nostr key". This changes ADR 0270 item 61.
5. When the person has one or more keys, an entry with such a credit has **Write the Key in N Credits…** (primary). It comes before **Open the {release word}**. N is the number of credits of the person in that feed that have no key. This changes ADR 0270 item 59.
6. The button opens the sheet "Correct the Feeds: {name}" of ADR 0332 item 71 for that one feed. Only the change "Nostr key" starts selected. The review of the write stays.

### A Suggestion When No Person Exists

7. When the collection has no person, the sheet "Check: {name}" has no menu "Person". It opens in the state of "A new person" (ADR 0332 item 42), with the field "Name", the menu "Link to an artist or label page", the items, **Make the Person** and **Hide This Suggestion**. This changes ADR 0270 items 38, 39 and 96.
8. With one person or more, the sheet keeps the menu "Person", and the menu starts as ADR 0332 items 39 and 96 give.
9. The sheet "Add to a Person: {name}" of a payee follows items 7 and 8. This changes ADR 0270 item 97.

### The Tab Profile

10. The tab Profile of the page of a person starts with one group of three navigation rows. The rows always show:
    - "Credits", with a summary of the credits of the person in the feeds, for example "Host on 21 tracks of 1 feed". With no credit, the summary is "No credits yet". The row opens the tab Credits (ADR 0277 item 93).
    - "Payment addresses", with the number of addresses of each type, for example "2 node addresses". With no address, the summary is "No payment address yet". The row opens the tab Payment.
    - "Check your feeds", as ADR 0332 item 63 gives.
11. Then the tab has "Linked artist and label pages". This sequence changes ADR 0270 item 44 and ADR 0226 item 9 for the tab Profile.
12. With no link, the section "Linked artist and label pages" is only its add row: it has no heading, no hint and no empty line. With one link or more, the section has its heading, its hint and its rows. This changes ADR 0132 items 2 and 3.

## Alternatives Considered

- Finding 14: the button on the row of "More from your feeds". Not selected by the operator: that row goes away after **Add**.
- Finding 19: **Link** and **Unlink**. Not selected. "Link" means the link to an artist or label page (ADR 0146 item 1).
- Problem 2: keep the menu and start it on "A new person". Not selected by the operator. The menu has only one useful value.
- Problem 3: open a new person on the tab Feeds. Not selected by the operator. The credits that Studio found are then below the fold of the screen.

## Consequences

- The page tells which credits have no key, and one button writes the key through Review.
- A new user with no person makes the first person in one step.
- A new person opens on what Studio found. The tab Profile has the same height for each person with no linked page.
- Finding 12 stays open: a key typed in **Add a Credit Name** is not yet in the key list of the person.

## Non-Goals

- A change of the data of a person, or of the matches of a suggestion.
- A key change in a feed without Review.
- The findings 12, 13, 15, 16, 17 and 18. They are open in the findings file.

## Acceptance Criteria

Mechanical:

- A Node test: the view models give the labels of items 1 and 2, with the nickname, else the name. The rows are the row of "More from your feeds" and the row of the fold "Credited as". The fold button has the role normal.
- A Node test: the line of a place with a credit of the person with no key ends with "no Nostr key" (item 4).
- A Node test: the entry model gives **Write the Key in N Credits…** with the correct N only when the person has a key (item 5).
- A Node test: the action of the button of item 5 gives the sheet "Correct the Feeds" for that one feed, with only "Nostr key" selected (item 6).
- A Node test: the model of the sheet "Check: {name}" with no person gives no menu "Person" and the state "A new person" (item 7). With one person that has no match, the menu is on "Select a person". With a person that matches, the menu is on that person (item 8). The sheet of a payee gives the same states (item 9).
- A Node test: the model of the tab Profile gives the three rows with their summaries and their target tabs, also with no credit and no address (item 10). The rows come before "Linked artist and label pages" (item 11).
- A Node test: the section model with no link gives only the add row (item 12).
- `$load()` runs again on the tab Profile of the new person of the pilot walk (`.studio-dev/ui-load/pilot.json`). The hint words are fewer than 42.

Visual, by the main session:

- "Where this person is" with the button of item 5, the fold "Credited as", the sheet "Check: {name}" with no person and the tab Profile, at 1280 px and 390 px, in Light and Dark. The connection of each button to its sheet or tab works in the UI.

Human, by the operator:

- On the page of a person with a key, **Write the Key in N Credits…** opens the sheet with only "Nostr key" selected, and Review writes the key.
