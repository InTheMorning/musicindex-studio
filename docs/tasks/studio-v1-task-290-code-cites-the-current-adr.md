# Studio v1 Task 290: The Code Cites The Current ADR

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Source: the open point of 2026-12-04 in the main session. Code comments, test names and failure messages cite four archived ADRs. A reader who follows such a citation reads a record that is not current.

Status: done. The grep of packet 290a gives only citations of musicindex ADR 0255, which is a record of a different repository.

- Main session choice (2026-12-04): a defect correction of citations. No record is necessary. Behavior does not change.

## Map

| Archived ADR | Current ADR | Item numbers |
| --- | --- | --- |
| ADR 0255 | [ADR 0303](../archive/adr/0303-publisher-feeds-announcements-and-show-grants.md) | The same. "ADR 0255 item N" becomes "ADR 0303 item N". |
| ADR 0283 | [ADR 0299](../adr/0299-feed-moves-and-retirement.md) | The same. "ADR 0283 item N" becomes "ADR 0299 item N". |
| ADR 0275 | [ADR 0302](../archive/adr/0302-feed-check.md) | Use the table below. |
| ADR 0284 | [ADR 0299](../adr/0299-feed-moves-and-retirement.md) | Use the table below. |

ADR 0275 item to ADR 0302 item. When the table gives more than one item, use the first item. If the comment describes the rule of a different item in the list, use that item.

| ADR 0275 | ADR 0302 |
| --- | --- |
| 1 | 19 |
| 2 | 31 |
| 3, 4, 5 | 69, 70, 71 |
| 6 | 20 |
| 7 | 72 (also 18 and 24) |
| 8 | 73 (also 9, 18, 21 to 24 and 34) |
| 9 | 21 |
| 10 | 74 (also 23) |
| 11, 12, 13, 14 | 75, 76, 77, 78 |
| 15 | 47 |
| 16 | 48 |
| 17 | 51 |
| 18 | 48 |
| 19 | 79 |
| 20 | 49 |
| 21 | 50 |

ADR 0284 item to ADR 0299 item, with the same rule for more than one item.

| ADR 0284 | ADR 0299 |
| --- | --- |
| 1 | 109 (also 123) |
| 2 | 109 (step 3: 112) |
| 3 | 111 |
| 4, 5 | 110 |
| 6 | 95 |
| 7 | 98 |
| 8 | 124 (also 127) |
| 9 | 124 |
| 10 | 123 (also 140) |
| 11 | 122 |

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| ADR link check | reuse | /home/citizen/.agents/skills/project-baseline/scripts/check_adr_links.py | The gate runs it. It examines the documents, not the code comments. |

## Packet 290a: Replace The Citations

Files: each file in `crates/` and `tools/` with a citation of ADR 0255, ADR 0275, ADR 0283 or ADR 0284. Find them with:

```bash
grep -rnE "ADR 0?(255|275|283|284)\b" crates tools --include=*.rs --include=*.js --include=*.mjs --include=*.py --include=*.json --include=*.sh
```

1. Replace each citation with the current ADR and item, from the map.
2. When a comment cites the same item twice after the change, for example "ADR 0303 item 5 and ADR 0303 item 5", keep one citation.
3. When a comment cites a range, for example "ADR 0275 items 11 to 14", give the mapped range, for example "ADR 0302 items 75 to 78".
4. Do not change code, logic or test assertions. Change only the text of comments, test names, failure messages and the "source" texts of `tools/sheets.json`.
5. Do not change a file in `docs/`.

## Acceptance Criteria

Mechanical:

1. The grep of packet 290a gives no result.
2. `git diff` changes only comments and strings that cite an ADR.
3. The workspace tests, the Node tests, `cargo clippy` and `cargo fmt --check` pass.

Visual: none. The UI text does not change.

## Constraints

- A delegate does not commit. The main session reads the diff, runs the checks and commits.
- Write prose in Simplified Technical English by `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
