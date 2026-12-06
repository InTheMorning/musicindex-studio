# Studio v1 Task 273: A Role Change That Moves A Page Asks First

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), finding 42, with the operator choice of 2026-12-01.
Decisions: [ADR 0286](../archive/adr/0286-a-role-change-that-moves-a-page-asks-first.md). It changes [ADR 0282](../archive/adr/0282-catalog-and-overview.md) item 13.

Status: done. Packet 273a is in 23c34ed. Packet 273b and a correction of the route are in the next commit. The screenshot walk of the main session proved each visual criterion.

Correction of the route: the catalog before the change now reads the drafts that the route starts. Before the correction, a draft that started from a changed file on the file host counted as a move. Thus the addition of a credit role opened the sheet.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Catalog of the collection | reuse | crates/core/src/publisher.rs | `catalogs_with_kept` gives `parents` and `children` of each feed. `rank` gives the rank of a role set. |
| Catalog moves | extend | crates/core/src/publisher.rs | Add the comparison of two catalogs of ADR 0286 items 2 and 5 adjacent to `catalogs_with_kept`. |
| Role change route | extend | crates/api/src/routes.rs | `set_publisher_role` and `parse_role_body`. The new route does the same steps in a transaction that it rolls back. |
| Catalog input | reuse | crates/api/src/routes.rs | The feed list builds the catalog from `files_feed` and `kept_levels`. |
| Router | extend | crates/api/src/lib.rs | The route `/feeds/{id}/role`. |
| Role field | extend | crates/api/ui/editor.js | `setRoles`, `choose` and the section `role` of the publisher page. |
| Confirmation sheet | reuse | crates/api/ui/app.js | `askConfirm` shows a sheet of Studio. Use it, or a sheet of the same form, for the question. |
| Sheet model | new | crates/api/ui/rolemoves.js | Searched crates/api/ui (confirms.js, publisherpages.js, writeresult.js) and ~/build/musicindex-lib: no model gives the words of a role move. |
| Sheet model tests | new | crates/api/ui-tests/rolemoves.test.mjs | Searched crates/api/ui-tests: no test covers the role field. |
| Sheet list | extend | tools/sheets.json | The fit walk opens each sheet. |

## Packet 273a: The Core And The API

Read ADR 0286 first. Each item number below is an item of ADR 0286.

1. `publisher.rs`: add a public function that compares two results of `catalogs_with_kept` for one page (items 2 and 5). Its inputs are the feed rows before and after, the two catalog lists, and the ID of the page. Its result gives:
   - The first level role of the page before and after, or none (item 5). Use `rank` and the role sequence of `PublisherRole::ALL`.
   - For each publisher feed with a changed `parents` list: its ID, the IDs that it is no longer below, and the IDs that it is now below.
   - An empty result when the rank does not change and no `parents` list changes (items 1 and 3).
2. `routes.rs`: add a route that takes the body of `PUT /feeds/{id}/role` and changes nothing (item 6). Suggested form: `POST /feeds/{id}/role/moves`. The route:
   - Builds the catalog as the feed list does (`files_feed`, `kept_levels`, `catalogs_with_kept`).
   - Opens a transaction on the collection. In it, it does the steps of `set_publisher_role`: `ensure_draft` for the page and each linked release, then `publisher::set_roles`. Then it builds the catalog again.
   - Rolls back the transaction, and gives the result of step 1 as JSON.
   - If a step of `set_publisher_role` writes outside the SQLite collection, stop and report. The main session then decides the method.
3. `lib.rs`: register the route.
4. Tests:
   - Core tests of the section "How This Decision Is Checked" of ADR 0286. The case of finding 42: a page with the set `label` and a kept link below a page with the set `hosting` gets the set `hosting`.
   - An API test: the route gives the moves, and the role set, the drafts and the kept links of the collection do not change.
   - Each failure message names ADR 0286 with its item and the fix.

## Packet 273b: The Sheet

Start only after the main session commits packet 273a.

1. `rolemoves.js`, a model module with no Preact: a function that takes the result of the route, the feed list, the page and the new role set. It gives the title, the lines and the label of the primary button of item 7. It gives null for an empty result. It reads the names from the feed list and makes no comparison of feeds (item 8).
2. `editor.js`, `setRoles`: before `changeTwoDrafts`, call the route of packet 273a. With no move, continue as now. With a move, show the sheet. **Cancel** and the close of the sheet change nothing, and the Role field shows the set from before (item 9). The primary button continues as now, and the change stays one step of **Undo** (item 10).
3. The sheet is not destructive. Its primary button has the role primary (ADR 0037).
4. `tools/sheets.json`: add the sheet, with the steps that open it (item 11).
5. `rolemoves.test.mjs`: the tests of the sheet model of ADR 0286. Each failure message names ADR 0286 with its item and the fix.

Constraints:

- No feed rule in the UI (ADR 0065). The core gives each move. The UI selects and joins words only.
- A confirmation is a sheet of Studio, never the browser box `confirm()` (musicindex ADR 0085 R-CONFIRM-1).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each function works from the keyboard. The sheet takes the focus, and **Escape** closes it as **Cancel** does.
- Do not commit. Leave the change in the working tree and report it. The main session reads the diff, runs the checks and commits.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

Mechanical acceptance criteria:

- Packet 273a: `cargo test -p studio-core publisher` and `cargo test -p studio-api` pass, with the new tests of ADR 0286.
- Packet 273b: `tools/node --test crates/api/ui-tests/` passes, with `rolemoves.test.mjs`.
- `tools/gate.sh` passes after each packet.

Visual acceptance criteria (main session, screenshots at 1280 px, 761 px and 390 px, and `$edges()`):

- A label page with a kept link below a publisher page: the change of the Role field to "Publisher" opens the sheet "Make {name} a publisher?" with the move lines. **Cancel** puts back "Label".
- A label page with no link: the change to "Artist" opens the sheet with only the line of the headings.
- The addition of a credit role in "Custom" opens no sheet.

Human acceptance criteria:

- None. The screenshots of the visual list prove each change.
