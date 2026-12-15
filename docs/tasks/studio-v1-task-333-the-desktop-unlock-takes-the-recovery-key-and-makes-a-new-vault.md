# Studio v1 Task 333: The Desktop Unlock Takes The Recovery Key And Makes A New Vault

Findings: [UI finding 195](../reviews/2026-11-23-ui-findings.md).

Decision: [ADR 0340](../adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 9 to 12, 15 and 16.

Priority: first of tasks 333 to 337. A desktop user who lost the passphrase waits for it.

Status: built. The operator check is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Recovery open | reuse | crates/core/src/vault.rs | `open_with_recovery_key` near line 487. |
| Workspace recovery unlock | reuse | crates/api/src/workspace.rs | `unlock_with_recovery_key` near lines 175 and 1671 marks a recent unlock. |
| Vault creation | extend | crates/api/src/workspace.rs | `create_vault` near line 1603 refuses a vault that is not `Absent`. The replace route renames the file first, then calls it. |
| Vault routes | extend | crates/api/src/lib.rs | The `/vault` routes near line 336. Add `/vault/unlock-recovery` and `/vault/replace`. |
| Route handlers | extend | crates/api/src/routes.rs | `unlock_vault` and `unlock_vault_with_key` near line 261 give the pattern and the `wrong_key` error. |
| Vault errors | reuse | crates/api/src/error.rs | `ApiError::vault_required` and `vault_locked`. |
| Desktop check | reuse | crates/api/src/routes.rs | `w.rules.is_some()` means the server shell, as in `add_connector` near line 1240. |
| Unlock screen | extend | crates/api/ui/app.js | `Unlock` near line 2305. |
| Unlock sheet | extend | crates/api/ui/app.js | `UnlockSheet` near line 5972. |
| Link layout | reuse | crates/api/ui/styles.css | `.auth-links` of task 332. |
| Vault step | reuse | crates/api/ui/app.js | `CreateVault` near line 884, with its heading, text and button props of task 329. |
| Unlock request | extend | crates/api/ui/app.js | `askUnlock` and `withUnlock` near line 162. A 404 `vault_required` opens the vault step, as the export does (task 329). |
| Import credential | extend | crates/api/src/import.rs | `verify_credential` near line 538. |
| Import screens | extend | crates/api/ui/app.js | The import view near line 7028. |

## Rules

1. Read `AGENTS.md`, ADR 0340 and finding 195.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. `POST /api/v1/vault/unlock-recovery` with `{ "recovery_key": "..." }` calls `unlock_with_recovery_key`. A wrong key gives 401 `wrong_key`. The answer is `{ "vault": state }`. Both shells can have it.
2. `POST /api/v1/vault/replace` with the body of `POST /vault`. Only the desktop shell has it. The server gives 404. It renames `vault.json` to `vault-lost-{UTC time as YYYYMMDDTHHMMSSZ}.json` in the same folder, and then makes the new vault with `create_vault`. It does not touch the collection, the library or the grant vaults.
3. With no vault file, each route that needs a secret gives 404 `vault_required`, not 423 `vault_locked`. Examples are `connector_feeds` and `delete_connector` near lines 3584 and 3605 of `routes.rs`. `unlock_with_passphrase` with no vault file gives `vault_required`, not 500 `vault`.
4. The `Unlock` screen and the `UnlockSheet` of the desktop show two links below **Unlock**, with the `.auth-links` layout: "Lost the passphrase? Use the Recovery Key" and "Lost both? Make a New Vault".
5. "Use the Recovery Key" shows the field "Recovery key" (`SecretField`) and the button **Unlock with the Recovery Key**, and the link "Use the Passphrase" to go back.
6. After a recovery unlock, the sheet "Set a new passphrase" shows, with the two fields of a new passphrase, **Save the Passphrase** and **Keep the Old Passphrase**. The save calls `POST /api/v1/vault/passphrase`.
7. "Make a New Vault" opens the confirmation of ADR 0340 item 12, with its text, **Cancel** and **Make a New Vault**. The second button opens `CreateVault` with the button label "Make the New Vault", and the form calls `/vault/replace`.
8. A 404 `vault_required` from a host action opens `CreateVault`, as the export does.
9. A desktop import can give a vault with no passphrase wrapper. The import then asks for a new passphrase at its end, and adds the passphrase wrapper.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.
- Update `docs/user-guide/vault.md` for the recovery unlock and the new vault.

## Acceptance Criteria

Mechanical, in `crates/api` tests:

- `POST /vault/unlock-recovery` opens a locked vault and sets a recent unlock. A wrong key gives `wrong_key`.
- `POST /vault/replace` keeps the old file as `vault-lost-*.json`, makes a new vault, and keeps the connectors and the feeds. The server shell gives 404.
- With no vault file, `GET /connectors/{id}/feeds` of a host with a secret reference gives `vault_required`, and `POST /vault/unlock` gives `vault_required`.
- A desktop import of an archive whose vault has only a recovery wrapper ends with a passphrase wrapper.

Mechanical, in a Node test of a UI model: the unlock view gives the two links, the recovery mode and the passphrase mode. A `vault_required` error selects the vault step.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs` on the desktop build. Use both themes, at 1280 px and 390 px. Examine the unlock screen with the two links, the recovery mode, the sheet "Set a new passphrase" and the confirmation of the new vault.

Human, for the operator, on the desktop: lock the vault, open it with the recovery key, and keep the old passphrase.

## Implementation And Checks

The desktop unlock screen and sheet share one form.
The form has the recovery mode and the new vault step.
The new passphrase sheet uses the fields of `CreateVault`.
The import adds a passphrase wrapper before it replaces the account files.

- The API tests passed, with the four tests in `crates/api/src/tests/vault_recovery.rs`.
- All 1,328 Node tests passed.
- `bash tools/gate.sh` passed.
- Each changed UI file passed `tools/node --check` as a `.mjs` copy.
- The headless desktop check passed in the dark and light themes at 1280 px and 390 px.
- The sheet fit checks passed at 390 px and 761 px.
- The operator check with a recovery key and **Keep the Old Passphrase** is open.
- The main session review found two headings in the sheet "Set a new passphrase" and in the new vault step.
  The form now has one heading for each mode. In the unlock sheet, the header shows that title.
  The new vault step has its own text.

No feed rule was added to the UI (ADR 0065).
