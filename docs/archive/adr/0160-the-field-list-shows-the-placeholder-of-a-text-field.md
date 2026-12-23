> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0160: The Field List Shows The Placeholder Of A Text Field

- Status: Superseded by ADR 0374
- Date: 2026-11-08
- Owner: operator
- Accepted: 2026-11-08 by the operator, through the orchestrator session.
- Uses: musicindex ADR 0118 R-QUERY-7 and R-QUERY-11, [ADR 0154](0154-the-search-fields-have-a-field-list.md), [ADR 0151](0151-the-search-fields-read-the-shared-query-text.md).

## Context

musicindex ADR 0058 removes the names of artists and releases from the examples of the text fields. The crate `musicindex-search` gives the example `artist:"artist name"` and the placeholder `artist name` for `artist:`. The crate also gives examples and placeholders for the other text fields. R-QUERY-11 of musicindex ADR 0118 gives the behavior of a text field row.

Studio has the field list of ADR 0154, and it has no help.

## Decision

1. The core gives the placeholder of each field row, or none.
2. A row of a text field shows its values text, then its example in the color of the placeholder of a search field (R-QUERY-11 item 2). A row of each other field shows its example as before.
3. A click, Enter or Tab on a text field row inserts the token and the quoted placeholder. Studio selects the placeholder text without the quotes. The insertion starts no search. The search resumes when the person edits the text.
4. Studio has no surface for search instructions. The field list has no rows of examples from the index. R-QUERY-11 item 3 applies.

## How This Decision Is Checked

Mechanical:

- `studio-core`: the row of `artist:` gives the quoted placeholder and its selection range. The row of `kind:` gives the token alone.
- `crates/api/ui-tests/fieldlist.test.mjs`: the model inserts the row and selects the placeholder text. The search uses the query from before the insertion until the text changes.

Visual, by the agent: the field list with a text field row, in the light and the dark theme. The agent examines it at 1280 px and at 390 px with touch.

Visual result: passed on 2026-11-08 ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)).
