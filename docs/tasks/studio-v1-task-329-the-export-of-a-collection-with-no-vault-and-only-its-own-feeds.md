# Studio v1 Task 329: The Export Of A Collection With No Vault, And Only Its Own Feeds

Findings: [UI findings 186 and 188](../reviews/2026-11-23-ui-findings.md), from the [desktop check walk](../reviews/2026-12-14-desktop-check-walk.md) of 2026-12-14, check 1.

Operator choices (2026-12-14):

- Finding 186, second choice: ADR 0262 items 6 and 12 need `vault.json` in each archive, so the first proposal (an archive with no vault) is not possible without a decision record. In the questionnaire of 2026-12-14, the operator selected "Make a vault first". The export facts give the state `none`. With no vault, the sheet says that the collection has no vault yet and asks for a passphrase. **Make the Vault and Export** makes the vault, then the export continues. The desktop warning gets its own text with no passkey.
- Finding 188: the export takes only the library files of the feeds of the collection. The delete of a folder after a remove, and a cleanup of old folders, are not in this task.

These are defect corrections in [ADR 0262](../adr/0262-a-user-can-export-and-import-an-account.md) items 3, 4 and 6. Each archive keeps its vault, so they need no decision record.

Main session choice: a closed collection with no vault cannot get a vault from the sheet, because the vault opens only in the open collection. For a closed collection, the sheet says "Open this collection to make its vault, then export it." The operator can change this choice.

Status: built. The orchestrator ran the gate and a walk of the export sheet with no vault at 1280 px, 761 px and 390 px in both themes: the vault step, the recovery key and then the export screen. The orchestrator also removed an empty footer band from the sheet. Human checks open: a real export and import on the desktop app, and the export of a closed collection with no vault.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Vault methods | reuse | crates/api/src/workspace.rs | `vault_methods` near line 1683 gives no method for an absent vault. `vault_state` gives `VaultState::Absent`. |
| Export facts and route | extend | crates/api/src/account.rs | `movable` near line 31, the export facts, `export` near line 123 and `issue_export` near line 147. An absent vault is a state of its own, not "not movable". |
| Archive writer | extend | crates/core/src/account_archive.rs | `write_archive` near line 228, `write_archive_from` near line 259 and `archive_sizes` near line 448 walk the library folder. They get the list of release folders to take. |
| Archive jobs | extend | crates/api/src/media.rs | `archive_job` near line 705 and `closed_archive_job` near line 732 give the release folders of the open and of a closed collection. |
| Release folders | reuse | crates/core/src/collection.rs | The table `feeds` gives the release folder of each feed. `library_files` near line 130 gives the files of each feed. |
| Make a vault | reuse | crates/api/ui/app.js | `CreateVault` near line 883 and `ShowRecoveryKey` near line 918 make the vault with `POST /vault` and show the recovery key. Give `CreateVault` a heading, a text and a button label as props if the sheet needs different words. Do not copy it. |
| Vault route | reuse | crates/api/src/routes.rs | `create_vault` near line 166. |
| Export sheet | extend | crates/api/ui/move.js | `exportView` near line 60 and `EXPORT_WARNING_DESKTOP` near line 69. |
| Export tests | extend | crates/api/src/tests.rs | `the_export_facts_give_the_counts_and_if_the_vault_can_move` and `the_export_ticket_streams_an_archive_and_writes_no_copy`. |
| Export sheet tests | extend | crates/api/ui-tests/move.test.mjs | The tests of `exportView`. |

## Rules

1. Read `AGENTS.md`, findings 186 and 188, ADR 0262 and [ADR 0235](../adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md).
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. The export facts give the vault state `none` when the vault is absent. `issue_export` keeps its refusals: with no vault, `require_recent_unlock` gives `vault_required`.
2. With the state `none` in the open collection, the sheet shows "This collection has no vault yet. An archive needs a vault, so that the import can open it." and the fields of `CreateVault`. The button is **Make the Vault and Export**. It does not show the passkey warning or **Make a Recovery Key**.
3. After the vault is made, the sheet shows the recovery key with `ShowRecoveryKey` when the user selected it. Then the export continues as for a collection with a vault. The make of the vault counts as a recent unlock. If it does not, report it and stop.
4. With the state `none` in a closed collection, the sheet shows the text of the main session choice and only **Close**.
5. `EXPORT_WARNING_DESKTOP` gets a text for the desktop with no passkey. The desktop vault opens with the passphrase, the recovery key or the keyring of this computer. Only the passphrase and the recovery key open it on a different computer. Write the text from the methods that `method_names` gives.
6. The archive takes only the release folders of the feeds of the collection. A folder in the library that no feed uses does not go into the archive. `archive_sizes` counts the same files.
7. The same rule applies to the export of a closed collection.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core` and `cargo test -p studio-api` with `timeout`. Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- An API test: the export facts of a collection with no vault give the state `none`. The test fails if they give "not movable".
- An API test: `POST /vault`, then `POST /account/export` with no other unlock, gives a ticket, and the archive has `vault.json`.
- An API test: a collection with a passkey-only vault still gives 409 `vault_not_movable`.
- A core test in `account_archive.rs`: a library with a folder that no feed uses gives an archive with no file of that folder. `archive_sizes` gives the same total as the files in the archive.
- An API test for a closed collection with the same folder gives the same result.
- A Node test in `move.test.mjs`: `exportView` with the state `none` in the open collection gives the vault step with **Make the Vault and Export**, and no passkey warning. In a closed collection it gives the text of the main session choice. A desktop view with a vault that is not movable gives a text with no word "passkey".

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`: the export sheet with no vault, the recovery key step, and the desktop warning. Both themes, 1280 px and 390 px.

Human, for the operator, on the desktop: export the collection "clean" while it is open. The sheet asks for a passphrase, makes the vault and then exports. Export HeyCitizen and open the archive. The archive has no folder of a removed feed, for example `Hookah` or `pixelpalace`.
