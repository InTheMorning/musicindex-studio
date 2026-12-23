> Archived: superseded by [ADR 0375](../../adr/0375-undo-and-changed-fields.md) on 2026-12-23. ADR 0375 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0280: A People Value Is A Proposal, And A Changed Field Shows Its Change

- Status: Superseded by ADR 0375
- Date: 2026-11-29
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-11-29 by the operator, through the questionnaire, after the human check of task 267.
- Operator choice: "Proposal with a button", from drawings. A People value goes into the draft only when the user selects **Use** or **Use All**.
- Operator choice: "Tinted field", with the pencil, in a color that is not the accent. Then "B Teal", from a mockup in the two themes.
- Technical choices: items 3 to 9 and 11 to 15 are choices of the main session, after an independent review.
- Review: gpt-6-astra on 2026-11-29 found 11 gaps in the first text. This text corrects each one.
- Changed by: [ADR 0301](0301-a-changed-field-has-an-undo-button.md) items 1 to 8, on 2026-12-03. Items 12, 13 and 15: a changed field shows the Undo button of musicindex ADR 0113 in place of the pencil, and an entry, a list and a tab show a count.
- Changes: [ADR 0279](../../adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) items 5, 9, 10, 11 and 15. Studio proposes the key and the website of a person, and it does not fill them in Review.
- Changes: [ADR 0277](0277-shell-and-navigation.md) item 80 and [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) item 15. The pencil of a changed row, of a tab and of the Catalog mark "Changes not written" uses the color `changed`, not `--accent`.
- Changes: [ADR 0227](0227-undo-and-redo.md) item 10. **Use All** in Review is a route of item 10, and **Use** and **Use All** in the editor are not.
- Uses: musicindex ADR 0105 (musicindex `18693bd`) for the teal mark of a change that is not saved: R-CHANGED-1 for the pencil, R-CHANGED-2 for the tint and the edge of a field, and R-CHANGED-3 for the tokens in `../musicindex-assets` (`1fd7245`). It changes musicindex ADR 0059 R-SET-3 item 4.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 27, 28, 34 and 39, and the request of the operator after the human check of task 267.
- Bar: crosses modules (the core, the API, the editor and Review). Without this record, an agent can keep the fill of ADR 0279 item 5 in Review.

## Context

ADR 0279 item 5 filled the empty key and the empty website of each credit of a person when Review opened. The human check of task 267 found four problems. The top bar said "No changes", and Review then showed changes (finding 39). Review put back a website that the user removed, with no line in the diff (finding 34). A filled value showed as an edit of the user in "Changed outside Studio" (finding 27). The panel counted a fill that the diff did not show (finding 28).

Also, a field of the editor did not show that its draft value is different from the hosted file. The user saw each change only in Review.

## Decision

### A People Value Is A Proposal

1. Studio does not fill a credit or a publisher feed from People by itself. Each value that ADR 0279 item 5 and item 10 put into a draft is now a **proposal**: a value that Studio can add to the feed. The rules of ADR 0279 items 5 to 8, 10 and 12 continue to select these values. This includes each website of item 10: the default website in an empty `link`, and an `atom:link` with `rel="alternate"` for each other website and for a default that is not the `link`.
2. A field with a proposal shows the value as a hint in the muted color, with the button **Use**. The value is not in the draft. A credit with a proposal has "From People" in its summary line. Each summary line that holds it, such as the summary of a track, also names "From People". Thus the user sees the proposal with each entry closed (ADR 0028).
3. A page with proposals shows the panel "From People" below its header. The panel has one summary line for each person. The line names the person and the count of each kind of value, for example "DuhLaurien: 2 websites" or "HeyCitizen: 1 key, 2 websites". Each line has its own button **Use All**. The panel has no open entry.
4. **Use** puts one proposal into the draft. **Use All** puts each proposal of that person into the draft. In the editor, the scope is the feed of the page. In Review, the scope is the feeds of that review, the same feeds that it writes.
5. In the editor, **Use** and **Use All** put the values of the core into the fields through the draft save. Each button is one step of Undo and Redo (ADR 0227). Undo puts back the earlier value exactly, also an absent attribute.
6. In Review, **Use All** is a route of the core for each feed of its scope. It is an operation of ADR 0227 item 10, so it clears the history of those feeds. Review then reads each diff again.
7. A value that the user took with **Use** is an edit like each other edit. Review and its diff do not mark it. The panel "Added from People", the line "Added from People" and the button **Leave Them Out** go away.
8. Review fills nothing by itself. An open of Review or a new read of its diff does not put a People value into a draft. The diff still sets `generator` and `lastBuildDate` (ADR 0127 item 4, ADR 0265 item 6), and the revision of the draft does not change. Review shows the panel of item 3 when a feed of its scope has proposals.
9. A value that the user removed is empty again. Studio then proposes it again, and does not put it back by itself.
10. The panel of ADR 0245 items 10 to 13 stays. It shows a value of a credit that is different from the value of the person. It also shows the menu "Key" for a person with more keys (ADR 0279 item 6), and a picture (ADR 0279 item 12). The panel "From People" shows only the values for an empty place.
11. The core calculates each proposal and the value of **Use** and **Use All** (ADR 0065). The UI sends the person, the proposal and the scope, and shows the result.

### A Changed Field Shows Its Change

12. A field of the editor whose draft value is different from the source of the draft shows the mark of musicindex ADR 0105: the pencil after its name, and the tint and the edge of the field. The source is the hosted file that the current draft started from, not a newer file that the check for a change from outside found. A feed with no hosted file shows no mark.
13. A new entry, such as a new credit, has the pencil in its summary line. A list with a removed entry has the pencil in the summary line of the list. A closed entry with a changed field has the pencil in its summary line.
14. The core gives the places of the changed fields with each draft answer (ADR 0065). The UI does not compare two models. The marks change after each edit, Undo, Redo, Discard, merge and Write.
15. These pencils use the color `changed` of musicindex ADR 0105 R-CHANGED-1: the pencil of a changed row and of a tab (ADR 0277 item 80), and the Catalog mark "Changes not written" (ADR 0259 item 15). Studio copies the tokens from `../musicindex-assets` (musicindex ADR 0032 R-DOT-2).

### The Rule Of A Button

16. ADR 0279 item 15 now reads: Studio replaces no value and fills no place with a People value without a button of the user. Only ADR 0279 item 13 changes a field by itself: it puts `https://` before a short address.

## Alternatives Considered

- Fill the empty places when the page opens, with a mark and **Leave Them Out**. Not chosen: the operator selected a proposal with a button. An open page changes no draft.
- Keep the fill in Review, as ADR 0279 gave it. Not chosen: findings 27, 28, 34 and 39.
- Mark a changed field with the pencil only. Not chosen: the operator selected the tint, so the user sees a change while scrolling.
- Mark a changed field in the accent color. Not chosen: the accent already marks selected and active elements.

## Consequences

- A feed changes only by an edit of the user. Findings 27, 28, 34 and 39 have no cause after this decision.
- The user selects **Use** or **Use All** in each feed. More feeds keep an empty key until the user acts.
- The editor sends the changed places with each draft answer. A long feed has a longer answer.
- The color of the mark waits for the musicindex decision. Settings and the page of a person get the same color from that decision.

## How This Decision Is Checked

Mechanical:

- A core test: the proposals of a feed give the empty key and the empty website of each credit of a person. They also give each website of ADR 0279 item 10 for a publisher feed. The draft does not change (items 1 and 11).
- A core test: **Use All** in Review puts each proposal of one person into the drafts of its scope, and no other draft. A second calculation gives no proposal for that person (items 4 and 6).
- A core test: a removed website gives a proposal and stays empty in the draft (item 9).
- An API test of each Review path, the sheet of one feed and the change set: an open of Review and a new read of the diff keep the revision of each draft and its bytes, other than `generator` and `lastBuildDate` (item 8).
- A core test: the changed places of a draft name a changed title, a changed credit website, a new credit and a list with a removed credit. They name no other field. After Undo of the draft to its source, the list is empty (items 12 to 14).
- A Node test of the review model: the rows have no mark "Added from People" (item 7).
- A Node test of the draft model: **Use All** in the editor is one step of Undo, and Undo gives the earlier draft (item 5).
- `tools/gate.sh` passes.

Visual, by screenshots of the main session at 1280 px and 390 px, in the two themes:

- A credit with a proposal, closed and open, with **Use**, and the summary of its track (item 2).
- The panel "From People" with **Use All**, before and after the select (items 3 and 4).
- A changed title and a changed credit with the mark of item 12, and a Catalog row with the teal pencil (item 15).

Human:

- The operator adds a website to a person and opens a release of that person. The operator sees the proposal in the credits, selects **Use All**, and sees the changed fields marked before Review.
