> Archived: superseded by [ADR 0374](../../adr/0374-interface-components.md) on 2026-12-23. ADR 0374 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0154: The Search Fields Have A Field List

- Status: Superseded by ADR 0374
- Date: 2026-11-07
- Owner: operator
- Accepted: 2026-11-07 by the operator, through the orchestrator session.
- Uses: musicindex ADR 0118 R-QUERY-7 and R-QUERY-8, musicindex ADR 0049, [ADR 0151](0151-the-search-fields-read-the-shared-query-text.md), [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md).

## Context

Studio has five search fields that read the query text of musicindex ADR 0049 (ADR 0151). None of them shows the fields that a person can type. musicindex ADR 0118 R-QUERY-7 gives a field list, and the crate `musicindex-search` gives its rows.

## Decision

1. Each of the five search fields of ADR 0151 has the field list of R-QUERY-7: the "Fill From a Feed" searches, "Copy from a Feed on Music Index", the search of the first visit, the search of "Add tracks" and the search of the page of a person.

    Operator choice (2026-12-03, finding 96): the button names its job. Task 289 has each name.
2. Studio has no Library in the sense of musicindex ADR 0049. The core asks the crate for the rows with `Library::Absent`, so the list has no row of `is:`, `playlist:`, `has:` or `in:` (R-QUERY-7 item 3).
3. The core gives the rows through the API route `GET /musicindex/fields`. The UI has no parser (ADR 0151) and loads no external script (ADR 0016). The route takes the text and the cursor in UTF-16 code units, and gives each range in UTF-16 code units. The UI puts the text of a row into the range that the core gives.
4. After `artist:`, `GET /musicindex/artist-names` gives the artist names that start with the typed prefix, from `GET /v1/artist-names` of Music Index. After `release:`, `GET /musicindex/release-titles` gives the release titles in the same way, from `GET /v1/feeds/by-name`. The UI waits for the search pause before it reads the names. The rows show "Artist on Music Index" or "Release on Music Index" (R-QUERY-7 item 2).
5. The search of the page of a person finds only artist and label feeds. Its list leaves out each field that gives no request for these feeds.
6. The list opens only when the person types a text that gives a row: the start of a field name, a value after `name:`, or a field error (R-QUERY-7 item 4). The focus, a click and a move of the cursor do not open the list, and an empty field shows no list. A term with no letters, for example after a space, gives no field row. In an open list, a click or a move of the cursor reads the rows again.

    Each row is one line, and a text that does not fit ends with an ellipsis. The message of a field error can wrap (R-QUERY-7 item 7).
7. The list opens with no selected row. Up and Down move the selected row. Tab or Enter puts the selected row into the text. Escape closes the list.
8. Enter with no selected row does the action that the field had before this record: it runs the search or sends the form. A typed key or a move of the cursor clears the selection. This is the rule of v4vmm ADR 0087 Decision 3.
9. The list follows the ARIA pattern of a combobox with a list box (R-QUERY-7 item 5).
10. The help "How to Search" of R-QUERY-10 is not part of this record.

## How This Decision Is Checked

Mechanical:

- `studio-core`: the rows for a text and a UTF-16 cursor, the ranges in UTF-16, no Library row, and the filter of item 5. A term with no letters gives no field row (item 6).
- `studio-api`: the route gives the rows, and needs the access token.
- `crates/api/ui-tests/`: the model puts a row into the text at its range. It gives the selection and the result of each key of items 7 and 8.

Visual, by the agent at 1280 px and at 390 px with touch:

- Each of the five fields with its list open.
- A field with a start name, an empty field and a click in a closed field: no list.
- Each row on one line. At 390 px in the sheet "Add from Music Index", the list does not cover the title of the sheet.
- The error row of a field.

Visual result: passed on 2026-11-08 ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)).
