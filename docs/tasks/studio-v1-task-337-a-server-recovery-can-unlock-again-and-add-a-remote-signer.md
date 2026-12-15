# Studio v1 Task 337: A Server Recovery Can Unlock Again And Add A Remote Signer

Findings: [UI finding 195](../reviews/2026-11-23-ui-findings.md), the two server defects of its audit.

Decisions: [ADR 0106](../adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md) items 1 and 2, and [ADR 0056](../adr/0056-server-sign-in-methods-and-vault-wrappers.md) items 1, 3 and 29. These are defect corrections.

Priority: fifth.

Status: implemented.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Add method page | extend | crates/api/ui/app.js | `AddMethodPage` near line 5824. |
| Method choices | extend | crates/api/ui/account.js | `addMethodChoices` near line 197. |
| Unlock sheet | reuse | crates/api/ui/app.js | `UnlockSheet` near line 5972. |
| Shell switch | extend | crates/api/ui/app.js | `App` near line 7156 cancels an unlock request outside the shell. The sheet renders near line 7194 only for `shell` or `local`. |
| Restricted routes | extend | crates/server/src/session.rs | The route list of a recovery session near line 241. |
| Remote signer | reuse | crates/api/ui/app.js | The NIP-46 controls of the sign-in rows of task 332, and `authCall('/nip46/...')`. |
| Recovery unlock | reuse | crates/api/src/lib.rs | `/vault/unlock-recovery` of task 333. |

## Rules

1. Read `AGENTS.md`, ADR 0056, ADR 0106 and finding 195.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
5. Do not start before task 333 is committed. This task uses its route.

## Changes

1. On the page "Add a way to sign in" of a recovery session, a 401 `unlock_required` opens the unlock sheet. The sheet offers the recovery key. The recovery session permits `/vault/unlock-recovery`.
2. The page has the row "Amber or a bunker" of the sign-in screen. It adds a NIP-46 method, and then the session continues as after the other methods.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-server -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A `crates/server` test: a recovery session whose unlock is older than 5 minutes can call `/vault/unlock-recovery`, and then save a new passphrase.
- A Node test: `addMethodChoices` gives the remote signer row.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` on the server build. Use both themes, at 1280 px and 390 px. Examine the page "Add a way to sign in" with the remote signer row.

## Implementation Checks, 2026-12-15

- A recovery session can open the unlock sheet and use its recovery key after the recent unlock expires.
- The remote signer row uses the sign-in controls and the shared connection page.
- The server checks the account key, the recent unlock and the encrypted wrapper before the session continues.
- The server tests cover an expired unlock, an incorrect recovery key, a different account key and an invalid signer response.
- `cargo test -p studio-server -p studio-api` passed.
- The changed UI files passed `tools/node --check` as `.mjs` copies.
- The visual check uses recovery session fixtures on the server executable in headless Chromium.
- The page passed the visual check in the two themes, at 1280 px and 390 px.
- The page and the recovery unlock sheet passed the fit checks at 390 px and 761 px.
- The UI sent the method request again after a recovery unlock. The browser reported no console errors.
- `bash tools/gate.sh` passed, with all 1,332 Node tests.
- The main session examined the page and the recovery unlock sheet with `tools/drive-ui.mjs` on the server build, in the two themes, at 1280 px and 390 px. The recovery key unlocked the vault, Studio saved the passphrase and the shell opened.
