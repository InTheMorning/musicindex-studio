# Studio v1 Task 335: Settings Lock Changes The Passphrase And Makes A Recovery Key

Findings: [UI finding 195](../reviews/2026-11-23-ui-findings.md).

Decision: [ADR 0340](../adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 13 and 14.

Priority: third. A user whose keyring still opens the vault can make a recovery key, and then set a new passphrase with it.

Status: built. The mechanical and visual checks passed. The operator check is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Passphrase route | reuse | crates/api/src/lib.rs | `/vault/passphrase` near line 340, `set_passphrase` near line 1764 of `workspace.rs`. |
| Recovery key route | reuse | crates/api/src/account.rs | `/vault/recovery-key` near line 21, `new_recovery_key` near line 1696 of `workspace.rs`. |
| Recovery unlock | reuse | crates/api/src/lib.rs | `/vault/unlock-recovery` of task 333. |
| Vault methods | reuse | crates/core/src/vault/file.rs | `VaultMethod` near line 92 tells if the vault has a recovery wrapper. |
| Lock section | extend | crates/api/ui/settingsdraft.js | The section "Lock" with "Lock Studio after" and "At start". |
| Lock texts | extend | crates/api/ui/vaultlock.js | The texts of the section. |
| Recovery key sheet | reuse | crates/api/ui/app.js | The recovery key screen near line 922 and `ExportSheet.makeKey` near line 6166. |
| Passphrase fields | reuse | crates/api/ui/app.js | The two fields of `CreateVault` near line 884, with the strength meter. |
| Unlock request | reuse | crates/api/ui/app.js | `withUnlock` near line 172 for 401 `unlock_required`. |

## Rules

1. Read `AGENTS.md`, ADR 0340 and finding 195.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
5. Do not start before task 333 is committed. This task uses its route.

## Changes

1. The lock facts that the section reads give `has_recovery_key`.
2. The section "Lock" has the row "Passphrase" with **Change the Passphrase**. The sheet asks for the current passphrase, with the link "Lost the passphrase? Use the Recovery Key". It then asks for the new passphrase two times, and calls `/vault/passphrase`. The current passphrase goes to `/vault/unlock`, and the recovery key to `/vault/unlock-recovery`, so that the unlock is recent.
3. The section has the row "Recovery key" with the text "The vault has a recovery key." or "The vault has no recovery key.", and the button **Make a New Recovery Key** or **Make a Recovery Key**. The sheet shows the key one time with the check box "I wrote down the recovery key in a safe place". When the vault has a key, the hint says "The old key stops working."
4. The server shell shows the "Recovery key" row too. The "Passphrase" row is only on the desktop (ADR 0340 item 22).

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.
- Update `docs/user-guide/vault.md`.

## Acceptance Criteria

Mechanical:

- A `crates/api` test: the lock facts give `has_recovery_key` false before and true after `POST /vault/recovery-key`.
- A Node test of the section model: the two rows, the texts and the button labels for a vault with and with no recovery key. The server model has no "Passphrase" row.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` on the desktop build. Use both themes, at 1280 px and 390 px. Examine the section "Lock" and the two sheets.

Human, for the operator, on the desktop: make a new recovery key, then change the passphrase with it.

## Implementation Checks

- The lock facts give `has_recovery_key` for an open or locked vault in each shell.
- The Settings model gives the credential rows and their texts. The server has no Passphrase row.
- `LockPanel` and `DesktopUnlockForm` have the new controls. `CreateVault` and `ShowRecoveryKey` supply the fields and the key display.
- `ChangePassphraseSheet` and `RecoveryKeySheet` use these components. `ExportSheet` and Settings share `makeRecoveryKey`.
- The UI functions change no feed model and contain no feed rule (ADR 0065).
- `cargo test -p studio-api` passed: 659 unit tests and one documentation test.
- `tools/node --test crates/api/ui-tests/*.test.mjs` passed: 1,330 tests.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.
- `bash tools/gate.sh` passed.
- The desktop visual checks passed in the dark and light themes at 1280 px and 390 px.
- The Lock section, current credential fields, new passphrase fields and recovery key sheets passed the visual checks.
- The sheet checks passed at 390 px and 761 px. `$edges()` found no defect. The browser reported no console error.
- The shared prose checker examined the guide and task changes. Required UI labels keep their recorded words.

The operator check remains open: make a new recovery key, then change the passphrase with it on the desktop.

## Review

- The main session changed the button of the first step of "Change the passphrase" from **Unlock** to **Continue**, with the text "Type the current passphrase or the recovery key first."
- `app.js` imports `lockCredentialRows` from `vaultlock.js`. The re-export in `settingsdraft.js` is removed.
- The headless walk of Settings > Lock passed in the dark theme at 1280 px and in the light theme at 390 px.
