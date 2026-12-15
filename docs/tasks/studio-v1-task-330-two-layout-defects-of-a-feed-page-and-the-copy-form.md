# Studio v1 Task 330: Two Layout Defects Of A Feed Page And The Copy Form

Findings: [UI findings 127 and 129](../reviews/2026-11-23-ui-findings.md).

Operator choices (2026-12-14):

- Finding 127: a free space before **Versions** keeps **Review** at the right edge when the row has no status.
- Finding 129: the address of the row "Leave out the website" breaks with `breakableText`, as for findings 26, 60 and 156.

These are style defects. They change no decision.

Status: built. The orchestrator ran the gate and a walk in both themes at 1280 px, 761 px and 390 px: the toolbar of a label page keeps Versions and Review at the right edge, and the row "Leave out the website" of the copy form wraps with no fit finding. Human check open: the toolbar on a feed page with a long status text in the desktop app.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Draft toolbar | extend | crates/api/ui/editor.js | `DraftToolbar` near line 2904. The status span near line 2950 fills the free width only when it has text, or when it is not `in-head`. |
| Toolbar style | extend | crates/api/ui/styles.css | `.draft-toolbar` and `.draft-status` near line 940, and the narrow layout near lines 1253 to 1267. |
| Copy form rows | extend | crates/api/ui/app.js | The "Leave out …" rows near line 1952 use `copyValueLabel`. |
| Copy value label | extend | crates/api/ui/addfeeds.js | `copyValueLabel` near line 147 gives the text of the row. |
| Breakable text | reuse | crates/api/ui/editor.js | `breakableText` near line 69 marks each web address so that it can break. |

## Rules

1. Read `AGENTS.md` and findings 127 and 129.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. On each feed page, **Review** stays at the right edge of the toolbar row. The row has the same positions of **Versions** and **Review** with a status text, with no status text, and with the status in the head.
2. The address in the row "Leave out the website" of the copy form breaks with `breakableText`. No part of the text goes below or behind the check box.

## Constraints

- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical: none. These are style changes. No Node test can measure the layout.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` and `$edges()`:

- An artist page with no draft status, and a release page with a status. **Review** is at the same right edge on both pages, at 1280 px, 761 px and 390 px, in both themes.
- The copy form of a feed with a long website address, for example a Wavlake album. The address breaks, and its last part is not behind the check box, at 1280 px and 390 px. `$edges()` gives no overlap.
