> Archived: superseded by [ADR 0381](../../adr/0381-the-start-and-the-add-pages.md) on 2026-12-23. ADR 0381 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0338: The Welcome Page And The First Steps

- Status: Superseded by ADR 0381
- Date: 2026-12-13
- Owner: operator
- Accepted: 2026-12-13 by the operator, through the questionnaires with drawings of UI findings 178 and 179 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The mockup canvas "Welcome and file host mockups" (a private claude.ai artifact, version 19) shows rows 1 and 2.
- Consolidation: ADR 0260 had three "Changed by" lines. This ADR restates each live rule of ADR 0260 with each change, and then adds the decisions of findings 178 and 179. The Item Map gives the source of each item.
- Technical choices: the main session made each choice that the drawings do not give. Item 14 names it.
- Supersedes: [ADR 0260](0260-the-welcome-page-and-the-first-steps.md), The Welcome Page And The First Steps.
- Changes: [ADR 0337](0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) items 1 to 6. Items 6 to 9 of this ADR replace them. ADR 0337 items 7 and 8 (the menu control and the arrow keys) do not change.
- Uses: [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 1 to 9 for the file host picker, the types and the form of each type, and item 22 for the folder layout of a new file host. [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) items 5 to 15 for a file host with no public address.
- Uses: [ADR 0164](0164-the-releases-of-a-publisher-feed-have-an-add-row.md) item 3 for the link of a new release. [ADR 0212](0212-the-add-pages.md) for "Add tracks" and the feed file name. [ADR 0020](0020-first-run-asks-one-question.md) items 3 to 15 and [ADR 0297](0297-find-on-music-index-in-an-add-form.md) items 2 to 4 for the search of "My music is online already".
- Uses: [ADR 0383](../../adr/0383-catalog-and-overview.md) items 27, 109 and 110 for Overview and the roles. [ADR 0385](../../adr/0385-collections-and-account-transfer.md) for the import. [ADR 0369](../../adr/0369-review-and-write.md) for the first write. [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) item 139 for the menu control.

## Context

- ADR 0260 gave the label sheet two steps and the publisher sheet three step names. The code of the publisher sheet has two steps only, so its third name does not become the current step (finding 178).
- Step 2 of the start sheet showed five large type rows with no connected file host. With a connected file host, it showed a dropdown, and **Connect a New File Host** opened the same rows below it. The step was long, and it looked different in the two cases (finding 179).
- ADR 0339 gives one file host picker for each place that selects a file host. Step 2 uses it.

## Decision

### The Welcome Page

1. A user with no feed in the collection sees the page "Welcome to Studio" in the place of an empty Overview. A user with one feed or more sees Overview.
2. The Welcome page has the text "Studio publishes your music so that every music app can play it. What do you want to start with?" It has two groups of large rows, each with an icon, a title, one line and `›`:
    - "I make music": "Start with your artist page. Your releases go on it." It is the primary row.
    - "I run a label": "Start with your label page. Your artists and releases go on it."
    - "I publish music for other artists": "Start with your publisher page. The artists and labels that you publish go on it."
    - In a second group, "My music is online already": "Find your artist or releases, and bring them into Studio." It opens the search of ADR 0297 items 2 to 4.
3. Below the groups, the line "Moving from a different computer or server? Import an Account" opens the import of ADR 0262, where the shell permits it. The line "Moving from MSP 2.0? Import the Backups" opens the MSP 2.0 import.

### The Start Sheet

4. Each sheet has a step line at the top. The steps are:
    - Musician: "Your name", "Where it lives".
    - Label: "Label name", "Where it lives", "Your first artist".
    - Publisher: "Your name", "Where it lives", "Your first artist or label".
5. Step 1 asks for the name ("Artist name", "Label name" or "Your name") and an optional picture. The musician sheet has the hint "A band is one artist. Add the members later, in People."
6. Step 2, "Where it lives", has the text "Studio does not keep your music. It puts your {artist page, label page or publisher page} and your songs on a file host that you choose. You can move them later." Step 2 always shows, also with a connected file host. The user cannot make the first page without a file host.
7. Step 2 has one dropdown with the label "File host". It is the picker of ADR 0339 items 1 to 4, with two groups:
    - "Your file hosts", with each connected file host.
    - "Add a new one", with each type of file host of ADR 0339 item 5.

    With no connected file host, only the group "Add a new one" shows. The row **Connect a New File Host** and the type rows below the dropdown are not in the step.
8. The value at the start is the first connected file host. With no connected file host, it is the first type of ADR 0339 item 5: "Upload it yourself" on the desktop and "Try it here (temporary)" on a server.
9. When the user selects a type, the form of that type shows below the closed dropdown (ADR 0339 items 6 to 9). The form has no button of its own. The primary button of the step connects the file host, and then continues. When the user selects a connected file host, only the buttons show below the dropdown. The start sheet does not show the select "Folder layout". A new file host gets the start value of ADR 0339 item 22.
10. The primary button of step 2 is **Make the Page** on the musician path, and **Next** on the label and publisher paths. A connection that fails shows its error in step 2, and the sheet stays at step 2.

### Step 3

11. The label sheet has step 3, "Your first artist". It has the text "Which artist releases music on {label name}?", the field "Artist name" and the hint "Their page goes on the same file host. Add more artists later." The buttons are **Back**, **Skip for Now** and **Make the Pages**.
12. The publisher sheet has step 3, "Your first artist or label". It has the text "Who do you publish first?", the select menu "This is" with "An artist" and "A label", and a name field. The label of the name field is "Artist name" or "Label name", from the select. The hint is "Their page goes on the same file host. Add more later." The buttons are the same as in item 11.
13. **Make the Pages** makes two publisher feeds as drafts on the file host of step 2: the page of the sheet, and the page of step 3 below it. The second page is made in the same way as the row "Add an artist" or "Add a label" of a new page makes it (ADR 0345 items 109 and 110). **Skip for Now** makes only the page of the sheet. **Make the Pages** stays off while the name field is empty.
14. The core makes each feed with the role `artist`, `label` or `hosting`. The sheet uses the route of the form that makes a feed. Studio writes nothing. Each feed file gets its start value from its name (ADR 0212 item 10).

    Technical choice: the two pages of item 13 are two calls of that route, the page of the sheet first. When the second call fails, the first page stays, and the sheet shows the error with **Try Again**.

### The New Page

15. After the sheet, the page of the sheet opens. The toolbar shows the draft status and **Review**, as on each editor page. The page has one large first-step row at its top. The rows of each path are:
    - Musician: "Add your first release", with "Drop the songs in. Studio reads their names and order, and makes the release page." and the button **Add a Release**.
    - Label: "Add an artist" and "Add a release" (ADR 0345 item 110).
    - Publisher: "Add an artist" and "Add a label" (ADR 0345 item 109).
16. **Add a Release** opens "Add tracks" of ADR 0212 for a new release of this artist. Studio links the new release to the publisher feed, and the page of the new release opens (ADR 0164 item 3). The first write of the pages and the release goes through Review (ADR 0007).

### Words

17. The first steps use the words "artist page", "label page", "publisher page", "release" and "file host". They do not use the word "feed". The Add feeds page, the settings and the details keep the word "feed".
18. The Welcome page replaces the question of the first-run wizard, "Do you already have a feed?", and its page "Welcome" (ADR 0020 items 1 and 2). A new user goes from the library folder, or from the sign-up on a server, to the Welcome page. "My music is online already" uses the same search as the answer "Yes" of ADR 0020, and ADR 0020 items 3 to 15 apply to it.

## Consequences

- The label path and the publisher path make the first two pages in one sheet. The step line of each path names only the steps that the sheet has.
- Step 2 has the same short form with and without a connected file host.
- ADR 0337 keeps only the menu control and the arrow keys.

## Non-goals

- A write with no Review.
- A first release in the sheet. "Add your first release" stays a row of the new artist page, because a release needs the full page "Add tracks" (finding 178, choice 3).

## How This Decision Is Checked

Mechanical. `crates/api/ui-tests/welcome.test.mjs` examines these items:

- The Welcome page for an empty feed list, and Overview for a list with one feed (item 1).
- The step names of each path (item 4).
- The model of step 2: with no connected file host, only the group "Add a new one", and the first type selected. With two connected file hosts, the two groups, and the first file host selected (items 7 and 8).
- The primary button name of step 2 for each path (item 10).
- The model of step 3 of each path: the texts, the label of the name field for "An artist" and "A label", and **Make the Pages** off with an empty name (items 11 and 12).
- The bodies of the two requests of **Make the Pages**, and the one request of **Skip for Now** (items 13 and 14).
- The texts of items 2, 5, 6, 11, 12 and 15, with no word "feed" (item 17).

`bash tools/gate.sh` passes.

Visual (main session, with `tools/drive-ui.mjs`): step 2 with no file host and with two, closed and open. Step 2 with the type "Upload it yourself" selected. Step 3 of the label sheet and of the publisher sheet. Both themes, 1280 px and 390 px.

Human (operator, on the server): sign up as a new user, and select "I run a label". Connect a file host, and give an artist name in step 3. Then write the two pages through Review.

## Open Points

- The rows at the top of a label page or a publisher page that step 3 made. Item 15 keeps the rows of ADR 0345. The page of step 3 is already below it, so the row "Add an artist" can offer a second artist.
- The button names of step 2 (item 10). The mockups show **Next** and **Connect and Continue**. This ADR keeps one name for each path, because the button does the same step with and without a new file host.

## Item Map

| ADR 0260 item | New item | Source of the change |
| --- | --- | --- |
| 1 | 1 | ADR 0345 item 27: Overview in the place of Releases. |
| 2 | 2 | ADR 0274 item 7: "release" in place of "album". |
| 3 and the last sentence of 11 | 3 | The text of the import line is the text of the code. ADR 0260 had "Moving from a different server?". The code also names a computer, because the desktop can import an account. |
| 4 | 4 | Finding 178: the label path and the publisher path have three steps. |
| 5 | 5 | None. |
| 6 | 6 to 10 | Finding 179: one picker with two groups. Restates ADR 0337 items 1 to 6 with that change. |
| 7 | 13 and 14 | Finding 178: the second page of step 3. |
| None | 11 and 12 | Finding 178, choices 1 and 2. |
| 8 | 15 | ADR 0274 item 7, and ADR 0345 items 109 and 110. |
| 9 | 16 | ADR 0274 item 7. |
| 10 | 17 | ADR 0274 item 7. |
| 11 | 18 | The import line moves to item 3. |
