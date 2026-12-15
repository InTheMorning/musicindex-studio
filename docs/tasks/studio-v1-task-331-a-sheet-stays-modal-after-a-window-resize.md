# Studio v1 Task 331: A Sheet Stays Modal After A Window Resize

Finding: [UI finding 185](../reviews/2026-11-23-ui-findings.md). After a change of the window from 390 px to 1280 px, an open sheet has `open` but is not modal. The cause is not known.

This is a defect correction. It needs no decision record.

Status: built. Cause: when the width changes, `Bar` adds or removes the home button and the title button in front of the draft toolbar. Preact then moves the toolbar node, and the move takes its open sheet out of the modal layer. The correction puts the two buttons in one wrapper with `display: contents`. The orchestrator ran the gate and the drive-ui check: from 390 px to 1280 px and 900 px, and from 1280 px to 390 px, `dialog:modal` equals `dialog[open]` and the focus stays in the sheet. Before the correction, the change from 390 px to 1280 px failed. The screenshots show a dimmed page in both themes, and the bar at 390 px is the same as before.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Sheet hook | extend | crates/api/ui/editor.js | `useSheet` near line 2012 calls `showModal()` near line 2017. If a remount or a move of the dialog is the cause, the hook opens the dialog again as modal. |
| Download notice | reuse | crates/api/ui/savenoticeview.js | `DownloadNotice` near line 17 moves its notice below the top modal dialog with a `MutationObserver`. Examine if it moves a dialog. |
| Shell layout | extend | crates/api/ui/shell.js | The shell changes between the narrow and the wide layout at 760 px. Find which part makes or moves the subtree that holds the dialogs. |

## Rules

1. Read `AGENTS.md` and finding 185.
2. Find the cause first, and record it in the report with the evidence: the file, the function and the step that removes the modal state.
3. Use each base component of the table. Do not make a changed copy of a component.
4. Do not change an ADR. Do not make an architecture decision. If the correction needs a change of the shell structure, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. Correct the cause. The preferred correction keeps the dialog element in the same place in the tree at a layout change. The second choice opens the sheet again with `showModal()` after the move.
2. The focus stays in the sheet after the resize.

## Constraints

- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`. Use the headless drive of `tools/drive-ui.mjs`.

## Acceptance Criteria

Mechanical, with `tools/drive-ui.mjs`:

- Open a sheet at 390 px, then change the window to 1280 px and to 900 px. `document.querySelectorAll('dialog:modal').length` equals `document.querySelectorAll('dialog[open]').length` after each change. The check fails before the correction.
- The same check from 1280 px to 390 px.

`bash tools/gate.sh` passes.

Visual, for the main session: a screenshot after each resize shows the sheet above a dimmed page, in both themes.
