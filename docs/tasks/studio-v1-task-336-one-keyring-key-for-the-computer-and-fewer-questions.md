# Studio v1 Task 336: One Keyring Key For The Computer, And Fewer Questions

Findings: [UI findings 194 and 187](../reviews/2026-11-23-ui-findings.md).

Decision: [ADR 0340](../adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 1 to 8.

Priority: fourth. Do it after tasks 333 to 335, because fewer questions make a forgotten passphrase more probable.

Status: built. The operator check is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Device wrapper | extend | crates/core/src/vault.rs | `device_credentials` near line 181, `set_device_wrapper` near line 335 and `remove_device_wrapper` near line 350. Add a form that takes an existing device ID and secret. |
| Collection copy | extend | crates/core/src/collections.rs | The vault copy near line 737 uses `without_device_wrapper_bytes`. A copy keeps the wrapper. The export still removes it. |
| Keyring store | reuse | crates/desktop/src/keyring.rs | The entry `vault-{device ID}` and `while_dumpable` (ADR 0235 item 15). |
| Keyring trait | reuse | crates/api/src/workspace.rs | The store trait near line 896, with `get`, `set` and `delete`. |
| Start unlock | extend | crates/api/src/workspace.rs | `unlock_from_device_store` near line 1066 reads the device ID from the vault file. It reads the computer device ID. |
| Start setting | extend | crates/api/src/workspace.rs | `start_mode` near line 1293 and `set_start_mode` near line 1320. The setting moves to the computer. |
| Recent unlock | extend | crates/api/src/workspace.rs | `require_recent_unlock` near line 1237, and each caller in `workspace.rs`, `account.rs`, `import.rs` and `routes.rs`. |
| Desktop start | extend | crates/desktop/src/lib.rs | `start` near line 303 calls `unlock_from_device_store` near line 315. |
| Data folder | extend | crates/desktop/src/lib.rs | `default_data_dir` near line 28 and `shell_folder` near line 273 give the folder of `device.json`. |
| Unlock request | extend | crates/api/ui/app.js | `askUnlock` and `withUnlock` near line 162. A 423 first calls the keyring route. |
| Vault step | extend | crates/api/ui/app.js | `CreateVault` near line 884 gets the check box "Unlock on this computer" on the desktop. |
| Lock section | reuse | crates/api/ui/settingsdraft.js | The select "At start" near line 18. |

## Rules

1. Read `AGENTS.md`, ADR 0340, ADR 0235 and findings 187 and 194.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
5. Do not use the keyring of the computer in a test. Use the keyring in memory of the existing tests.

## Changes

1. The data folder keeps `device.json` with the device ID and the setting "At start" of the computer. A shell with `--data-dir` keeps it in that folder.
2. The desktop `CreateVault` has the check box "Unlock on this computer", selected at the start. The vault route takes `device: true`. A selected box sets the computer to "Unlock on this computer" and adds the device wrapper. A failed keyring write still makes the vault and gives the warning of ADR 0235 item 14.
3. With "Unlock on this computer", each vault that opens on the desktop gets the device wrapper of the computer key when it does not have it. A wrapper of a different device ID gets replaced, and the old keyring entry is deleted. With no computer device ID, the first device wrapper that opens a vault gives its device ID to the computer.
4. "Ask for the passphrase" removes the device wrapper of the open vault and deletes the keyring entry. Each other vault loses its wrapper when it next opens.
5. A copy of a collection keeps the device wrapper. An export does not copy it.
6. On the desktop, the open vault can have the device wrapper of the computer key. `require_recent_unlock` then passes, except for a new passphrase and the removal of an unlock method. Use a parameter or a second function. Do not copy the function.
7. `POST /api/v1/vault/unlock-device` reads the keyring with `while_dumpable` and opens the vault. With no entry or a wrong key, it gives 401 `wrong_key`. Only the desktop shell has it.
8. In the UI, a 423 `vault_locked` on the desktop first calls `/vault/unlock-device`. A pass repeats the request with no sheet. A failure opens the unlock sheet with the notice of ADR 0235 item 12.
9. Update `docs/user-guide/vault.md`, `docs/user-guide/start-on-desktop.md` and `docs/user-guide/first-run.md` for the new start value and the fewer questions.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test --workspace` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/core` and `crates/api` tests with the keyring in memory and the test clock:

- A new desktop vault with `device: true` gets the device wrapper and sets the computer setting. A second collection that opens gets the same device ID.
- A vault with a different device ID gets the computer key, and the old entry is deleted.
- With the computer key and no recent unlock, the export and `POST /vault/recovery-key` pass. `POST /vault/passphrase` and the change to "Ask for the passphrase" give 401 `unlock_required`.
- `POST /vault/unlock-device` opens a locked vault. With no entry, it gives `wrong_key`. The server has no such route.
- A copy of a collection keeps the device wrapper. An export has none.

Mechanical, in a Node test: on the desktop, the 423 path calls `/vault/unlock-device` before the sheet.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` on the desktop build. Use both themes, at 1280 px and 390 px. Examine the vault step with the check box.

Human, for the operator, on the operator's computer with its own keyring: start the app, export a collection, lock it and use it again. No passphrase question shows. Open a second collection with no question.

## Implementation Checks, 2026-12-15

- `bash tools/gate.sh` passed, with the workspace Rust tests and all 1,331 Node tests.
- The 12 device tests passed with the keyring in memory. The recent-unlock tests used the test clock.
- The two changed UI files passed `tools/node --check` as `.mjs` copies.
- The shared vault step passed the visual check in the two themes, at 1280 px and 390 px.
  The check box was selected. The fit checks passed at 390 px and 761 px.
  The check used a locked-vault status fixture on the desktop shell in headless Chromium.
- The operator check with the computer keyring is open.

## Main Session Review, 2026-12-15

- Correction: a passphrase unlock no longer fails when the keyring write fails after the vault opens (ADR 0340 item 1).
- Correction: with "Ask for the passphrase", an unlock writes the vault file only when it removes a device wrapper.
- Correction: with "Ask for the passphrase", `POST /vault/unlock-device` gives 409 `device_unlock_off`. The UI then shows the unlock sheet with no keyring notice.
- Operator choice (recommended option, open for the operator): **Lock Studio** keeps the vault locked until the user unlocks with the passphrase or the recovery key. A timed lock reads the keyring again with no question (ADR 0340 item 8). Without this choice, **Lock Studio** opened the vault again at once.
- Correction: the warning of a failed keyring write at the vault step has the code `keyring_not_saved`. Its step is "Studio made the vault. It asks for the passphrase at each start." The step "Try again" did not apply, because the vault exists.
- Walk check: the main session walked the vault step in dark at 1280 px and light at 390 px. The check box was selected. The sandbox has no keyring, so the walk showed the warning, and **Continue** opened the recovery key. The unlock page of a computer with "Ask for the passphrase" showed no keyring notice. The fit checks gave no finding.
- Human check, added: with the computer key, select **Lock Studio**. The Unlock page must stay until you type the passphrase.
