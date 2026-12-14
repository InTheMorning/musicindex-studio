# Studio v1 Task 329: The Export Of A Collection With No Vault, And Only Its Own Feeds

Findings: [UI findings 186 and 188](../reviews/2026-11-23-ui-findings.md), from the [desktop check walk](../reviews/2026-12-14-desktop-check-walk.md) of 2026-12-14, check 1.

Operator choices (2026-12-14):

- Finding 186: the export facts give the state "no vault". With no vault, the sheet shows the normal export with the row "Vault: None yet", and the export continues. The desktop warning gets its own text with no passkey.
- Finding 188: the export takes only the library files of the feeds of the collection. The delete of a folder after a remove, and a cleanup of old folders, are not in this task.

These are defect corrections in [ADR 0262](../adr/0262-a-user-can-export-and-import-an-account.md) items 3, 4 and 7. They need no decision record.

Status: not started.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Vault methods | reuse | crates/api/src/workspace.rs | `vault_methods` near line 1683 gives no method for an absent vault. `vault_state` gives `VaultState::Absent`. |
| Export facts and route | extend | crates/api/src/account.rs | `movable` near line 31, the export facts, `export` near line 123 and `issue_export` near line 147. An absent vault is a state of its own, not "not movable". |
| Archive writer | extend | crates/core/src/account_archive.rs | `write_archive` near line 228, `write_archive_from` near line 259 and `archive_sizes` near line 448 walk the library folder. They get the list of release folders to take. |
| Archive jobs | extend | crates/api/src/media.rs | `archive_job` near line 705 and `closed_archive_job` near line 732 give the release folders of the open and of a closed collection. |
| Release folders | reuse | crates/core/src/collection.rs | The table `feeds` gives the release folder of each feed. `library_files` near line 130 gives the files of each feed. |
| Export sheet | extend | crates/api/ui/move.js | `exportView` near line 60 and `EXPORT_WARNING_DESKTOP` near line 69. |
| Export tests | extend | crates/api/src/tests.rs | `the_export_facts_give_the_counts_and_if_the_vault_can_move` and `the_export_ticket_streams_an_archive_and_writes_no_copy`. |
| Export sheet tests | extend | crates/api/ui-tests/move.test.mjs | The tests of `exportView`. |

## Rules

1. Read `AGENTS.md`, findings 186 and 188, ADR 0262 and [ADR 0235](../adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md).
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. If an ADR and the code do not agree, stop and report.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. The export facts give the vault state `none` when the vault is absent.
2. With no vault, `issue_export` does not refuse with `vault_not_movable`. The recent unlock rule applies only when a vault exists. Find what `require_recent_unlock` does with no vault, and report it.
3. With no vault, the sheet shows the normal export with the row "Vault: None yet". It does not show the warning or **Make a Recovery Key**.
4. `EXPORT_WARNING_DESKTOP` gets a text for the desktop with no passkey. The desktop vault opens with the passphrase, the recovery key or the keyring of this computer. Only the passphrase and the recovery key open it on a different computer. Write the text from the methods that `method_names` gives.
5. The archive takes only the release folders of the feeds of the collection. A folder in the library that no feed uses does not go into the archive. `archive_sizes` counts the same files.
6. The same rule applies to the export of a closed collection.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core` and `cargo test -p studio-api` with `timeout`. Run `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- An API test: the export facts of a collection with no vault give the state `none`. The test fails if they give "not movable".
- An API test: `POST /account/export` of a collection with no vault gives a ticket. The test fails on 409 `vault_not_movable`.
- An API test: a collection with a passkey-only vault still gives 409 `vault_not_movable`.
- A core test in `account_archive.rs`: a library with a folder that no feed uses gives an archive with no file of that folder. `archive_sizes` gives the same total as the files in the archive.
- An API test for a closed collection with the same folder gives the same result.
- A Node test in `move.test.mjs`: `exportView` with the state `none` gives the normal export and the row "Vault: None yet", and no warning. A desktop view with a vault that is not movable gives a text with no word "passkey".

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`: the export sheet with no vault, and the desktop warning. Both themes, 1280 px and 390 px.

Human, for the operator, on the desktop: export the collection "clean". The export starts with no warning. Export HeyCitizen and open the archive. The archive has no folder of a removed feed, for example `Hookah` or `pixelpalace`.
