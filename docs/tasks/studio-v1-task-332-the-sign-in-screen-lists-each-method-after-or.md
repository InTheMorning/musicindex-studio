# Studio v1 Task 332: The Sign In Screen Lists Each Method After "Or"

Finding: [UI finding 176](../reviews/2026-11-23-ui-findings.md).

Operator choice in the questionnaire with drawings, 2026-12-13: "Email, then 'or' list". The finding records the layout. It changes no decision.

Status: built. The orchestrator ran the gate and the drive-ui check in both themes at 390 px and 1280 px: the sign-in and sign-up screens show the rows in the sequence email form, "or", signer extension, Amber or a bunker, passkey. The eye button is in the passphrase field. `$edges()` and the fit check found nothing. Item 5 (the sign-up layout) is an inference and stays open for the operator. The sign-up screen keeps **Import an Account** and **I Have an Account** below the rows.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Sign in page | extend | crates/api/ui/app.js | `SignInPage` near line 5712. |
| Sign up page | extend | crates/api/ui/app.js | `SignUpPage` near line 5857 gets the same layout. |
| Auth routes | reuse | crates/api/ui/app.js | `AuthPages` near line 5916 selects the page. |
| Icons | reuse | crates/api/ui/app.js | `Icon` gives each method row an icon of the current set. A missing icon goes into the icon set, as task 322 did for `plus`. |
| Page style | extend | crates/api/ui/styles.css | Add rules with a class of the sign-in screen only. Do not change `.card`, `.actions`, `.field` or `.button`. |

## Rules

1. Read `AGENTS.md`, finding 176 and the drawing of the operator choice in that finding.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change a shared token value. The values of `.card`, `.actions`, `.field` and `.button` need a comparison with the two other apps first (musicindex ADR 0131). That work is not in this task.
4. Do not change an ADR. Do not make an architecture decision.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. The email form stays at the top, with a full-width **Sign In**.
2. After a line with "or", each other method is one full-width row with an icon: "Signer extension (Alby, nos2x)", "Amber or a bunker" and "Passkey". A method that the server does not offer does not show.
3. The eye button is in the passphrase field.
4. The links are "No account? Make an Account" and "Lost your sign-in? Use the Recovery Key".
5. The sign-up screen gets the same layout. This is an inference from the choice. Report it as open for the operator.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in a Node test of the sign-in model or of a pure function that gives the method rows:

- The rows are in the sequence email form, "or", signer extension, Amber or a bunker, passkey.
- A method that the server does not offer gives no row.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` on the server build: the Sign in and the Sign up screens, in both themes, at 1280 px and 390 px. Each method row has the full width, and no button wraps.

Human, for the operator, on the iPhone after a deployment: the Sign in screen.
