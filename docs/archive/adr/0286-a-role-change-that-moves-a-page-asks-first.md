> Archived: superseded by [ADR 0295](../../adr/0295-catalog-and-overview.md) on 2026-12-03. ADR 0295 restates each live rule of this ADR. Its item map gives the new item of each item.

# ADR 0286: A Role Change That Moves A Page Asks First

- Status: Superseded by ADR 0295
- Date: 2026-12-01
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-01 by the operator, through the questionnaire, from a drawing of two options.
- Operator choice (finding 42): "Ask first". The Role field stays on the page. A role change that moves a page in the Catalog opens one question first. A change that moves nothing applies at once.
- Technical choices: items 2 to 5 and 8 to 11 are choices of the main session.
- Changes: [ADR 0282](0282-catalog-and-overview.md) item 13. A change of the Role field can open a question sheet before it applies (items 1 and 6).
- Uses: [ADR 0282](0282-catalog-and-overview.md) items 17, 18, 45 and 104, the rank, the headings, the feeds above and below, and the kept links. [ADR 0227](../../adr/0227-undo-and-redo.md), the undo of a role change. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md), no feed rule in the UI.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), finding 42.
- Bar: crosses modules. The core gives the moves, the API gives a route that changes nothing, and the UI shows the sheet. Without this record, an agent can let the Role field change the tree with no notice.

## Context

On 2026-12-01, the Role field changed the role of TestLabel from `label` to `hosting`. TestLabel had no linked release. Its only link to TestPublisher was a kept link (ADR 0282 item 104), and with two equal ranks the kept link stopped counting. TestLabel then left TestPublisher in the Catalog. No draft changed, and no notice showed (finding 42).

ADR 0282 items 83 to 95 ask one question for each change of a page from the menu **⋯**. The Role field did not ask a question.

## Decision

### When The Question Shows

1. A change of the Role field asks one question before it applies, when the change moves a page in the Catalog. A change that moves no page applies at once, as before.
2. A change moves a page in the Catalog in these conditions:
   - The rank of the first level role of the page changes (ADR 0282 item 17). Examples are a change from `label` to `hosting`, and a change from `artist` to no level role.
   - The feeds directly above a publisher feed of the collection change (`parent_ids`, ADR 0282 item 45). The kept links count (ADR 0282 item 104).
3. A change of a credit role only, for example the addition of `producer` in "Custom", moves no page. It applies at once.

### The Core And The API

4. The core calculates the moves. It makes the catalog of the collection with the current role set of the page and with the new role set. Then it compares the two catalogs. The collection does not change.
5. The result gives:
   - The rank of the page before and after, as the first level role of each set, or no role.
   - For each publisher feed with changed feeds above it: its ID, the IDs of the feeds that it is no longer below, and the IDs of the feeds that it is now below.
6. The API has a route that gives this result for a role set. The route has the body of `PUT /feeds/{id}/role`, and it changes nothing. The UI calls it before `PUT /feeds/{id}/role`. When the result has no move, the UI sends the change at once.

### The Sheet

7. The question is a sheet of Studio (musicindex ADR 0085 R-CONFIRM-1). It has these parts:
   - Title for a value of the select menu: "Make {name} {a or an} {role}?", for example "Make TestLabel a publisher?". The role word is the word of the menu value in lowercase.
   - Title for a set from "Custom": "Change the roles of {name}?"
   - One line when the rank changes: "In the Catalog, {name} moves from “{old heading}” to “{new heading}”." The headings are the role headings of ADR 0282 item 18. A set with no level role has the heading "No role".
   - One line for each feed that is no longer below a feed: "{feed} is no longer below {page above}."
   - One line for each feed that is now below a feed: "{feed} is now below {page above}."
   - The last line: "**Undo** in the bar puts back the role."
   - Buttons: **Cancel**, then the primary button. The primary button is **Make {Role}** for a value of the select menu, and **Change Roles** for a set from "Custom".
8. The sheet uses the names of the feeds in the feed list. The UI joins the words. It makes no comparison of feeds (ADR 0065).
9. **Cancel** and the close of the sheet change nothing. The Role field then shows the role set from before the change.
10. The primary button applies the change as `PUT /feeds/{id}/role` does now. The change stays one step of **Undo** (ADR 0227).
11. The sheet goes into `tools/sheets.json` in the commit that adds it.

## Alternatives Considered

- The role changes only in a sheet. Not chosen by the operator: each role change needs more clicks, also a change that moves nothing.
- A notice after the change, with **Undo**. Not chosen: the user sees the result only after the move.
- The UI compares the tree before and after. Not chosen: the tree is a feed rule of the core (ADR 0065, ADR 0282 item 45).

## Consequences

- A change from `label` to `hosting` of a page with a kept link, as in finding 42, shows the sheet with the line "{name} is no longer below {page above}.".
- A role change of a page with no link and no change of rank applies at once, as before.

## How This Decision Is Checked

- Mechanical: core tests of the moves:
  - The case of finding 42: a page with the role `label` and a kept link below a page with the role `hosting` gets the set `hosting`. The result gives the change of rank and the page that the page is no longer below.
  - The addition of a credit role gives no move.
  - A change from `artist` to `label` with no link gives the change of rank and no other move.
- Mechanical: an API test of the route of item 6 gives the moves, and the collection and the drafts do not change.
- Mechanical: a Node test of the sheet model gives the title, the lines and the button of item 7 from a result of the core.
- Visual: a screenshot walk opens the sheet from the Role field, at 1280 px, 761 px and 390 px.
